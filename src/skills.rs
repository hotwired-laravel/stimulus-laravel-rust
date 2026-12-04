//! `stimulus:skills`, which publishes the agent skills in `app-skills/` to an application's
//! `.agents/skills/`, and the Stimulus Laravel section of its `AGENTS.md`.

use std::path::Path;

use laravel::ErrorContext as _;
use laravel::console::{Console, clap};

/// The skills, by name, each with its `SKILL.md`. Their references stay in the installed crate,
/// where `app-skills-path.sh` finds them.
const SKILLS: [(&str, &str); 2] = [
    (
        "stimulus-basics",
        include_str!("../app-skills/stimulus-basics/SKILL.md"),
    ),
    (
        "stimulus-bridge",
        include_str!("../app-skills/stimulus-bridge/SKILL.md"),
    ),
];

/// The script that prints the installed crate's `app-skills` directory.
const SCRIPT: (&str, &str) = (
    "stimulus-basics/scripts/app-skills-path.sh",
    include_str!("../app-skills/stimulus-basics/scripts/app-skills-path.sh"),
);

/// The section of `AGENTS.md` that points agents to the skills.
const GUIDELINE: &str = include_str!("../app-skills/guideline.md");

/// What every managed `SKILL.md` contains, so stale ones can be told from the application's own.
const MANAGED: &str = "<!-- Managed by stimulus-laravel.";

const BLOCK_START: &str = "<!-- stimulus-laravel -->";
const BLOCK_END: &str = "<!-- /stimulus-laravel -->";

/// Publish the Stimulus agent skills to `.agents/skills/`, replacing older versions.
#[derive(clap::Parser)]
#[command(name = "stimulus:skills")]
pub(crate) struct Skills;

#[laravel::console::command]
impl Skills {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        publish(&laravel::config().app.base_path, console)
    }
}

/// Writes the skills and the `AGENTS.md` section to the application at `base`, and removes the
/// managed skills this version no longer ships.
pub(crate) fn publish(base: &Path, console: &mut Console) -> laravel::Result<()> {
    let show = |path: &Path| path.strip_prefix(base).unwrap_or(path).display().to_string();
    let skills = base.join(".agents/skills");

    for (name, contents) in SKILLS {
        let path = skills.join(name).join("SKILL.md");
        report(console, &show(&path), sync(&path, contents)?);
    }

    let script = skills.join(SCRIPT.0);
    let outcome = sync(&script, SCRIPT.1)?;
    make_executable(&script)?;
    report(console, &show(&script), outcome);

    for stale in stale_skills(&skills)? {
        std::fs::remove_dir_all(&stale).with_context(|| format!("failed to remove `{}`", stale.display()))?;
        console.info(format!(
            "Removed {}: stimulus-laravel no longer ships it.",
            show(&stale)
        ));
    }

    let agents = base.join("AGENTS.md");
    if agents.is_file() {
        let contents = read(&agents)?;
        match with_block(&contents) {
            Some(updated) => {
                write(&agents, &updated)?;
                console.info("Updated the Stimulus Laravel section of AGENTS.md");
            }
            None => console.info("Skipped AGENTS.md: its Stimulus Laravel section is up to date."),
        }
    } else {
        console.warn("Couldn't find AGENTS.md, so agents won't hear about the Stimulus skills unless your instructions mention them.");
    }

    Ok(())
}

/// What writing a file did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Written,
    Updated,
    Unchanged,
}

/// Writes `contents` to `path` unless it holds them already.
fn sync(path: &Path, contents: &str) -> laravel::Result<Outcome> {
    let outcome = match std::fs::read_to_string(path) {
        Ok(existing) if existing == contents => return Ok(Outcome::Unchanged),
        Ok(_) => Outcome::Updated,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Outcome::Written,
        Err(error) => return Err(error).with_context(|| format!("failed to read `{}`", path.display())),
    };
    write(path, contents)?;
    Ok(outcome)
}

fn report(console: &mut Console, path: &str, outcome: Outcome) {
    match outcome {
        Outcome::Written => console.info(format!("Wrote {path}")),
        Outcome::Updated => console.info(format!("Updated {path}")),
        Outcome::Unchanged => console.info(format!("Skipped {path}: it's up to date.")),
    }
}

