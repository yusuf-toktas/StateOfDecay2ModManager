//! Minimal Unreal Engine 4 .pak index reader (legacy index, pak v1-v9).
//!
//! Reads only the file list. State of Decay 2 uses a custom pak version 0x10003
//! (low word 3 = standard v3 entry layout) with LZ4 compressed blocks.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub const MAGIC: [u8; 4] = [0xE1, 0x12, 0x6F, 0x5A];

/// "../../../StateOfDecay2/Content/X/" -> "StateOfDecay2/Content/X/"
pub fn norm_mount(mut mount: &str) -> &str {
    while let Some(rest) = mount.strip_prefix("../") {
        mount = rest;
    }
    mount.trim_start_matches('/')
}

/// Full asset paths inside a pak, e.g. "StateOfDecay2/Content/Art/Foo.uasset".
pub fn list_files(path: &Path) -> Result<Vec<String>, String> {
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

fn parse_index(idx: &[u8], v: u32) -> Option<Vec<String>> {
    let mut r = Reader { b: idx, pos: 0 };
    let mount = norm_mount(&r.fstring()?).to_string();
    let count = usize::try_from(r.i32()?).ok()?;
    let mut files = Vec::with_capacity(count.min(1 << 20));
    for _ in 0..count {
        let name = r.fstring()?;
        r.take(24)?; // offset, size, uncompressed size
        let comp = u32::from_le_bytes(r.take(4)?.try_into().ok()?);
        if v == 1 {
            r.take(8)?; // timestamp
        }
        r.take(20)?; // sha1
        if v >= 3 {
            if comp != 0 {
                let blocks = usize::try_from(r.i32()?).ok()?;
                r.take(blocks.checked_mul(16)?)?;
            }
            r.take(5)?; // flags (u8) + compression block size (u32)
        }
        files.push(format!("{mount}{name}"));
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
    }

    #[test]
    fn real_game_pak() {
        // State of Decay 2's own pak: version 0x10003, LZ4 blocks. Skipped when the game isn't installed.
        let p = Path::new(r"C:\Program Files (x86)\Steam\steamapps\common\StateOfDecay2\StateOfDecay2\Content\Paks\pakchunk001200-WindowsNoEditor.pak");
        if p.exists() {
            assert_eq!(
                list_files(p).unwrap(),
                ["StateOfDecay2/Content/Art/VFX/Explosions/Merged_Surfaces/4K/VFX_4K_Explosion_Basic.uasset"]
            );
        }
    }
}
