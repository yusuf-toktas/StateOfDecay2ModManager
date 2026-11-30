//! Builds the font patch from the player's own game files: each UI font gets the accented
//! Latin letters it lacks (font.rs) and the patched assets go into a pak that loads over the
//! game's. Built locally because the game's fonts are commercial and can't be redistributed.

use crate::store::{Msg, Res};
use crate::{font, pak};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// The patch's file name; also its name in the mod list.
pub const FILE: &str = "SoD2 Font Patch.pak";

const PACKAGE_TAG: u64 = 0x9E2A83C1;
const CHUNK: usize = 0x20000; // UE4's compression chunk size
const BULK_ZLIB: u32 = 0x02;
const BULK_SEPARATE_FILE: u32 = 0x100;
const BULK_SIZE_64BIT: u32 = 0x2000;

/// The font inside a .ubulk: UE4's chunked zlib format (tag, chunk size, compressed and
/// uncompressed totals, the same pair per chunk, then the chunks).
fn decode_bulk(b: &[u8]) -> Option<Vec<u8>> {
    let word = |i: usize| Some(u64::from_le_bytes(b.get(i * 8..i * 8 + 8)?.try_into().ok()?));
    let (chunk, total) = (word(1)?, word(3)?);
    if word(0)? != PACKAGE_TAG || chunk == 0 || total > 64 << 20 {
        return None;
    }
    let n = usize::try_from(total.div_ceil(chunk)).ok()?;
    let (mut pos, mut out) = ((4 + 2 * n) * 8, Vec::with_capacity(total as usize));
    for i in 0..n {
        let (size, unpacked) = (usize::try_from(word(4 + 2 * i)?).ok()?, word(5 + 2 * i)?);
        let before = out.len();
        flate2::read::ZlibDecoder::new(b.get(pos..pos.checked_add(size)?)?).take(unpacked).read_to_end(&mut out).ok()?;
        if (out.len() - before) as u64 != unpacked {
            return None;
        }
        pos += size;
    }
    (out.len() as u64 == total && pos == b.len()).then_some(out)
}

fn encode_bulk(data: &[u8]) -> Vec<u8> {
    let packed: Vec<Vec<u8>> = data
        .chunks(CHUNK)
        .map(|c| {
            let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
            z.write_all(c).and_then(|_| z.finish()).expect("compressing in memory")
        })
        .collect();
    let mut words = vec![PACKAGE_TAG, CHUNK as u64, packed.iter().map(|p| p.len() as u64).sum(), data.len() as u64];
    for (p, c) in packed.iter().zip(data.chunks(CHUNK)) {
        words.extend([p.len() as u64, c.len() as u64]);
    }
    let mut out: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    packed.iter().for_each(|p| out.extend_from_slice(p));
    out
}

/// Points the bulk data header in the .uasset (flags u32, element count i32, size on disk i32,
/// offset i64) at the new .ubulk. The old (count, size) pair is found by value and must be unique.
fn patch_header(asset: &mut [u8], old: [u32; 2], new: [u32; 2]) -> Option<()> {
    let pattern: Vec<u8> = old.iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut hits = asset.windows(8).enumerate().filter(|(_, w)| *w == pattern.as_slice()).map(|(i, _)| i);
    let (pos, None) = (hits.next()?, hits.next()) else { return None };
    let flags = u32::from_le_bytes(asset.get(pos.checked_sub(4)?..pos)?.try_into().ok()?);
    if flags & (BULK_ZLIB | BULK_SEPARATE_FILE) != BULK_ZLIB | BULK_SEPARATE_FILE || flags & BULK_SIZE_64BIT != 0 {
        return None;
    }
    let bytes: Vec<u8> = new.iter().flat_map(|v| v.to_le_bytes()).collect();
    asset[pos..pos + 8].copy_from_slice(&bytes);
    Some(())
}

