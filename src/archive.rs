//! Extracts .zip and .7z with pure Rust and .rar with a system tool. Paths that escape the
//! target are refused, and every route is held to the same size cap (zip-bomb protection).

use crate::store::{Msg, Res};
use serde_json::json;
use std::io::{Read, Seek};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

const MAX_TOTAL: u64 = 16 << 30; // 16 GiB: a mod archive bigger than this is a zip bomb
const MAX_ENTRIES: usize = 200_000;

/// Why an extraction stopped: the size/entry cap, or anything else (with a message).
enum Fail {
    Limit,
    Other(String),
}

pub fn extract(archive: &Path, dest: &Path) -> Res<()> {
    extract_limited(archive, dest, MAX_TOTAL)
}

fn extract_limited(archive: &Path, dest: &Path, max_total: u64) -> Res<()> {
    let ext = archive.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    // .zip and .7z never fall back to a system tool: a crafted archive could fail the native
    // reader on purpose to get extracted by a tool without our checks
    let result = match ext.as_str() {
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
        // .rar has no pure Rust reader. Only real RAR data goes to the system tool: it reads many
        // formats (tar, cpio, iso …) whose links or device entries a renamed file could carry.
        "rar" if is_rar(archive) => external(archive, dest, max_total),
        _ => Err(Fail::Other("not a RAR archive".into())),
    };
    match result {
        Ok(()) => Ok(()),
        Err(Fail::Limit) => Err(Msg::with("archive", json!({ "detail": "archive too large" }))),
        Err(Fail::Other(e)) if e.is_empty() => Err(Msg::new("rar_tool")),
        Err(Fail::Other(e)) => Err(Msg::with("archive", json!({ "detail": e }))),
    }
}

/// RAR 1.5-4.x ("Rar!\x1a\x07\x00") or RAR 5 ("Rar!\x1a\x07\x01\x00") signature.
fn is_rar(path: &Path) -> bool {
    let mut head = [0u8; 8];
    let n = std::fs::File::open(path).and_then(|mut f| f.read(&mut head)).unwrap_or(0);
    head[..n].starts_with(b"Rar!\x1a\x07\x00") || head[..n].starts_with(b"Rar!\x1a\x07\x01\x00")
}

/// True when `dir` holds more than `max_total` bytes or more than MAX_ENTRIES files and folders
/// (symlinks not followed; the walk stops as soon as the entry cap is passed).
fn over_cap(dir: &Path, max_total: u64) -> bool {
    let (mut bytes, mut entries, mut stack) = (0u64, 0usize, vec![dir.to_path_buf()]);
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            entries += 1;
            if entries > MAX_ENTRIES {
                return true;
            }
            match e.metadata() {
                Ok(m) if m.is_dir() => stack.push(e.path()),
                Ok(m) => bytes += m.len(),
                Err(_) => {}
            }
        }
    }
    bytes > max_total
}

fn extract_zip(archive: &Path, dest: &Path, max_total: u64) -> Result<(), Fail> {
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

/// System extractors (all refuse "../" and absolute paths by default), watched against the size
/// and entry caps: past them the tool is stopped. Fail::Other("") = no tool installed.
fn external(archive: &Path, dest: &Path, max_total: u64) -> Result<(), Fail> {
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
    let mut failure = String::new();
    for mut c in tools {
        let _ = std::fs::remove_dir_all(dest); // each tool starts from an empty folder
        std::fs::create_dir_all(dest).map_err(|e| Fail::Other(e.to_string()))?;
        // stderr goes to a file: a pipe nobody reads could fill up and stall the tool
        let mut log = tempfile::tempfile().map_err(|e| Fail::Other(e.to_string()))?;
        let log_out = log.try_clone().map_err(|e| Fail::Other(e.to_string()))?;
        crate::platform::no_window(&mut c);
        c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(log_out);
        let Ok(mut child) = c.spawn() else { continue }; // tool not installed
        // shortcut: polled every 200 ms, so a bomb can overshoot the cap by what it writes in that time (into a temp folder that is deleted afterwards); use a job object / write quota if that matters
        let status = loop {
            if over_cap(dest, max_total) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Fail::Limit);
            }
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) => std::thread::sleep(Duration::from_millis(200)),
                Err(_) => break None,
            }
        };
        if over_cap(dest, max_total) {
            return Err(Fail::Limit); // finished between two checks
        }
        if status.is_some_and(|s| s.success()) {
            return Ok(());
        }
        let mut err = String::new();
        let _ = log.rewind().and_then(|_| log.read_to_string(&mut err));
        failure = err.trim().chars().take(300).collect::<String>();
        if failure.is_empty() {
            failure = "extraction failed".into();
        }
    }
    Err(Fail::Other(failure))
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
    fn renamed_files_never_reach_the_system_tool() {
        // a zip (or tar, iso …) renamed to .rar is refused before any extractor runs
        let dir = tempfile::tempdir().unwrap();
        let fake = dir.path().join("mod.rar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&fake).unwrap());
        z.start_file("a.pak", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(b"a").unwrap();
        z.finish().unwrap();
        let out = dir.path().join("out");
        assert_eq!(extract(&fake, &out).unwrap_err().args["detail"], "not a RAR archive");
        assert!(!out.join("a.pak").exists());
        std::fs::write(&fake, b"Rar!\x1a\x07\x01\x00rest").unwrap();
        assert!(is_rar(&fake));
        std::fs::write(&fake, b"Rar").unwrap();
        assert!(!is_rar(&fake));
        // unknown extensions are refused too
        let other = dir.path().join("mod.tar");
        std::fs::write(&other, b"x").unwrap();
        assert!(extract(&other, &out).is_err());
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
        // the system-tool route (used for .rar) is held to the same cap
        match external(&zp, &out, 10) {
            Err(Fail::Other(e)) if e.is_empty() => {} // no extractor installed here (e.g. the Linux build image)
            Err(Fail::Limit) => {}
            Ok(()) => panic!("the size cap was bypassed"),
            Err(Fail::Other(e)) => panic!("unexpected failure: {e}"),
        }
        // ...and still extracts normally under the cap
        let ok = dir.path().join("ok");
        match external(&zp, &ok, 1 << 20) {
            Err(Fail::Other(e)) if e.is_empty() => {}
            Ok(()) => assert_eq!(std::fs::read(ok.join("big.pak")).unwrap().len(), 64),
            Err(_) => panic!("extraction under the cap failed"),
        }
    }
}