/// The `stimulus-*` skill folders that stimulus-laravel wrote but no longer ships. Folders without the
/// managed marker are the application's own, and stay.
fn stale_skills(skills: &Path) -> laravel::Result<Vec<std::path::PathBuf>> {
    let Ok(entries) = std::fs::read_dir(skills) else {
        return Ok(Vec::new());
    };

    let mut stale = Vec::new();
    for entry in entries {
        let entry = entry.with_context(|| format!("failed to read `{}`", skills.display()))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if !name.starts_with("stimulus-") || SKILLS.iter().any(|(skill, _)| *skill == name) {
            continue;
        }
        let managed = std::fs::read_to_string(entry.path().join("SKILL.md")).is_ok_and(|skill| skill.contains(MANAGED));
        if managed {
            stale.push(entry.path());
        }
    }
    stale.sort();
    Ok(stale)
}

/// `contents` with the Stimulus Laravel section replaced, or added at the end, or `None` when it's
/// up to date.
fn with_block(contents: &str) -> Option<String> {
    let block = format!("{BLOCK_START}\n{}\n{BLOCK_END}", GUIDELINE.trim_end());

    let updated = match (contents.find(BLOCK_START), contents.find(BLOCK_END)) {
        (Some(start), Some(end)) if start < end => {
            format!("{}{block}{}", &contents[..start], &contents[end + BLOCK_END.len()..])
        }
        _ if contents.trim().is_empty() => format!("{block}\n"),
        _ => format!("{}\n\n{block}\n", contents.trim_end()),
    };

    (updated != contents).then_some(updated)
}

fn read(path: &Path) -> laravel::Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("failed to read `{}`", path.display()))
}

fn write(path: &Path, contents: &str) -> laravel::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("failed to create `{}`", parent.display()))?;
    }
    std::fs::write(path, contents).with_context(|| format!("failed to write `{}`", path.display()))
}

#[cfg(unix)]
fn make_executable(path: &Path) -> laravel::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;

    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
        .with_context(|| format!("failed to make `{}` executable", path.display()))
}

#[cfg(not(unix))]
fn make_executable(_: &Path) -> laravel::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_skill_is_managed_and_named_after_its_folder() {
        for (name, contents) in SKILLS {
            assert!(contents.contains(MANAGED), "{name} lacks the managed marker");
            assert!(
                contents.contains(&format!("\nname: {name}\n")),
                "{name}'s front matter names another skill"
            );
        }
    }

    #[test]
    fn every_reference_exists_and_is_listed() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("app-skills");
        for (name, contents) in SKILLS {
            let references = root.join(name).join("references");
            let mut files: Vec<String> = std::fs::read_dir(&references)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            files.sort();
            assert!(!files.is_empty(), "{name} has no references");

            for file in &files {
                assert!(
                    contents.contains(&format!("`{name}/references/{file}`")),
                    "{name}'s SKILL.md doesn't list {file}"
                );
            }
            for listed in contents.split('`').filter(|part| part.contains("/references/")) {
                assert!(
                    root.join(listed).is_file(),
                    "{name}'s SKILL.md lists {listed}, which doesn't exist"
                );
            }
        }
    }

    #[test]
    fn the_section_is_added_once_and_replaced_in_place() {
        let added = with_block("# App\n\nNotes.\n").unwrap();
        assert!(added.starts_with("# App\n\nNotes.\n\n<!-- stimulus-laravel -->\n## Stimulus Laravel\n"));
        assert!(added.ends_with("<!-- /stimulus-laravel -->\n"));
        assert_eq!(with_block(&added), None);

        let old = "# App\n\n<!-- stimulus-laravel -->\nOld.\n<!-- /stimulus-laravel -->\n\n## More\n";
        let replaced = with_block(old).unwrap();
        assert!(replaced.starts_with("# App\n\n<!-- stimulus-laravel -->\n## Stimulus Laravel\n"));
        assert!(replaced.ends_with("<!-- /stimulus-laravel -->\n\n## More\n"));
        assert!(!replaced.contains("Old."));
    }
}
