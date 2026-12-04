//! `stimulus:install`, which sets up Stimulus in an application's frontend.

use std::path::Path;

use laravel::console::{Console, clap};
use laravel::process::Process;

use crate::frontend::{self, Language};

const CONTROLLERS_IMPORT: &str = "import './controllers'";

/// Install Stimulus: the npm package, the application that starts it, the loader that registers
/// every controller, and the agent skills.
#[derive(clap::Parser)]
#[command(name = "stimulus:install")]
pub(crate) struct Install {
    /// Also install the Hotwire Native bridge, for bridge components.
    #[arg(long)]
    bridge: bool,
    /// Replace `stimulus.{js,ts}` and `controllers/index.{js,ts}` if they exist.
    #[arg(long)]
    force: bool,
    /// Don't install the npm packages.
    #[arg(long)]
    no_install: bool,
    /// Don't publish the agent skills.
    #[arg(long)]
    without_skills: bool,
}

#[laravel::console::command]
impl Install {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let config = laravel::config();
        let base = config.app.base_path.clone();
        let js = config.app.resource_path("js");
        let show = |path: &Path| path.strip_prefix(&base).unwrap_or(path).display().to_string();

        let Some(entry) = frontend::entry(&js) else {
            console.error(
                "Couldn't find resources/js/app.ts, app.tsx, app.js or app.jsx. Create one, then run \
                 `stimulus:install` again, or follow the manual steps in the stimulus-laravel README.",
            );
            return Ok(1);
        };
        let language = Language::of(Some(&entry));

        let files = [
            (js.join("stimulus"), stimulus(language)),
            (js.join("controllers/index"), controllers(language)),
        ];
        for (stem, contents) in files {
            let path = stem.with_extension(language.extension());
            match frontend::existing(&stem) {
                Some(existing) if !self.force => {
                    console.info(format!(
                        "Skipped {}: it exists. Pass --force to replace it.",
                        show(&existing)
                    ));
                }
                _ => {
                    frontend::write(&path, contents)?;
                    console.info(format!("Wrote {}", show(&path)));
                }
            }
        }

        if self.bridge
            && language == Language::TypeScript
            && let Some(types) = frontend::write_bridge_types(&js, self.force)?
        {
            console.info(format!("Wrote {}, since the bridge ships no types", show(&types)));
        }

        match with_import(&frontend::read(&entry)?, CONTROLLERS_IMPORT) {
            Some(updated) => {
                frontend::write(&entry, &updated)?;
                console.info(format!("Updated {}", show(&entry)));
            }
            None => console.info(format!("Skipped {}: it imports the controllers already.", show(&entry))),
        }

        if !self.without_skills {
            crate::skills::publish(&base, console)?;
        }

        if !self.no_install {
            let manager = PackageManager::detect(&base);
            let command = manager.add_command(&packages(self.bridge));
            console.step(format!("Running `{}`...", command.join(" ")));

            let quiet = console.is_quiet();
            let result = Process::new(command.clone())
                .path(&base)
                .forever()
                .on_output(move |output| {
                    if !quiet {
                        eprint!("{}", output.text());
                    }
                })
                .run()
                .await?;
            if result.failed() {
                console.error(format!(
                    "`{}` failed. Run it yourself to finish installing.",
                    command.join(" ")
                ));
                return Ok(1);
            }
        }

        console.success("Stimulus installed.");
        console.note(
            "Next steps",
            "Make a controller with `laravel stimulus:make hello`.\nRun `npm run dev`, or `laravel dev`.",
        );

        Ok(0)
    }
}

fn stimulus(language: Language) -> &'static str {
    match language {
        Language::JavaScript => include_str!("../resources/js/stimulus.js"),
        Language::TypeScript => include_str!("../resources/js/stimulus.ts"),
    }
}

fn controllers(language: Language) -> &'static str {
    match language {
        Language::JavaScript => include_str!("../resources/js/controllers.js"),
        Language::TypeScript => include_str!("../resources/js/controllers.ts"),
    }
}

/// The npm packages to install.
fn packages(bridge: bool) -> Vec<&'static str> {
    if bridge {
        vec!["@hotwired/stimulus", "@hotwired/hotwire-native-bridge"]
    } else {
        vec!["@hotwired/stimulus"]
    }
}

/// The package manager an application uses, from its lockfile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PackageManager {
    Npm,
    Pnpm,
    Yarn,
    Bun,
}

impl PackageManager {
    fn detect(base: &Path) -> Self {
        let has = |file: &str| base.join(file).is_file();
        if has("pnpm-lock.yaml") {
            Self::Pnpm
        } else if has("yarn.lock") {
            Self::Yarn
        } else if has("bun.lock") || has("bun.lockb") {
            Self::Bun
        } else {
            Self::Npm
        }
    }

