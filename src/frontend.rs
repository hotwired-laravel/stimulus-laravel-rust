//! What the commands share: the application's entry file, and whether it's written in
//! JavaScript or TypeScript.

use std::path::{Path, PathBuf};

use laravel::ErrorContext as _;

/// The entry files the commands look for in `resources/js`, in order.
pub(crate) const ENTRY_FILES: [&str; 4] = ["app.ts", "app.tsx", "app.js", "app.jsx"];

/// The language the commands write files in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Language {
    JavaScript,
    TypeScript,
}

impl Language {
    /// TypeScript when the entry file is `app.ts` or `app.tsx`, and JavaScript otherwise.
    pub(crate) fn of(entry: Option<&Path>) -> Self {
        match entry.and_then(Path::extension).and_then(|extension| extension.to_str()) {
            Some("ts" | "tsx") => Self::TypeScript,
            _ => Self::JavaScript,
        }
    }

    pub(crate) fn extension(self) -> &'static str {
        match self {
            Self::JavaScript => "js",
            Self::TypeScript => "ts",
        }
    }
}

/// Types for `@hotwired/hotwire-native-bridge`, which ships none, for TypeScript applications.
const BRIDGE_TYPES: &str = include_str!("../resources/js/hotwire-native-bridge.d.ts");

/// Writes the bridge's types to `resources/js/types/hotwire-native-bridge.d.ts` unless the file
/// exists and `force` is false. Returns the path when it wrote it.
pub(crate) fn write_bridge_types(js: &Path, force: bool) -> laravel::Result<Option<PathBuf>> {
    let path = js.join("types/hotwire-native-bridge.d.ts");
    if path.exists() && !force {
        return Ok(None);
    }
    write(&path, BRIDGE_TYPES)?;
    Ok(Some(path))
}

/// The application's entry file in `js`, the `resources/js` folder, if it has one.
pub(crate) fn entry(js: &Path) -> Option<PathBuf> {
    ENTRY_FILES.iter().map(|file| js.join(file)).find(|path| path.is_file())
}

/// The file at `path` without its extension, in either language, if one exists.
pub(crate) fn existing(path: &Path) -> Option<PathBuf> {
    ["js", "ts"]
        .iter()
        .map(|extension| path.with_extension(extension))
        .find(|path| path.exists())
}

pub(crate) fn read(path: &Path) -> laravel::Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("failed to read `{}`", path.display()))
}

pub(crate) fn write(path: &Path, contents: &str) -> laravel::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("failed to create `{}`", parent.display()))?;
    }
    std::fs::write(path, contents).with_context(|| format!("failed to write `{}`", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typescript_entry_files_mean_typescript() {
        assert_eq!(Language::of(Some(Path::new("app.tsx"))), Language::TypeScript);
        assert_eq!(Language::of(Some(Path::new("app.ts"))), Language::TypeScript);
        assert_eq!(Language::of(Some(Path::new("app.jsx"))), Language::JavaScript);
        assert_eq!(Language::of(None), Language::JavaScript);
    }
}