/// Writes the patch pak to `out` from the game's Paks folder. Returns the patched fonts and
/// the letters added.
pub fn build(paks_dir: &Path, out: &Path) -> Res<Value> {
    let mut paks: Vec<PathBuf> = std::fs::read_dir(paks_dir)
        .map_err(|_| Msg::new("font_assets"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("pak")))
        .collect();
    // paks of equal priority mount in descending name order and the first copy of a file wins
    paks.sort_by(|a, b| b.cmp(a));
    let mut found: BTreeMap<String, (PathBuf, pak::Entry)> = BTreeMap::new();
    for p in &paks {
        for e in pak::entries(p).unwrap_or_default() {
            let key = e.path.to_lowercase();
            if key.contains("/fonts/") && (key.ends_with(".uasset") || key.ends_with(".ubulk")) {
                found.entry(key).or_insert_with(|| (p.clone(), e));
            }
        }
    }
    if found.is_empty() {
        return Err(Msg::new("font_assets"));
    }
    let fail = |name: &str, detail: &str| Msg::with("font_format", json!({ "detail": format!("{name}: {detail}") }));
    let (mut files, mut fonts, mut letters) = (Vec::new(), Vec::new(), BTreeSet::new());
    for (key, (bulk_pak, bulk)) in found.iter().filter(|(k, _)| k.ends_with(".ubulk")) {
        let Some((asset_pak, asset)) = found.get(&format!("{}.uasset", &key[..key.len() - 6])) else { continue };
        let name = bulk.path.rsplit('/').next().unwrap_or(&bulk.path);
        let name = &name[..name.len() - 6];
        let ubulk = pak::read(bulk_pak, bulk).map_err(|e| fail(name, &e))?;
        let Some(data) = decode_bulk(&ubulk).filter(|d| [&b"\0\x01\0\0"[..], b"OTTO", b"true"].iter().any(|m| d.starts_with(m))) else {
            continue; // not a font (a texture page of a bitmap font, say)
        };
        let done = font::complete(&data).map_err(|e| fail(name, &e))?;
        if done.added.is_empty() {
            continue; // already has every letter (Roboto)
        }
        let new_bulk = encode_bulk(&done.data);
        let mut uasset = pak::read(asset_pak, asset).map_err(|e| fail(name, &e))?;
        patch_header(&mut uasset, [data.len() as u32, ubulk.len() as u32], [done.data.len() as u32, new_bulk.len() as u32])
            .ok_or_else(|| fail(name, "bulk data header not found"))?;
        files.push((asset.path.clone(), uasset));
        files.push((bulk.path.clone(), new_bulk));
        fonts.push(name.to_string());
        letters.extend(done.added);
    }
    if files.is_empty() {
        return Err(fail("fonts", "nothing to add"));
    }
    pak::write(out, "../../../", &files)?;
    Ok(json!({ "fonts": fonts, "letters": letters.into_iter().collect::<String>() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bulk_and_header_roundtrip() {
        let data: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect(); // three chunks
        let bulk = encode_bulk(&data);
        assert_eq!(decode_bulk(&bulk).unwrap(), data);
        assert!(decode_bulk(&bulk[..bulk.len() - 1]).is_none());
        // flags, count, size, offset, then the package tag
        let mut asset = vec![9u8; 40];
        asset.extend(0x0303u32.to_le_bytes());
        asset.extend(300_000u32.to_le_bytes());
        asset.extend((bulk.len() as u32).to_le_bytes());
        asset.extend((-1234i64).to_le_bytes());
        asset.extend([0xC1, 0x83, 0x2A, 0x9E]);
        let before = asset.clone();
        patch_header(&mut asset, [300_000, bulk.len() as u32], [5, 6]).unwrap();
        assert_eq!(&asset[44..52], &[5, 0, 0, 0, 6, 0, 0, 0]);
        assert_eq!((&asset[..44], &asset[52..]), (&before[..44], &before[52..]));
        // inline (not separate-file) bulk data is left alone
        asset[40..44].copy_from_slice(&0x0003u32.to_le_bytes());
        assert!(patch_header(&mut asset, [5, 6], [7, 8]).is_none());
    }

    #[test]
    fn real_game_fonts() {
        // builds the patch from the installed game (skipped without it) and checks every font
        let paks = Path::new(r"C:\Program Files (x86)\Steam\steamapps\common\StateOfDecay2\StateOfDecay2\Content\Paks");
        if !paks.exists() {
            return;
        }
        use skrifa::MetadataProvider;
        let dir = tempfile::tempdir().unwrap();
        let out = std::env::var_os("SOD2_FONT_PATCH_OUT").map(PathBuf::from).unwrap_or_else(|| dir.path().join(FILE));
        let r = build(paks, &out).unwrap();
        let fonts: Vec<&str> = r["fonts"].as_array().unwrap().iter().map(|f| f.as_str().unwrap()).collect();
        assert!(fonts.len() >= 6, "{fonts:?}"); // the four Helvetica and two Chunkfive faces (and Roboto for Ț ț)
        let preview = std::env::var_os("SOD2_FONT_PREVIEW").map(PathBuf::from); // writes SVG specimens and the fonts there
        let entries = pak::entries(&out).unwrap();
        for e in entries.iter().filter(|e| e.path.ends_with(".ubulk")) {
            let data = decode_bulk(&pak::read(&out, e).unwrap()).unwrap();
            let f = skrifa::FontRef::new(&data).unwrap();
            let cmap = f.charmap();
            // every Latin Extended-A letter the patch can make, in every font
            let all: String = font::LETTERS.iter().map(|l| l.0).chain(font::BARRED.iter().copied()).chain("ıȷ".chars()).collect();
            let missing: String = all.chars().filter(|c| cmap.map(*c).is_none()).collect();
            assert!(missing.is_empty(), "{} lacks {missing}", e.path);
            // the asset's bulk header points at the new data
            let asset = entries.iter().find(|a| a.path == e.path.replace(".ubulk", ".uasset")).unwrap();
            let raw = pak::read(&out, asset).unwrap();
            let size = (pak::read(&out, e).unwrap().len() as u32).to_le_bytes();
            assert!(raw.windows(8).any(|w| w[..4] == (data.len() as u32).to_le_bytes() && w[4..] == size));
            if let Some(dir) = &preview {
                let name = e.path.rsplit('/').next().unwrap().replace(".ubulk", "");
                std::fs::write(dir.join(format!("{name}.svg")), specimen(&f)).unwrap();
                std::fs::write(dir.join(format!("{name}.ttf")), &data).unwrap();
            }
        }
    }

    /// The new letters next to the font's own, drawn from the outlines (for a visual check).
    fn specimen(f: &skrifa::FontRef) -> String {
        use skrifa::MetadataProvider;
        use skrifa::raw::TableProvider;
        struct Pen(kurbo::BezPath);
        impl skrifa::outline::OutlinePen for Pen {
            fn move_to(&mut self, x: f32, y: f32) { self.0.move_to((x as f64, y as f64)) }
            fn line_to(&mut self, x: f32, y: f32) { self.0.line_to((x as f64, y as f64)) }
            fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) { self.0.quad_to((a as f64, b as f64), (x as f64, y as f64)) }
            fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) { self.0.curve_to((a as f64, b as f64), (c as f64, d as f64), (x as f64, y as f64)) }
            fn close(&mut self) { self.0.close_path() }
        }
        let lines = [
            "Hamburger Açık Ağaç Şoför İğne Işık Çöl Güneş",
            "ĞğŞşİıÇçÖöÜü ĄąĆćĘęŁłŃńŚśŹźŻż",
            "ČčĎďĚěŇňŘřŠšŤťŮůŽž ŐőŰű ĂăȘșȚț",
            "ĀāĒēĪīŌōŪū ĖėĢģĶķĻļŅņ ĐđĦħŦŧ ĿŀĴĵ",
            "Zażółć gęślą jaźń. Příliš žluťoučký kůň.",
            "ÁĀĂÄ áāăä ÅŮåů ÉĘéę ŠŽČšžč ÇŞçş Il İı",
        ];
        let (outlines, map, upem) = (f.outline_glyphs(), f.charmap(), 1000.0 / f.head().map(|h| h.units_per_em()).unwrap_or(1000) as f64);
        let mut svg = String::from(r#"<svg xmlns="http://www.w3.org/2000/svg" width="1800" height="660" style="background:#fff">"#);
        for (row, text) in lines.iter().enumerate() {
            let (mut x, y) = (20.0, 90.0 + row as f64 * 100.0);
            for c in text.chars() {
                let Some(gid) = map.map(c) else { x += 30.0; continue };
                let mut pen = Pen(kurbo::BezPath::new());
                if let Some(o) = outlines.get(gid) {
                    let _ = o.draw(skrifa::outline::DrawSettings::unhinted(skrifa::instance::Size::unscaled(), skrifa::instance::LocationRef::default()), &mut pen);
                }
                pen.0.apply_affine(kurbo::Affine::new([0.07 * upem, 0.0, 0.0, -0.07 * upem, x, y]));
                svg += &format!(r#"<path d="{}" fill="{}"/>"#, pen.0.to_svg(), if c.is_ascii() { "#555" } else { "#000" });
                x += f.glyph_metrics(skrifa::instance::Size::unscaled(), skrifa::instance::LocationRef::default()).advance_width(gid).unwrap_or(500.0) as f64 * 0.07 * upem;
            }
        }
        svg + "</svg>"
    }
}


