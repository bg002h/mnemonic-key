//! Writing a set of public files into a directory (`mk gen-man`, `mk vectors`).
//!
//! Each file is made beside its name and renamed over it, so a link or a FIFO
//! that stands at the name is never written through. One that is seen before is
//! refused, with nothing written. The mode is the umask's: these files hold
//! nothing private. (`mk encode --out` is `mnemonic_io_lib::write`'s.)

use std::io::Write;
use std::path::Path;

use crate::error::{CliError, Result};

/// Write `files`, `(name, content)`, into `dir`, created if absent, and say on
/// stderr how many files that were there were replaced.
pub fn fill_dir(dir: &Path, files: &[(String, Vec<u8>)]) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut replaced = 0usize;
    for (name, _) in files {
        match std::fs::symlink_metadata(dir.join(name)) {
            Ok(m) if m.is_file() => replaced += 1,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
            Ok(_) => {
                return Err(CliError::Refused(format!(
                    "{name} in the --out directory is a link or not a regular file, so nothing \
                     was written. Move it away, or name another directory."
                )));
            }
        }
    }
    for (name, content) in files {
        let new = dir.join(format!("{name}.{}.tmp", std::process::id()));
        // A file that stands at this name is not ours to remove.
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&new)?;
        let written = file.write_all(content);
        drop(file);
        let written = written.and_then(|()| std::fs::rename(&new, dir.join(name)));
        if let Err(e) = written {
            let _ = std::fs::remove_file(&new);
            return Err(e.into());
        }
    }
    if replaced > 0 {
        let files = if replaced == 1 { "file" } else { "files" };
        let dir = crate::stdio_contract::shell_word(dir)
            .unwrap_or_else(|| "the --out directory".to_string());
        eprintln!("mk: replaced {replaced} {files} in {dir}");
    }
    Ok(())
}
