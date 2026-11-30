//! Minimal Unreal Engine 4 .pak reader and writer (legacy index, pak v1-v9).
//!
//! State of Decay 2 uses a custom pak version 0x10003: the standard v3 entry layout, LZ4
//! compressed blocks, and file data stored without the usual inline entry header.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub const MAGIC: [u8; 4] = [0xE1, 0x12, 0x6F, 0x5A];
/// The pak version State of Decay 2's own paks use (and the one we write).
pub const SOD2_VERSION: u32 = 0x10003;

/// One file in a pak index.
#[derive(Clone, Debug)]
pub struct Entry {
    /// Full asset path, e.g. "StateOfDecay2/Content/Art/Foo.uasset".
    pub path: String,
    pub offset: u64,
    pub size: u64,
    pub uncompressed: u64,
    pub compression: u32,
    pub blocks: Vec<(u64, u64)>,
    pub block_size: u32,
}

/// "../../../StateOfDecay2/Content/X/" -> "StateOfDecay2/Content/X/"
pub fn norm_mount(mut mount: &str) -> &str {
    while let Some(rest) = mount.strip_prefix("../") {
        mount = rest;
    }
    mount.trim_start_matches('/')
}

/// Full asset paths inside a pak, e.g. "StateOfDecay2/Content/Art/Foo.uasset".
pub fn list_files(path: &Path) -> Result<Vec<String>, String> {
    Ok(entries(path)?.into_iter().map(|e| e.path).collect())
}

/// Larger entries are refused: a damaged index can't make us allocate gigabytes.
const MAX_ENTRY: u64 = 1 << 30;

/// The data of one file, decompressed (LZ4 like the game's own paks, or zlib).
pub fn read(pak: &Path, e: &Entry) -> Result<Vec<u8>, String> {
    let io = |e: std::io::Error| e.to_string();
    if e.size > MAX_ENTRY || e.uncompressed > MAX_ENTRY || e.blocks.iter().any(|b| b.1.saturating_sub(b.0) > MAX_ENTRY) {
        return Err(format!("{}: entry too large", e.path));
    }
    let mut f = File::open(pak).map_err(io)?;
    if e.compression == 0 {
        let mut out = vec![0u8; usize::try_from(e.size).map_err(|_| "entry too large")?];
        f.seek(SeekFrom::Start(e.offset)).map_err(io)?;
        f.read_exact(&mut out).map_err(io)?;
        return Ok(out);
    }
    // block offsets are absolute in v3 paks and relative to the entry from v5 on
    let relative = e.blocks.first().is_some_and(|b| b.0 < e.offset);
    let total = usize::try_from(e.uncompressed).map_err(|_| "entry too large")?;
    let mut out = Vec::with_capacity(total);
    for &(start, end) in &e.blocks {
        let mut block = vec![0u8; usize::try_from(end.saturating_sub(start)).map_err(|_| "bad block")?];
        f.seek(SeekFrom::Start(if relative { e.offset + start } else { start })).map_err(io)?;
        f.read_exact(&mut block).map_err(io)?;
        let want = total.saturating_sub(out.len()).min(if e.block_size > 0 { e.block_size as usize } else { total });
        if e.compression == 1 {
            flate2::read::ZlibDecoder::new(&block[..]).read_to_end(&mut out).map_err(io)?;
        } else {
            let mut buf = vec![0u8; want]; // decompress_into errors (never panics) when data doesn't fit
            let n = lz4_flex::block::decompress_into(&block, &mut buf).map_err(|err| format!("LZ4: {err}"))?;
            out.extend_from_slice(&buf[..n]);
        }
    }
    if out.len() != total {
        return Err(format!("{}: decompressed {} of {} bytes", e.path, out.len(), total));
    }
    Ok(out)
}

