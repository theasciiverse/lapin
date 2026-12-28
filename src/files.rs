//! The places where Lapin keeps its files: the wins, and the
//! levels which are given by name only.

use {
    crate::persist::FORMATS,
    std::{
        env,
        ffi::OsStr,
        fs,
        path::{
            Path,
            PathBuf,
        },
    },
};

/// `$XDG_STATE_HOME/lapin`, by default `~/.local/state/lapin`
/// (`%LOCALAPPDATA%\lapin` on Windows). Tests have none.
pub fn state_dir() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| if cfg!(windows) {
            dirs::data_local_dir()
        } else {
            dirs::home_dir().map(|home| home.join(".local/state"))
        })
        .map(|dir| dir.join("lapin"))
}

/// The file of wins. One which upstream's Lapin wrote in the
/// data folder is copied here, once.
pub fn wins_path() -> Option<PathBuf> {
    let dir = state_dir()?;
    let path = dir.join("wins");
    if !path.exists() {
        if let Some(old) = dirs::data_local_dir().map(|d| d.join("lapin/wins")) {
            if old != path && old.exists() {
                let copied = fs::create_dir_all(&dir).and_then(|_| fs::copy(&old, &path));
                info!("wins copied from {:?}: {:?}", &old, copied);
            }
        }
    }
    Some(path)
}

/// Where a file given on the command line is.
///
/// A path with a folder in it (even `./`) and a file which exists in
/// the current folder are taken as they are. Any other bare name is in
/// the `levels` folder of the state dir: a launcher may start Lapin in
/// a folder which doesn't survive an update.
///
/// A name without extension means the file with one, when it exists:
/// saving "mine" writes "mine.mpack".
pub fn level_path(given: &Path) -> PathBuf {
    level_path_in(given, state_dir())
}

fn existing(path: &Path) -> Option<PathBuf> {
    if path.is_file() {
        return Some(path.to_path_buf());
    }
    if path.extension().is_some() {
        return None;
    }
    FORMATS.iter()
        .rev() // MessagePack is the default
        .map(|format| path.with_extension(format.key()))
        .find(|path| path.is_file())
}

fn level_path_in(given: &Path, state_dir: Option<PathBuf>) -> PathBuf {
    if let Some(path) = existing(given) {
        return path;
    }
    let is_bare = given.file_name() == Some(given.as_os_str())
        && given.as_os_str() != OsStr::new("");
    match state_dir {
        Some(dir) if is_bare => {
            let levels = dir.join("levels");
            if let Err(e) = fs::create_dir_all(&levels) {
                warn!("can't create {:?}: {:?}", &levels, e);
            }
            let path = levels.join(given);
            existing(&path).unwrap_or(path)
        }
        _ => given.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_names_are_in_the_levels_folder() {
        let dir = env::temp_dir().join(format!("lapin-test-{}", std::process::id()));
        let place = |s: &str| level_path_in(Path::new(s), Some(dir.clone()));
        assert_eq!(place("mine.json"), dir.join("levels").join("mine.json"));
        assert_eq!(place("./mine.json"), Path::new("./mine.json"));
        assert_eq!(place("some/mine.json"), Path::new("some/mine.json"));
        // tests run in the folder of Cargo.toml
        assert_eq!(place("Cargo.toml"), Path::new("Cargo.toml"));
        // saving "mine" writes "mine.mpack", which "mine" then means
        fs::write(dir.join("levels/mine.mpack"), "").unwrap();
        assert_eq!(place("mine"), dir.join("levels").join("mine.mpack"));
        assert_eq!(place("other"), dir.join("levels").join("other"));
        fs::remove_dir_all(&dir).unwrap();
    }
}
