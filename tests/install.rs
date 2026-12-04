mod common;

use std::path::Path;

use common::project::Project;

fn shipped(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[tokio::test]
async fn it_installs_stimulus_in_a_typescript_app() {
    let project = Project::skeleton();

    project
        .run("stimulus:install", |processes, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Wrote resources/js/stimulus.ts")
                .assert_error_output_contains("Wrote resources/js/controllers/index.ts")
                .assert_error_output_contains("Stimulus installed.");
            processes.assert_ran("npm install @hotwired/stimulus");
        })
        .await;

    assert_eq!(
        project.read("resources/js/stimulus.ts"),
        shipped("resources/js/stimulus.ts")
    );
    assert_eq!(
        project.read("resources/js/controllers/index.ts"),
        shipped("resources/js/controllers.ts")
    );
    assert_eq!(
        project.read("resources/js/app.tsx"),
        "import '../css/app.css';\nimport { createApp } from './setup';\nimport './controllers';\n\ncreateApp();\n"
    );
}

#[tokio::test]
async fn it_installs_stimulus_in_a_javascript_app() {
    let project = Project::new();
    project.write("resources/js/app.js", "import './bootstrap';\n");
    project.write("pnpm-lock.yaml", "");

    project
        .run("stimulus:install --bridge", |processes, result| {
            result.assert_successful();
            processes.assert_ran("pnpm add @hotwired/stimulus @hotwired/hotwire-native-bridge");
        })
        .await;

    assert_eq!(
        project.read("resources/js/stimulus.js"),
        shipped("resources/js/stimulus.js")
    );
    assert_eq!(
        project.read("resources/js/controllers/index.js"),
        shipped("resources/js/controllers.js")
    );
    assert!(!project.has("resources/js/stimulus.ts"));
    assert!(!project.has("resources/js/types"));
    assert_eq!(
        project.read("resources/js/app.js"),
        "import './bootstrap';\nimport './controllers';\n"
    );
}

#[tokio::test]
async fn running_it_again_changes_nothing() {
    let project = Project::skeleton();
    project
        .run("stimulus:install --no-install", |processes, result| {
            result.assert_successful();
            processes.assert_nothing_ran();
        })
        .await;
    let entry = project.read("resources/js/app.tsx");

    project
        .run("stimulus:install --no-install", |_, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Skipped resources/js/stimulus.ts: it exists.")
                .assert_error_output_contains("Skipped resources/js/controllers/index.ts: it exists.")
                .assert_error_output_contains("Skipped resources/js/app.tsx: it imports the controllers already.");
        })
        .await;

    assert_eq!(project.read("resources/js/app.tsx"), entry);
}

#[tokio::test]
async fn it_keeps_existing_files_unless_forced() {
    let project = Project::skeleton();
    project.write("resources/js/stimulus.js", "// mine\n");
    project.write("resources/js/controllers/index.ts", "// mine\n");

    project
        .run("stimulus:install --no-install", |_, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Skipped resources/js/stimulus.js: it exists.");
        })
        .await;
    assert!(!project.has("resources/js/stimulus.ts"));
    assert_eq!(project.read("resources/js/controllers/index.ts"), "// mine\n");

    project
        .run("stimulus:install --no-install --force", |_, result| {
            result.assert_successful();
        })
        .await;
    assert_eq!(
        project.read("resources/js/stimulus.ts"),
        shipped("resources/js/stimulus.ts")
    );
    assert_eq!(
        project.read("resources/js/controllers/index.ts"),
        shipped("resources/js/controllers.ts")
    );
}

#[tokio::test]
async fn it_needs_an_entry_file() {
    let project = Project::new();

    project
        .run("stimulus:install", |processes, result| {
            result
                .assert_failed()
                .assert_error_output_contains("Couldn't find resources/js/app.ts");
            processes.assert_nothing_ran();
        })
        .await;

    assert!(!project.has("resources/js"));
}

#[tokio::test]
async fn made_controllers_are_registered_after_installing() {
    let project = Project::skeleton();
    project
        .run("stimulus:install --no-install", |_, result| {
            result.assert_successful();
        })
        .await;

    project
        .run("stimulus:make hello", |_, result| {
            result
                .assert_successful()
                .assert_error_output_missing("Nothing registers");
        })
        .await;
}

#[tokio::test]
async fn the_bridge_brings_its_types_to_typescript_apps() {
    let project = Project::skeleton();

    project
        .run("stimulus:install --no-install --bridge", |_, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Wrote resources/js/types/hotwire-native-bridge.d.ts");
        })
        .await;

    assert_eq!(
        project.read("resources/js/types/hotwire-native-bridge.d.ts"),
        shipped("resources/js/hotwire-native-bridge.d.ts")
    );
}

#[tokio::test]
async fn it_publishes_the_agent_skills() {
    let project = Project::skeleton();

    project
        .run("stimulus:install --no-install", |_, result| {
            result.assert_successful();
        })
        .await;

    assert!(project.has(".agents/skills/stimulus-basics/SKILL.md"));
    assert!(project.has(".agents/skills/stimulus-bridge/SKILL.md"));
}

#[tokio::test]
async fn it_can_leave_out_the_agent_skills() {
    let project = Project::skeleton();

    project
        .run("stimulus:install --no-install --without-skills", |_, result| {
            result.assert_successful();
        })
        .await;

    assert!(!project.has(".agents"));
}