/// Writes an uncompressed pak in State of Decay 2's own format (version 0x10003, no inline
/// entry headers). `files` are (name relative to the mount point, data).
pub fn write(path: &Path, mount: &str, files: &[(String, Vec<u8>)]) -> std::io::Result<()> {
    fn fstr(out: &mut Vec<u8>, s: &str) {
        out.extend_from_slice(&((s.len() + 1) as i32).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
        out.push(0);
    }
    let (mut out, mut index) = (Vec::new(), Vec::new());
    fstr(&mut index, mount);
    index.extend_from_slice(&(files.len() as i32).to_le_bytes());
    for (name, data) in files {
        let (offset, len) = (out.len() as i64, data.len() as i64);
        out.extend_from_slice(data);
        fstr(&mut index, name);
        for v in [offset, len, len] {
            index.extend_from_slice(&v.to_le_bytes());
        }
        index.extend_from_slice(&0u32.to_le_bytes()); // not compressed
        index.extend_from_slice(&sha1_smol::Sha1::from(data).digest().bytes());
        index.push(0); // flags
        index.extend_from_slice(&0u32.to_le_bytes()); // compression block size
    }
    let index_offset = out.len() as i64;
    let index_hash = sha1_smol::Sha1::from(&index).digest().bytes();
    out.extend_from_slice(&index);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&SOD2_VERSION.to_le_bytes());
    out.extend_from_slice(&index_offset.to_le_bytes());
    out.extend_from_slice(&(index.len() as i64).to_le_bytes());
    out.extend_from_slice(&index_hash);
    // written next to the target, then renamed: the game never sees a half-written pak
    let tmp = path.with_extension("pak.tmp");
    std::fs::write(&tmp, out)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// Every file in a pak index with its location and compression.
pub fn entries(path: &Path) -> Result<Vec<Entry>, String> {
    let io = |e: std::io::Error| e.to_string();
    let mut f = File::open(path).map_err(io)?;
    let size = f.seek(SeekFrom::End(0)).map_err(io)?;
    let tail_len = size.min(512);
    f.seek(SeekFrom::Start(size - tail_len)).map_err(io)?;
    let mut tail = vec![0u8; tail_len as usize];
    f.read_exact(&mut tail).map_err(io)?;
    let i = tail.windows(4).rposition(|w| w == MAGIC).ok_or("pak footer not found")?;
    if tail.len() < i + 24 {
        return Err("pak footer not found".into());
    }
    let version = u32::from_le_bytes(tail[i + 4..i + 8].try_into().unwrap());
    let idx_off = i64::from_le_bytes(tail[i + 8..i + 16].try_into().unwrap());
    let idx_size = i64::from_le_bytes(tail[i + 16..i + 24].try_into().unwrap());
    let v = version & 0xFFFF;
    if v >= 4 && i > 0 && tail[i - 1] != 0 {
        return Err("encrypted pak index".into());
    }
    if !(1..=9).contains(&v) {
        return Err(format!("unsupported pak version {version:#x}"));
    }
    if idx_off < 0 || idx_size < 0 || (idx_off as u64).saturating_add(idx_size as u64) > size {
        return Err("bad pak index offset".into());
    }
    f.seek(SeekFrom::Start(idx_off as u64)).map_err(io)?;
    let mut idx = vec![0u8; idx_size as usize];
    f.read_exact(&mut idx).map_err(io)?;
    parse_index(&idx, v).ok_or_else(|| "corrupt pak index".to_string())
}

struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.pos..self.pos.checked_add(n)?)?;
        self.pos += n;
        Some(s)
    }
    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn fstring(&mut self) -> Option<String> {
        let n = self.i32()?;
        let s = if n >= 0 {
            String::from_utf8_lossy(self.take(n as usize)?).into_owned()
        } else {
            let units: Vec<u16> = self
                .take(n.unsigned_abs() as usize * 2)?
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        };
        Some(s.trim_end_matches('\0').to_string())
    }
}

fn parse_index(idx: &[u8], v: u32) -> Option<Vec<Entry>> {
    let mut r = Reader { b: idx, pos: 0 };
    let u64_at = |s: &[u8]| u64::from_le_bytes(s.try_into().unwrap());
    let mount = norm_mount(&r.fstring()?).to_string();
    let count = usize::try_from(r.i32()?).ok()?;
    let mut files = Vec::with_capacity(count.min(1 << 20));
    for _ in 0..count {
        let name = r.fstring()?;
        let head = r.take(24)?; // offset, size, uncompressed size
        let (offset, size, uncompressed) = (u64_at(&head[..8]), u64_at(&head[8..16]), u64_at(&head[16..]));
        let compression = u32::from_le_bytes(r.take(4)?.try_into().ok()?);
        if v == 1 {
            r.take(8)?; // timestamp
        }
        r.take(20)?; // sha1
        let (mut blocks, mut block_size) = (Vec::new(), 0);
        if v >= 3 {
            if compression != 0 {
                let n = usize::try_from(r.i32()?).ok()?;
                let raw = r.take(n.checked_mul(16)?)?;
                blocks = raw.chunks_exact(16).map(|b| (u64_at(&b[..8]), u64_at(&b[8..]))).collect();
            }
            r.take(1)?; // flags
            block_size = u32::from_le_bytes(r.take(4)?.try_into().ok()?);
        }
        files.push(Entry { path: format!("{mount}{name}"), offset, size, uncompressed, compression, blocks, block_size });
    }
    Some(files)
}

