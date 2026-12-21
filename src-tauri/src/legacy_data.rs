//! Brings the data over from the folder used before the app changed its identifier (D-109).
//!
//! It copies and never moves, so the old folder stays as it was. The database goes last and is
//! renamed into place: until then the new folder has none, so an interrupted copy starts again.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{
    DATABASE_FILE, applog, db,
    error::{AppError, AppResult},
};

const APP_SUFFIX: &str = ".agendo";
const OLD_PREFIX: &str = "com.";

fn failure(error: io::Error) -> AppError {
    AppError::Io(format!(
        "no se pudieron copiar los datos de la versión anterior: {error}"
    ))
}

/// The folder of an earlier version beside `dir`, the one used last if there were several. A
/// debug build only finds another debug folder, never the real data (D-53).
fn find(dir: &Path) -> Option<PathBuf> {
    let name = dir.file_name()?.to_str()?;
    let suffix = &name[name.rfind(APP_SUFFIX)?..];
    fs::read_dir(dir.parent()?)
        .ok()?
        .filter_map(Result::ok)
        .filter(|entry| {
            entry.file_name().to_str().is_some_and(|other| {
                other != name && other.starts_with(OLD_PREFIX) && other.ends_with(suffix)
            })
        })
        .filter_map(|entry| {
            let used = fs::metadata(entry.path().join(DATABASE_FILE))
                .and_then(|data| data.modified())
                .ok()?;
            Some((used, entry.path()))
        })
        .max()
        .map(|(_, path)| path)
}

/// The database has its own copy; its sidecars, the log and unfinished files stay behind.
fn is_copied(name: &str) -> bool {
    !name.starts_with(DATABASE_FILE)
        && !name.starts_with(applog::LOG_FILE)
        && !name.ends_with(".tmp")
}

fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if !entry.file_name().to_str().is_some_and(is_copied) {
            continue;
        }
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Copies the earlier data into `dir` when it has no database yet. Returns where it came from.
pub fn import(dir: &Path) -> AppResult<Option<PathBuf>> {
    let database = dir.join(DATABASE_FILE);
    if database.exists() {
        return Ok(None);
    }
    let Some(old) = find(dir) else {
        return Ok(None);
    };
    copy_folder(&old, dir).map_err(failure)?;
    // Not a file copy: this also takes what is still in the WAL.
    let source = db::open_snapshot_source(&old.join(DATABASE_FILE))?;
    db::backup::create(&source, &database, &[])?;
    Ok(Some(old))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{db::MIGRATIONS, test_support::TempDir};

    const NEW: &str = "io.github.someone.agendo";

    fn seed(dir: &Path, title: &str) -> rusqlite::Connection {
        let conn = db::open(&dir.join(DATABASE_FILE), &MIGRATIONS).expect("open");
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('theme', ?1)",
            [title],
        )
        .expect("insert");
        conn
    }

    fn theme(dir: &Path) -> String {
        db::open(&dir.join(DATABASE_FILE), &MIGRATIONS)
            .expect("open")
            .query_row("SELECT value FROM settings WHERE key = 'theme'", [], |r| {
                r.get(0)
            })
            .expect("theme")
    }

    #[test]
    fn copies_everything_once_and_leaves_the_old_folder_alone() {
        let temp = TempDir::new();
        let (old, new) = (
            temp.path().join("com.someone.agendo"),
            temp.path().join(NEW),
        );
        // Still open: the last changes are only in the WAL.
        let conn = seed(&old, "dark");
        fs::create_dir_all(old.join("attachments")).expect("dir");
        fs::write(old.join("attachments").join("abc"), "imagen").expect("file");
        fs::write(old.join("agendo.log"), "viejo").expect("log");

        assert_eq!(import(&new).expect("import"), Some(old.clone()));
        assert_eq!(theme(&new), "dark");
        assert_eq!(
            fs::read_to_string(new.join("attachments").join("abc")).expect("copied"),
            "imagen"
        );
        assert!(!new.join("agendo.log").exists());
        assert!(old.join("attachments").join("abc").exists());

        conn.execute(
            "UPDATE settings SET value = 'light' WHERE key = 'theme'",
            [],
        )
        .expect("update");
        assert_eq!(import(&new).expect("again"), None);
        assert_eq!(theme(&new), "dark", "newer data must never be replaced");
    }

    #[test]
    fn copies_a_database_that_was_closed() {
        let temp = TempDir::new();
        let (old, new) = (
            temp.path().join("com.someone.agendo"),
            temp.path().join(NEW),
        );
        drop(seed(&old, "dark"));
        assert!(import(&new).expect("import").is_some());
        assert_eq!(theme(&new), "dark");
    }

    #[test]
    fn a_damaged_database_is_an_error_and_never_an_empty_start() {
        let temp = TempDir::new();
        let (old, new) = (
            temp.path().join("com.someone.agendo"),
            temp.path().join(NEW),
        );
        fs::create_dir_all(&old).expect("dir");
        fs::write(old.join(DATABASE_FILE), "esto no es una base de datos").expect("file");
        assert!(import(&new).is_err());
        assert!(!new.join(DATABASE_FILE).exists());
    }

    #[test]
    fn debug_and_real_data_never_mix_and_a_first_start_finds_nothing() {
        let temp = TempDir::new();
        let real = temp.path().join("com.someone.agendo");
        drop(seed(&real, "dark"));
        assert_eq!(
            import(&temp.path().join(format!("{NEW}.dev"))).expect("dev"),
            None
        );

        let other = TempDir::new();
        drop(seed(&other.path().join("com.someone.agendo.dev"), "dark"));
        assert_eq!(import(&other.path().join(NEW)).expect("real"), None);
        // `MIAGENDA_DATA_DIR` points to a folder with any name.
        assert_eq!(import(&temp.path().join("scratch")).expect("any"), None);
    }
}