    fn add_command(self, packages: &[&str]) -> Vec<String> {
        let (program, verb) = match self {
            Self::Npm => ("npm", "install"),
            Self::Pnpm => ("pnpm", "add"),
            Self::Yarn => ("yarn", "add"),
            Self::Bun => ("bun", "add"),
        };
        [program, verb]
            .into_iter()
            .chain(packages.iter().copied())
            .map(str::to_owned)
            .collect()
    }
}

/// Whether `source` imports `module`, in either kind of quotes.
fn imports_module(source: &str, module: &str) -> bool {
    source.contains(&format!("'{module}'")) || source.contains(&format!("\"{module}\""))
}

/// `source` with `import` added after its last import statement, or `None` when it has it. It
/// ends with a semicolon when the last import does.
fn with_import(source: &str, import: &str) -> Option<String> {
    let module = import.trim_start_matches("import ").trim_matches('\'');
    if imports_module(source, module) {
        return None;
    }

    let lines: Vec<&str> = source.lines().collect();
    let mut after = 0;
    let mut in_import = false;
    for (index, line) in lines.iter().enumerate() {
        let line = line.trim_start();
        if line.starts_with("import ") || line.starts_with("import{") {
            in_import = true;
        }
        // An import ends at its module name, which may come lines after `import {`.
        if in_import && (line.contains(" from ") || line.starts_with("} from") || is_side_effect_import(line)) {
            in_import = false;
            after = index + 1;
        }
    }

    // Follow the file's style: with semicolons when its last import has one.
    let import = if after > 0 && lines[after - 1].trim_end().ends_with(';') {
        format!("{import};")
    } else {
        import.to_owned()
    };

    let mut updated: Vec<&str> = lines[..after].to_vec();
    updated.push(&import);
    // Without other imports, a blank line separates the new one from the code.
    if after == 0 && !lines.is_empty() {
        updated.push("");
    }
    updated.extend(&lines[after..]);

    let mut updated = updated.join("\n");
    updated.push('\n');
    Some(updated)
}

fn is_side_effect_import(line: &str) -> bool {
    line.starts_with("import '") || line.starts_with("import \"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_managers_come_from_the_lockfile() {
        let dir = std::env::temp_dir().join(format!("stimulus-install-pm-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(PackageManager::detect(&dir), PackageManager::Npm);

        for (lockfile, manager) in [
            ("bun.lockb", PackageManager::Bun),
            ("yarn.lock", PackageManager::Yarn),
            ("pnpm-lock.yaml", PackageManager::Pnpm),
        ] {
            std::fs::write(dir.join(lockfile), "").unwrap();
            assert_eq!(PackageManager::detect(&dir), manager);
        }
        std::fs::remove_dir_all(&dir).unwrap();

        assert_eq!(
            PackageManager::Npm.add_command(&["@hotwired/stimulus"]),
            ["npm", "install", "@hotwired/stimulus"]
        );
        assert_eq!(PackageManager::Pnpm.add_command(&["a", "b"]), ["pnpm", "add", "a", "b"]);
    }

    #[test]
    fn the_import_goes_after_the_last_import() {
        let source = "import '../css/app.css';\nimport {\n    createInertiaApp,\n} from '@inertiajs/react';\n\ncreateInertiaApp();\n";
        let updated = with_import(source, CONTROLLERS_IMPORT).unwrap();

        assert_eq!(
            updated,
            "import '../css/app.css';\nimport {\n    createInertiaApp,\n} from '@inertiajs/react';\nimport './controllers';\n\ncreateInertiaApp();\n"
        );
        assert_eq!(with_import(&updated, CONTROLLERS_IMPORT), None);
    }

    #[test]
    fn the_import_goes_first_without_other_imports() {
        assert_eq!(with_import("", CONTROLLERS_IMPORT).unwrap(), "import './controllers'\n");
        assert_eq!(
            with_import("console.log(1)\n", CONTROLLERS_IMPORT).unwrap(),
            "import './controllers'\n\nconsole.log(1)\n"
        );
        assert_eq!(with_import("import \"./controllers\";\n", CONTROLLERS_IMPORT), None);
    }

    #[test]
    fn the_import_follows_the_files_semicolons() {
        assert_eq!(
            with_import("import './bootstrap'\n", CONTROLLERS_IMPORT).unwrap(),
            "import './bootstrap'\nimport './controllers'\n"
        );
        assert_eq!(
            with_import("import './bootstrap';\n", CONTROLLERS_IMPORT).unwrap(),
            "import './bootstrap';\nimport './controllers';\n"
        );
    }

    #[test]
    fn the_bridge_adds_its_package() {
        assert_eq!(packages(false), ["@hotwired/stimulus"]);
        assert_eq!(
            packages(true),
            ["@hotwired/stimulus", "@hotwired/hotwire-native-bridge"]
        );
    }
}