/// Builds a tiny uncompressed v3 pak containing only an index (for tests).
#[cfg(test)]
pub fn make_pak(files: &[&str]) -> Vec<u8> {
    fn fstr(s: &str) -> Vec<u8> {
        let mut b = ((s.len() + 1) as i32).to_le_bytes().to_vec();
        b.extend_from_slice(s.as_bytes());
        b.push(0);
        b
    }
    let mut idx = fstr("../../../StateOfDecay2/Content/");
    idx.extend_from_slice(&(files.len() as i32).to_le_bytes());
    for f in files {
        idx.extend(fstr(f));
        idx.extend_from_slice(&[0u8; 28 + 20 + 5]);
    }
    let mut out = b"DATA".to_vec();
    let idx_len = idx.len() as i64;
    out.extend(idx);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&3u32.to_le_bytes());
    out.extend_from_slice(&4i64.to_le_bytes());
    out.extend_from_slice(&idx_len.to_le_bytes());
    out.extend_from_slice(&[0u8; 20]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_and_corrupt() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("t.pak");
        std::fs::write(&p, make_pak(&["A/B.uasset", "A/B.uexp"])).unwrap();
        assert_eq!(list_files(&p).unwrap(), ["StateOfDecay2/Content/A/B.uasset", "StateOfDecay2/Content/A/B.uexp"]);
        std::fs::write(&p, b"not a pak").unwrap();
        assert!(list_files(&p).is_err());
        // a damaged index can't ask for huge allocations
        let huge = Entry { path: "x".into(), offset: 0, size: 1 << 40, uncompressed: 1 << 40, compression: 0, blocks: vec![], block_size: 0 };
        assert!(read(&p, &huge).unwrap_err().contains("too large"));
        let blocks = Entry { compression: 4, size: 10, uncompressed: 10, blocks: vec![(0, u64::MAX)], ..huge };
        assert!(read(&p, &blocks).unwrap_err().contains("too large"));
    }

    #[test]
    fn write_then_read() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("w.pak");
        let files = vec![("a.uasset".to_string(), b"first".to_vec()), ("b.ubulk".to_string(), vec![7u8; 70_000])];
        write(&p, "../../../StateOfDecay2/Content/UI/", &files).unwrap();
        let es = entries(&p).unwrap();
        assert_eq!(es.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(), ["StateOfDecay2/Content/UI/a.uasset", "StateOfDecay2/Content/UI/b.ubulk"]);
        for (e, (_, data)) in es.iter().zip(&files) {
            assert_eq!(&read(&p, e).unwrap(), data);
        }
        assert!(!p.with_extension("pak.tmp").exists());
        let raw = std::fs::read(&p).unwrap();
        assert_eq!(&raw[raw.len() - 44..raw.len() - 40], &MAGIC); // v3 footer, 44 bytes
        assert_eq!(u32::from_le_bytes(raw[raw.len() - 40..raw.len() - 36].try_into().unwrap()), SOD2_VERSION);
    }

    #[test]
    fn real_game_pak() {
        // State of Decay 2's own paks: version 0x10003, LZ4 blocks. Skipped when the game isn't installed.
        let paks = Path::new(r"C:\Program Files (x86)\Steam\steamapps\common\StateOfDecay2\StateOfDecay2\Content\Paks");
        let p = paks.join("pakchunk001200-WindowsNoEditor.pak");
        if !p.exists() {
            return;
        }
        assert_eq!(list_files(&p).unwrap(), ["StateOfDecay2/Content/Art/VFX/Explosions/Merged_Surfaces/4K/VFX_4K_Explosion_Basic.uasset"]);
        // an LZ4-compressed entry decompresses to a package (starts with the package tag)
        let e = &entries(&p).unwrap()[0];
        let data = read(&p, e).unwrap();
        assert_eq!(data.len() as u64, e.uncompressed);
        assert_eq!(&data[..4], &[0xC1, 0x83, 0x2A, 0x9E]);
    }
}
