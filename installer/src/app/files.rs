//! Small file helpers.

use std::path::Path;

/// Writes `data` so a reader never sees half of it: a temporary file beside it, then a rename
/// (retried for a moment: on Windows a reader, such as the game reading truekeys.ini, can hold it
/// briefly).
pub fn atomic_write(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::{ErrorKind, Write};
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let base = format!(".{name}.tmp-{}", std::process::id());
    let mut tmp = path.with_file_name(&base);
    let mut suffix = 0;
    let mut file = loop {
        match std::fs::File::create_new(&tmp) {
            Ok(file) => break file,
            Err(e) if e.kind() == ErrorKind::AlreadyExists && suffix < 32 => {
                suffix += 1;
                tmp = path.with_file_name(format!("{base}-{suffix}"));
            }
            Err(e) => return Err(e),
        }
    };
    let result = file.write_all(data);
    drop(file);
    let result = result.and_then(|()| {
        let mut last = None;
        for i in 0..7u64 {
            match std::fs::rename(&tmp, path) {
                Ok(()) => return Ok(()),
                Err(e) if e.kind() == ErrorKind::PermissionDenied || e.raw_os_error() == Some(32) => {
                    last = Some(e);
                    std::thread::sleep(std::time::Duration::from_millis(120 * (i + 1)));
                }
                Err(e) => return Err(e),
            }
        }
        Err(last.unwrap_or_else(|| std::io::Error::other("rename failed")))
    });
    if result.is_err() { let _ = std::fs::remove_file(&tmp); }
    result
}

#[cfg(test)]
mod staging_tests {
    use super::*;
    #[test]
    fn editor_occupied_staging_is_preserved() {
        let dir = std::env::temp_dir().join(format!("truekeys-rc4-staging-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ini = dir.join("truekeys.ini");
        let occupied = dir.join(format!(".truekeys.ini.tmp-{}", std::process::id()));
        std::fs::write(&ini, "old").unwrap();
        std::fs::write(&occupied, "other").unwrap();
        atomic_write(&ini, b"new").unwrap();
        assert_eq!(std::fs::read_to_string(&ini).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(&occupied).unwrap(), "other");
        std::fs::remove_dir_all(dir).unwrap();
    }
}

/// The file's text, with `\0`-free UTF-8 (lossy) and a size limit; None when missing.
pub fn read_text(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() > 4 << 20 {
        return None;
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}
