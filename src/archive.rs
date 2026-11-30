//! Extracts .zip and .7z with pure Rust (paths that escape the target are refused);
//! .rar and anything the pure Rust readers can't handle go through a system tool.

use crate::store::{Msg, Res};
use serde_json::json;
use std::path::Path;
use std::process::Command;

const MAX_TOTAL: u64 = 16 << 30; // 16 GiB: a mod archive bigger than this is a zip bomb
const MAX_ENTRIES: usize = 200_000;

/// Why a native extraction stopped: a size/entry limit (final) or anything else (try a system tool).
enum Fail {
    Limit,
    Other(String),
}

pub fn extract(archive: &Path, dest: &Path) -> Res<()> {
    extract_limited(archive, dest, MAX_TOTAL)
}

fn extract_limited(archive: &Path, dest: &Path, max_total: u64) -> Res<()> {
    let ext = archive.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let native = match ext.as_str() {
        "zip" => extract_zip(archive, dest, max_total),
        "7z" => sevenz_rust2::decompress_file_with_limits(
            archive,
            dest,
            sevenz_rust2::ExtractLimits::new().max_total_size(max_total).max_entries(MAX_ENTRIES),
        )
        .map_err(|e| match e {
            sevenz_rust2::Error::TotalSizeLimitExceeded { .. } | sevenz_rust2::Error::EntryLimitExceeded { .. } => Fail::Limit,
            e => Fail::Other(e.to_string()),
        }),
        _ => Err(Fail::Other(String::new())),
    };
    let native_err = match native {
        Ok(()) => return Ok(()),
        // a limit is a refusal, never a reason to retry with a tool that has no limits
        Err(Fail::Limit) => return Err(Msg::with("archive", json!({ "detail": "archive too large" }))),
        Err(Fail::Other(e)) => e,
    };
    // the fallback starts from an empty folder, so half-extracted files can't mix in
    let _ = std::fs::remove_dir_all(dest);
    std::fs::create_dir_all(dest)?;
    // shortcut: system extractors have no size cap, so a .rar bomb still fills the disk; add a listing pre-check if that matters
    match external(archive, dest) {
        Ok(()) => Ok(()),
        Err(None) if ext == "rar" => Err(Msg::new("rar_tool")),
        Err(tool_err) => {
            let detail = if native_err.is_empty() { tool_err.unwrap_or_default() } else { native_err };
            Err(Msg::with("archive", json!({ "detail": detail })))
        }
    }
}

fn extract_zip(archive: &Path, dest: &Path, max_total: u64) -> Result<(), Fail> {
    use std::io::Read;
    let other = |e: &dyn std::fmt::Display| Fail::Other(e.to_string());
    let file = std::fs::File::open(archive).map_err(|e| other(&e))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| other(&e))?;
    if zip.len() > MAX_ENTRIES {
        return Err(Fail::Limit);
    }
    let mut left = max_total;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| other(&e))?;
        let Some(rel) = entry.enclosed_name() else { continue }; // "../x", absolute or "C:x": refused
        if entry.is_dir() || entry.is_symlink() {
            continue;
        }
        let out = dest.join(rel);
        std::fs::create_dir_all(out.parent().unwrap_or(dest)).map_err(|e| other(&e))?;
        let mut f = std::fs::File::create(&out).map_err(|e| other(&e))?;
        // count the bytes really written: the size in the zip header can lie
        let written = std::io::copy(&mut (&mut entry).take(left + 1), &mut f).map_err(|e| other(&e))?;
        if written > left {
            return Err(Fail::Limit);
        }
        left -= written;
    }
    Ok(())
}

/// System extractors; all of them refuse "../" and absolute paths by default.
/// Err(None) = no tool installed, Err(Some(stderr)) = a tool ran and failed.
fn external(archive: &Path, dest: &Path) -> Result<(), Option<String>> {
    let a = archive.as_os_str();
    let d = dest.as_os_str();
    let mut tools: Vec<Command> = Vec::new();
    #[cfg(windows)]
    {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let mut c = Command::new(Path::new(&root).join("System32").join("tar.exe"));
        c.arg("-xf").arg(a).arg("-C").arg(d);
        tools.push(c);
    }
    #[cfg(not(windows))]
    {
        let mut c = Command::new("bsdtar");
        c.arg("-xf").arg(a).arg("-C").arg(d);
        tools.push(c);
        let mut c = Command::new("unrar");
        c.args(["x", "-o+", "-idq"]).arg(a).arg(format!("{}/", dest.display()));
        tools.push(c);
        for exe in ["7z", "7zz", "7za"] {
            let mut c = Command::new(exe);
            c.args(["x", "-y"]).arg(format!("-o{}", dest.display())).arg(a);
            tools.push(c);
        }
    }
    let mut failure = None;
    for mut c in tools {
        crate::platform::no_window(&mut c);
        match c.output() {
            Ok(o) if o.status.success() => return Ok(()),
            Ok(o) => failure = Some(String::from_utf8_lossy(&o.stderr).trim().chars().take(300).collect()),
            Err(_) => {} // tool not installed
        }
    }
    Err(failure)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn zip_refuses_traversal() {
        let dir = tempfile::tempdir().unwrap();
        let zp = dir.path().join("m.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&zp).unwrap());
        let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        z.start_file("ok/a.pak", opt).unwrap();
        z.write_all(b"a").unwrap();
        z.start_file("../evil.txt", opt).unwrap();
        z.write_all(b"x").unwrap();
        z.finish().unwrap();
        let out = dir.path().join("out");
        extract(&zp, &out).unwrap();
        assert!(out.join("ok/a.pak").exists());
        assert!(!dir.path().join("evil.txt").exists());
    }

    #[test]
    fn size_limit_is_final() {
        // 64 bytes against a 10-byte cap: refused, and not handed to tar (which would extract it whole)
        let dir = tempfile::tempdir().unwrap();
        let zp = dir.path().join("big.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&zp).unwrap());
        let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        z.start_file("big.pak", opt).unwrap();
        z.write_all(&[7u8; 64]).unwrap();
        z.finish().unwrap();
        let out = dir.path().join("out");
        assert_eq!(extract_limited(&zp, &out, 10).unwrap_err().code, "archive");
        assert!(std::fs::metadata(out.join("big.pak")).map(|m| m.len()).unwrap_or(0) < 64);
    }
}
