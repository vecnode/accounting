//! Where the vault is, and why it is there.
//!
//! The vault is a folder a person owns, not the application's private storage: it is
//! pointed at, remembered, and refused when it sits inside a repository. That contract
//! is this application's, so it stays here. What the suite shares — that the operating
//! system's per-user data folder is a last resort and that a folder is only chosen after
//! it proves writable — comes from [`vn_platform::paths`].
//!
//! The environment arrives as a value rather than being read from the process, so a
//! test can ask "what would happen on a machine whose HOME is this?" without changing
//! the machine.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::StoreError;

/// The folder name the application owns in the home directory.
pub const VAULT_FOLDER: &str = ".accounting";

/// The folder earlier releases used. It is read once so existing vaults migrate.
pub const LEGACY_VAULT_FOLDER: &str = ".vn-finance";

/// The environment variable that names a vault folder.
pub const DATA_DIR_ENV: &str = "ACCOUNTING_DATA_DIR";
/// The pre-rename spelling of [`DATA_DIR_ENV`], still honoured.
pub const LEGACY_DATA_DIR_ENV: &str = "VN_FINANCE_DATA_DIR";
/// Set to `1` to allow a vault inside this application's repository, for development.
pub const ALLOW_IN_REPO_ENV: &str = "ACCOUNTING_ALLOW_IN_REPO";
/// The pre-rename spelling of [`ALLOW_IN_REPO_ENV`], still honoured.
pub const LEGACY_ALLOW_IN_REPO_ENV: &str = "VN_FINANCE_ALLOW_IN_REPO";

/// The file name the ledger uses.
pub const LEDGER_INVOICES: &str = "ledger/invoices.jsonl";
/// The file name the completions use.
pub const OBLIGATION_COMPLETIONS: &str = "obligations/completions.jsonl";
/// The file name the audit log uses.
pub const AUDIT_LOG: &str = "audit/audit.jsonl";
/// The profile's file name.
pub const PROFILE_FILE: &str = "profile.json";
/// The window's own preferences: today, the theme.
pub const SETTINGS_FILE: &str = "settings.json";
/// The archived-documents folder.
pub const DOCUMENTS_DIR: &str = "documents";
/// The document index's file name.
pub const DOCUMENT_INDEX: &str = "documents/index.json";

/// The environment the location logic reads.
///
/// A value, not a global: the process environment is read once at startup and
/// passed in, so a test states the machine it is pretending to be.
#[derive(Debug, Clone, Default)]
pub struct Env {
    vars: BTreeMap<String, String>,
    windows: bool,
}

impl Env {
    /// The real process environment.
    #[must_use]
    pub fn from_process() -> Self {
        let mut vars = BTreeMap::new();
        for key in [
            "USERPROFILE",
            "HOME",
            "APPDATA",
            "LOCALAPPDATA",
            "XDG_DATA_HOME",
            DATA_DIR_ENV,
            LEGACY_DATA_DIR_ENV,
            ALLOW_IN_REPO_ENV,
            LEGACY_ALLOW_IN_REPO_ENV,
            // The rule pack's door: the window has no command line, so a pack outside
            // the ones the application looks for can only arrive this way.
            crate::pack::PACK_ENV,
            crate::pack::LEGACY_PACK_ENV,
        ] {
            if let Ok(value) = std::env::var(key) {
                vars.insert(key.to_owned(), value);
            }
        }
        Self {
            vars,
            windows: cfg!(windows),
        }
    }

    /// An environment for a test, with the variables it names.
    #[must_use]
    pub fn for_test(vars: &[(&str, &str)], windows: bool) -> Self {
        Self {
            vars: vars
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                .collect(),
            windows,
        }
    }

    /// One variable, when it is set.
    #[must_use]
    pub fn var(&self, key: &str) -> Option<&str> {
        self.vars.get(key).map(String::as_str)
    }

    /// One variable, treating blank as unset — which is how the reference reads them.
    #[must_use]
    pub fn non_blank(&self, key: &str) -> Option<&str> {
        self.var(key).filter(|value| !value.trim().is_empty())
    }

    /// The vault folder this environment names, if it names one.
    ///
    /// The pre-rename variable is the fallback, so a shortcut written before the name
    /// changed keeps working without the new spelling losing precedence.
    #[must_use]
    pub fn data_dir_override(&self) -> Option<&str> {
        self.non_blank(DATA_DIR_ENV)
            .or_else(|| self.non_blank(LEGACY_DATA_DIR_ENV))
    }

