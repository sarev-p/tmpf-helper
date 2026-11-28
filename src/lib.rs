use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_ATTEMPTS: u32 = 32;

#[derive(Debug)]
pub struct TempFile {
    path: PathBuf,
    file: File,
    keep: bool,
}

impl TempFile {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn keep(&mut self) {
        self.keep = true;
    }

    pub fn is_kept(&self) -> bool {
        self.keep
    }

    pub fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.file.write_all(bytes)?;
        self.file.sync_all()
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_file(&self.path);
        }
    }
}

pub fn create_temp(prefix: &str, suffix: &str, dir: Option<&Path>) -> io::Result<TempFile> {
    let base = match dir {
        Some(path) => path.to_path_buf(),
        None => env::temp_dir(),
    };
    if !base.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("temp directory not found: {}", base.display()),
        ));
    }

    let pid = std::process::id();
    for attempt in 0..MAX_ATTEMPTS {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let name = format!("{}{}-{}-{}{}", prefix, pid, nanos, attempt, suffix);
        let path = base.join(name);

        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => {
                if let Err(error) = set_private_permissions(&file) {
                    let _ = fs::remove_file(&path);
                    return Err(error);
                }
                return Ok(TempFile {
                    path,
                    file,
                    keep: false,
                });
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not create a unique temp file",
    ))
}

pub fn write_temp(
    prefix: &str,
    suffix: &str,
    dir: Option<&Path>,
    bytes: &[u8],
) -> io::Result<TempFile> {
    let mut temp = create_temp(prefix, suffix, dir)?;
    temp.write_all(bytes)?;
    Ok(temp)
}

fn set_private_permissions(file: &File) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = file.metadata()?.permissions();
        permissions.set_mode(0o600);
        file.set_permissions(permissions)?;
    }
    Ok(())
}

pub fn run_command(command: &str, path: &Path) -> io::Result<ExitStatus> {
    let script = format!("{} \"$TMPF_PATH\"", command);
    Command::new("sh")
        .arg("-c")
        .arg(script)
        .env("TMPF_PATH", path)
        .status()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn cleanup(path: &Path) {
        let _ = fs::remove_file(path);
    }

    #[test]
    fn creates_and_removes_file() {
        let path;
        {
            let temp = create_temp("tmpf-test-", ".csv", None).unwrap();
            path = temp.path().to_path_buf();
            assert!(path.exists());
        }
        assert!(!path.exists());
    }

    #[test]
    fn keep_preserves_file() {
        let path;
        {
            let mut temp = create_temp("tmpf-keep-", ".csv", None).unwrap();
            path = temp.path().to_path_buf();
            temp.keep();
        }
        assert!(path.exists());
        cleanup(&path);
    }

    #[test]
    fn writes_content_and_suffix() {
        let temp = write_temp("tmpf-content-", ".csv", None, b"id,amount\n1,42\n").unwrap();
        assert!(temp.path().to_string_lossy().ends_with(".csv"));
        let text = fs::read_to_string(temp.path()).unwrap();
        assert_eq!(text, "id,amount\n1,42\n");
    }

    #[test]
    fn paths_are_unique() {
        let first = create_temp("tmpf-unique-", ".csv", None).unwrap();
        let second = create_temp("tmpf-unique-", ".csv", None).unwrap();
        assert_ne!(first.path(), second.path());
    }

    #[cfg(unix)]
    #[test]
    fn permissions_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let temp = create_temp("tmpf-mode-", ".csv", None).unwrap();
        let mode = fs::metadata(temp.path()).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}
