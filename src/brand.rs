//! The app's name: what people see, and what its program, ids and folders are called.
//!
//! The app was called FontCraft before; folders it made under that name are kept where they
//! already exist (`folder_in`), so a person's settings, libraries and downloads stay where they
//! are, and new installs use the new name.

use std::path::{Path, PathBuf};

/// The name people see (windows, menus, notices, installers).
pub const NAME: &str = "YA! Font";
/// The name where only letters and digits fit (Linux package and program, file names).
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub const ID: &str = "yafont";
// The id systems know it by, `app.yafont`, is written where each system reads it: the Info.plist
// files (packaging/macos, packaging/ipados, and the one build.rs puts into the macOS program),
// android/Cargo.toml and the login item (background.rs).
/// Its folders' name (data, caches, libraries, fonts it turns on).
pub const FOLDER: &str = "YA! Font";
/// The folders' name before the app was renamed.
pub const OLD_FOLDER: &str = "FontCraft";

/// The app's folder inside `parent`: the one under the earlier name when only that one exists
/// (nothing is moved), else the one under the current name.
pub fn folder_in(parent: &Path) -> PathBuf {
    let new = parent.join(FOLDER);
    let old = parent.join(OLD_FOLDER);
    if !new.exists() && old.exists() {
        old
    } else {
        new
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_an_existing_folder_under_the_earlier_name() {
        let base = std::env::temp_dir().join(format!("yafont-brand-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&base);
        assert_eq!(super::folder_in(&base), base.join(super::FOLDER));
        let _ = std::fs::create_dir_all(base.join(super::OLD_FOLDER));
        assert_eq!(super::folder_in(&base), base.join(super::OLD_FOLDER));
        let _ = std::fs::create_dir_all(base.join(super::FOLDER));
        assert_eq!(super::folder_in(&base), base.join(super::FOLDER));
        let _ = std::fs::remove_dir_all(&base);
    }
}