    /// Whether this environment explicitly allows a vault inside the application's repo.
    ///
    /// This is a deliberate escape hatch for development in a sandbox whose only
    /// writable folder is the checkout. It is never the default: a vault at the root of
    /// the repository is refused without it.
    #[must_use]
    pub fn allow_in_repo(&self) -> bool {
        let enabled = |key: &str| self.non_blank(key).is_some_and(|value| value.trim() == "1");
        enabled(ALLOW_IN_REPO_ENV) || enabled(LEGACY_ALLOW_IN_REPO_ENV)
    }

    /// Whether this is pretending to be Windows.
    #[must_use]
    pub fn is_windows(&self) -> bool {
        self.windows
    }

    /// The home directory the platform would report.
    #[must_use]
    pub fn home(&self) -> Option<PathBuf> {
        let key = if self.windows { "USERPROFILE" } else { "HOME" };
        self.non_blank(key).map(PathBuf::from)
    }
}

/// Where the vault folder came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VaultLocationSource {
    /// A flag on this run.
    Flag,
    /// `ACCOUNTING_DATA_DIR`.
    Env,
    /// The folder remembered in the pointer file.
    Pointer,
    /// The default.
    Default,
}

impl VaultLocationSource {
    /// The phrase the interface uses for it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Flag => "flag",
            Self::Env => "env",
            Self::Pointer => "pointer",
            Self::Default => "default",
        }
    }
}

/// The small file that remembers the folder someone picked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultPointer {
    /// The folder.
    pub path: String,
    /// When it was chosen.
    #[serde(default)]
    pub chosen_at: String,
    /// Which interface chose it, for the audit line.
    #[serde(default)]
    pub by: String,
}

/// Which folder is the vault, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedVault {
    /// The folder.
    pub dir: PathBuf,
    /// Where that choice came from.
    pub source: VaultLocationSource,
    /// The pointer file, whether or not it exists.
    pub pointer_path: PathBuf,
    /// What the pointer said, when it was the thing that decided.
    pub pointer: Option<VaultPointer>,
}

/// Where the vault lives when nobody said otherwise.
///
/// The home folder is the stable location a person can back up by hand, and it is where
/// the existing vaults are. The platform's per-user data folder is only a fallback for
/// a home folder that refuses a write.
#[must_use]
pub fn default_data_dir(env: &Env) -> PathBuf {
    if env.is_windows() {
        return env.home().unwrap_or_default().join(VAULT_FOLDER);
    }
    let base = match env.non_blank("XDG_DATA_HOME") {
        Some(xdg) => PathBuf::from(xdg),
        None => env.home().unwrap_or_default().join(".local").join("share"),
    };
    base.join("accounting")
}

/// The default folder earlier releases used, read once so an existing vault is not lost.
#[must_use]
pub fn legacy_data_dir(env: &Env) -> PathBuf {
    if env.is_windows() {
        return env.home().unwrap_or_default().join(LEGACY_VAULT_FOLDER);
    }
    let base = match env.non_blank("XDG_DATA_HOME") {
        Some(xdg) => PathBuf::from(xdg),
        None => env.home().unwrap_or_default().join(".local").join("share"),
    };
    base.join("vn-finance")
}

/// Folders the platform offers when the folder in the home directory cannot be written.
fn fallback_data_dirs(env: &Env) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if env.is_windows() {
        if let Some(roaming) = env.non_blank("APPDATA") {
            dirs.push(PathBuf::from(roaming).join("accounting"));
        }
        if let Some(local) = env.non_blank("LOCALAPPDATA") {
            let dir = PathBuf::from(local).join("accounting");
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    } else if cfg!(target_os = "macos")
        && let Some(home) = env.home()
    {
        dirs.push(
            home.join("Library")
                .join("Application Support")
                .join("accounting"),
        );
    }
    dirs
}

/// The default folder, after moving a pre-rename vault into its new name.
///
/// The move is a rename inside the same home directory: no record is copied or rewritten.
/// If the rename cannot be made, the old folder is used where it is — being unable to
/// migrate is never a reason to open an empty vault silently.
fn adopt_legacy_default(env: &Env) -> Option<PathBuf> {
    let legacy = legacy_data_dir(env);
    let current = default_data_dir(env);
    if legacy == current || !legacy.is_dir() || current.exists() {
        return None;
    }
    if std::fs::rename(&legacy, &current).is_ok() {
        Some(current)
    } else {
        Some(legacy)
    }
}

/// The pointer file's path. It lives beside the default vault, never inside a chosen
/// one, because a file that says where the vault is cannot live where you would have
/// to find it first.
#[must_use]
pub fn vault_pointer_path(env: &Env) -> PathBuf {
    default_data_dir(env).join("vault-location.json")
}

/// Read the remembered folder.
///
/// A pointer that cannot be read is **not** a reason to lose access to the data: it
/// is ignored, and resolution falls back to the default, which the interface can then
/// offer to change again.
#[must_use]
pub fn read_vault_pointer(env: &Env) -> Option<VaultPointer> {
    read_pointer_at(&vault_pointer_path(env))
}

