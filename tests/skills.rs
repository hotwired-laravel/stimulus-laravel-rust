mod common;

use std::path::Path;

use common::project::Project;

const SKILLS: [&str; 2] = ["stimulus-basics", "stimulus-bridge"];

fn shipped(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("app-skills").join(path)).unwrap()
}

#[tokio::test]
async fn it_publishes_every_skill_and_the_agents_section() {
    let project = Project::new();
    project.write("AGENTS.md", "# App\n\nUse resource handlers.\n");

    project
        .run("stimulus:skills", |_, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Wrote .agents/skills/stimulus-basics/SKILL.md")
                .assert_error_output_contains("Updated the Stimulus Laravel section of AGENTS.md");
        })
        .await;

    for skill in SKILLS {
        assert_eq!(
            project.read(&format!(".agents/skills/{skill}/SKILL.md")),
            shipped(&format!("{skill}/SKILL.md")),
        );
    }
    assert_eq!(
        project.read(".agents/skills/stimulus-basics/scripts/app-skills-path.sh"),
        shipped("stimulus-basics/scripts/app-skills-path.sh"),
    );
    assert!(!project.has(".agents/skills/stimulus-basics/references"));

    let agents = project.read("AGENTS.md");
    assert!(agents.starts_with("# App\n\nUse resource handlers.\n\n<!-- stimulus-laravel -->\n"));
    assert!(agents.contains("Activate the `stimulus-bridge` skill"));
    assert!(agents.ends_with("<!-- /stimulus-laravel -->\n"));
}

#[cfg(unix)]
#[tokio::test]
async fn the_script_is_executable() {
    use std::os::unix::fs::PermissionsExt as _;

    let project = Project::new();
    project
        .run("stimulus:skills", |_, result| {
            result.assert_successful();
        })
        .await;

    let mode = std::fs::metadata(
        project
            .0
            .join(".agents/skills/stimulus-basics/scripts/app-skills-path.sh"),
    )
    .unwrap()
    .permissions()
    .mode();
    assert_eq!(mode & 0o111, 0o111);
}

#[tokio::test]
async fn running_it_again_changes_nothing() {
    let project = Project::new();
    project.write("AGENTS.md", "# App\n");
    project
        .run("stimulus:skills", |_, result| {
            result.assert_successful();
        })
        .await;
    let agents = project.read("AGENTS.md");

    project
        .run("stimulus:skills", |_, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Skipped .agents/skills/stimulus-bridge/SKILL.md: it's up to date.")
                .assert_error_output_contains("Skipped AGENTS.md")
                .assert_error_output_missing("Wrote")
                .assert_error_output_missing("Updated");
        })
        .await;

    assert_eq!(project.read("AGENTS.md"), agents);
}

#[tokio::test]
async fn it_updates_changed_skills_and_the_agents_section() {
    let project = Project::new();
    project.write(".agents/skills/stimulus-bridge/SKILL.md", "an older version\n");
    project.write(
        "AGENTS.md",
        "# App\n\n<!-- stimulus-laravel -->\nAn older section.\n<!-- /stimulus-laravel -->\n\n## Deploying\n",
    );

    project
        .run("stimulus:skills", |_, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Updated .agents/skills/stimulus-bridge/SKILL.md");
        })
        .await;

    assert_eq!(
        project.read(".agents/skills/stimulus-bridge/SKILL.md"),
        shipped("stimulus-bridge/SKILL.md")
    );
    let agents = project.read("AGENTS.md");
    assert!(!agents.contains("An older section."));
    assert!(agents.starts_with("# App\n\n<!-- stimulus-laravel -->\n## Stimulus Laravel\n"));
    assert!(agents.ends_with("<!-- /stimulus-laravel -->\n\n## Deploying\n"));
    assert_eq!(agents.matches("<!-- stimulus-laravel -->").count(), 1);
}

#[tokio::test]
async fn it_removes_stale_managed_skills_but_keeps_the_apps_own() {
    let project = Project::new();
    project.write(
        ".agents/skills/stimulus-old/SKILL.md",
        "---\nname: stimulus-old\n---\n\n<!-- Managed by stimulus-laravel. Run `laravel stimulus:skills` to update it. -->\n",
    );
    project.write(
        ".agents/skills/stimulus-our-conventions/SKILL.md",
        "---\nname: stimulus-our-conventions\n---\n",
    );
    project.write(
        ".agents/skills/database-and-models/SKILL.md",
        "---\nname: database-and-models\n---\n",
    );

    project
        .run("stimulus:skills", |_, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Removed .agents/skills/stimulus-old");
        })
        .await;

    assert!(!project.has(".agents/skills/stimulus-old"));
    assert!(project.has(".agents/skills/stimulus-our-conventions/SKILL.md"));
    assert!(project.has(".agents/skills/database-and-models/SKILL.md"));
}

#[tokio::test]
async fn it_warns_without_agents_md() {
    let project = Project::new();

    project
        .run("stimulus:skills", |_, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Couldn't find AGENTS.md");
        })
        .await;

    assert!(!project.has("AGENTS.md"));
    assert!(project.has(".agents/skills/stimulus-basics/SKILL.md"));
}