fn read_pointer_at(path: &Path) -> Option<VaultPointer> {
    let file = vn_platform::store::JsonFile::<serde_json::Value>::new(path);
    let load = file.load();
    if !load.is_loaded() {
        return None;
    }
    let path = load
        .value
        .get("path")
        .and_then(serde_json::Value::as_str)?
        .trim()
        .to_owned();
    if path.is_empty() {
        return None;
    }
    Some(VaultPointer {
        path,
        chosen_at: load
            .value
            .get("chosenAt")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        by: load
            .value
            .get("by")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("desconhecido")
            .to_owned(),
    })
}

/// Remember the chosen folder.
///
/// # Errors
///
/// [`StoreError::Io`] when the pointer cannot be written.
pub fn write_vault_pointer(dir: &Path, by: &str, at: &str, env: &Env) -> Result<VaultPointer, StoreError> {
    let pointer = VaultPointer {
        path: absolute(dir).display().to_string(),
        chosen_at: at.to_owned(),
        by: by.to_owned(),
    };
    let mut text = serde_json::to_string_pretty(&pointer).map_err(|error| StoreError::Io {
        path: vault_pointer_path(env).display().to_string(),
        message: error.to_string(),
    })?;
    text.push('\n');
    vn_platform::store::write_atomic(&vault_pointer_path(env), text.as_bytes()).map_err(|error| {
        StoreError::Io {
            path: vault_pointer_path(env).display().to_string(),
            message: error.to_string(),
        }
    })?;
    Ok(pointer)
}

/// Which folder is the vault, and why.
#[must_use]
pub fn resolve_vault_location(explicit: Option<&Path>, env: &Env) -> ResolvedVault {
    let pointer_path = vault_pointer_path(env);
    if let Some(dir) = explicit.filter(|dir| !dir.as_os_str().is_empty()) {
        return ResolvedVault {
            dir: absolute(dir),
            source: VaultLocationSource::Flag,
            pointer_path,
            pointer: None,
        };
    }
    if let Some(from_env) = env.data_dir_override() {
        return ResolvedVault {
            dir: absolute(Path::new(from_env)),
            source: VaultLocationSource::Env,
            pointer_path,
            pointer: None,
        };
    }
    // Move the pre-rename default before looking for the pointer it may hold.
    let preferred = adopt_legacy_default(env).unwrap_or_else(|| default_data_dir(env));
    let pointer_path = preferred.join("vault-location.json");
    let pointer = read_pointer_at(&pointer_path).or_else(|| read_pointer_at(&vault_pointer_path(env)));
    if let Some(pointer) = pointer {
        return ResolvedVault {
            dir: absolute(Path::new(&pointer.path)),
            source: VaultLocationSource::Pointer,
            pointer_path,
            pointer: Some(pointer),
        };
    }
    ResolvedVault {
        dir: default_vault(env, &preferred),
        source: VaultLocationSource::Default,
        pointer_path,
        pointer: None,
    }
}

/// The default folder, after the suite's writability probe.
///
/// `~/.accounting` is tried first. A machine where it cannot be written falls back to
/// the platform's per-user data folder, but never when the preferred folder already
/// holds a vault: switching to an empty folder would look like the records had vanished.
fn default_vault(env: &Env, preferred: &Path) -> PathBuf {
    if vn_platform::paths::probe(preferred) {
        return preferred.to_path_buf();
    }
    if looks_like_vault(preferred) {
        return preferred.to_path_buf();
    }
    for fallback in fallback_data_dirs(env) {
        if fallback != preferred && vn_platform::paths::probe(&fallback) {
            return fallback;
        }
    }
    preferred.to_path_buf()
}

/// Make a path absolute without touching the filesystem's symlinks.
#[must_use]
pub fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// `true` when the folder already holds vault data.
#[must_use]
pub fn looks_like_vault(dir: &Path) -> bool {
    dir.join(PROFILE_FILE).exists() || dir.join(DOCUMENTS_DIR).is_dir() || dir.join(LEDGER_INVOICES).exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    type Problem = Box<dyn std::error::Error>;

    #[test]
    fn the_default_folder_carries_the_new_name_on_both_platform_families() {
        let windows = Env::for_test(&[("USERPROFILE", r"C:\Users\ana")], true);
        assert_eq!(
            default_data_dir(&windows),
            PathBuf::from(r"C:\Users\ana").join(VAULT_FOLDER)
        );
        assert_eq!(
            legacy_data_dir(&windows),
            PathBuf::from(r"C:\Users\ana").join(LEGACY_VAULT_FOLDER)
        );

        let unix = Env::for_test(&[("HOME", "/home/ana"), ("XDG_DATA_HOME", "/data")], false);
        assert_eq!(default_data_dir(&unix), PathBuf::from("/data").join("accounting"));
        assert_eq!(legacy_data_dir(&unix), PathBuf::from("/data").join("vn-finance"));
    }

    #[test]
    fn the_new_environment_variable_wins_and_the_legacy_one_still_works() -> Result<(), Problem> {
        let temp = tempfile::tempdir()?;
        let chosen = temp.path().join("chosen");
        let other = temp.path().join("other");
        let both = Env::for_test(
            &[
                (DATA_DIR_ENV, &chosen.display().to_string()),
                (LEGACY_DATA_DIR_ENV, &other.display().to_string()),
            ],
            true,
        );
        let resolved = resolve_vault_location(None, &both);
        assert_eq!(resolved.source, VaultLocationSource::Env);
        assert_eq!(resolved.dir, absolute(&chosen));

        let legacy_only = Env::for_test(&[(LEGACY_DATA_DIR_ENV, &other.display().to_string())], true);
        let resolved = resolve_vault_location(None, &legacy_only);
        assert_eq!(resolved.source, VaultLocationSource::Env);
        assert_eq!(resolved.dir, absolute(&other));
        Ok(())
    }

    #[test]
    fn a_pre_rename_default_vault_moves_to_the_new_folder_without_losing_a_byte() -> Result<(), Problem> {
        let temp = tempfile::tempdir()?;
        let home = temp.path();
        let old = home.join(LEGACY_VAULT_FOLDER);
        std::fs::create_dir_all(&old)?;
        let profile = old.join(PROFILE_FILE);
        std::fs::write(&profile, "{\"name\":\"Uma Pessoa\"}")?;
        let env = Env::for_test(&[("USERPROFILE", &home.display().to_string())], true);

        let resolved = resolve_vault_location(None, &env);
        assert_eq!(resolved.source, VaultLocationSource::Default);
        assert_eq!(resolved.dir, home.join(VAULT_FOLDER));
        assert_eq!(
            std::fs::read_to_string(resolved.dir.join(PROFILE_FILE))?,
            "{\"name\":\"Uma Pessoa\"}"
        );
        assert!(!old.exists(), "the old folder was renamed, not copied");
        Ok(())
    }

    #[test]
    fn an_existing_new_vault_is_never_replaced_by_the_legacy_one() -> Result<(), Problem> {
        let temp = tempfile::tempdir()?;
        let home = temp.path();
        let old = home.join(LEGACY_VAULT_FOLDER);
        let new = home.join(VAULT_FOLDER);
        std::fs::create_dir_all(&old)?;
        std::fs::create_dir_all(&new)?;
        std::fs::write(old.join(PROFILE_FILE), "old")?;
        std::fs::write(new.join(PROFILE_FILE), "new")?;
        let env = Env::for_test(&[("USERPROFILE", &home.display().to_string())], true);

        let resolved = resolve_vault_location(None, &env);
        assert_eq!(resolved.dir, new);
        assert_eq!(std::fs::read_to_string(resolved.dir.join(PROFILE_FILE))?, "new");
        assert_eq!(std::fs::read_to_string(old.join(PROFILE_FILE))?, "old");
        Ok(())
    }

    #[test]
    fn a_pointer_remembered_under_the_old_name_is_still_read() -> Result<(), Problem> {
        let temp = tempfile::tempdir()?;
        let home = temp.path();
        let old = home.join(LEGACY_VAULT_FOLDER);
        let chosen = temp.path().join("chosen");
        std::fs::create_dir_all(&old)?;
        std::fs::write(
            old.join("vault-location.json"),
            serde_json::to_vec(&serde_json::json!({
                "path": chosen.display().to_string(),
                "chosenAt": "2026-01-01T00:00:00.000Z",
                "by": "teste"
            }))?,
        )?;
        let env = Env::for_test(&[("USERPROFILE", &home.display().to_string())], true);

        let resolved = resolve_vault_location(None, &env);
        assert_eq!(resolved.source, VaultLocationSource::Pointer);
        assert_eq!(resolved.dir, absolute(&chosen));
        Ok(())
    }

    #[test]
    fn allowing_the_repository_vault_is_an_explicit_opt_in() {
        for key in [ALLOW_IN_REPO_ENV, LEGACY_ALLOW_IN_REPO_ENV] {
            assert!(Env::for_test(&[(key, "1")], true).allow_in_repo());
            assert!(!Env::for_test(&[(key, "0")], true).allow_in_repo());
            assert!(!Env::for_test(&[(key, "")], true).allow_in_repo());
        }
        assert!(!Env::default().allow_in_repo());
    }
}
