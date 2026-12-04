mod common;

use common::project::Project;

#[tokio::test]
async fn it_makes_a_typescript_controller_in_a_typescript_app() {
    let project = Project::skeleton();
    project.write("resources/js/controllers/index.ts", "");

    project
        .run("stimulus:make hello", |_, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Made the controller resources/js/controllers/hello_controller.ts")
                .assert_error_output_contains("Connect it with data-controller=\"hello\"")
                .assert_error_output_missing("Nothing registers");
        })
        .await;

    assert_eq!(
        project.read("resources/js/controllers/hello_controller.ts"),
        "import { Controller } from '@hotwired/stimulus';\n\n// Connects to data-controller=\"hello\"\nexport default class extends Controller {\n    connect() {}\n}\n"
    );
}

#[tokio::test]
async fn it_makes_a_javascript_controller_in_a_javascript_app() {
    let project = Project::new();
    project.write("resources/js/app.js", "");

    project
        .run("stimulus:make HelloWorldController", |_, result| {
            result.assert_successful();
        })
        .await;

    assert!(project.has("resources/js/controllers/hello_world_controller.js"));
    assert!(
        project
            .read("resources/js/controllers/hello_world_controller.js")
            .contains("data-controller=\"hello-world\"")
    );
}

#[tokio::test]
async fn it_makes_nested_controllers() {
    let project = Project::skeleton();

    project
        .run("make:stimulus Admin/UserProfile", |_, result| {
            result
                .assert_successful()
                .assert_error_output_contains("Connect it with data-controller=\"admin--user-profile\"");
        })
        .await;

    assert!(project.has("resources/js/controllers/admin/user_profile_controller.ts"));
}

#[tokio::test]
async fn it_makes_bridge_components() {
    let project = Project::skeleton();

    project
        .run("stimulus:make bridge/toast_controller --bridge=toast", |_, result| {
            result.assert_successful().assert_error_output_contains(
                "Made the bridge component resources/js/controllers/bridge/toast_controller.ts",
            );
        })
        .await;

    let contents = project.read("resources/js/controllers/bridge/toast_controller.ts");
    assert!(contents.contains("from '@hotwired/hotwire-native-bridge'"));
    assert!(contents.contains("data-controller=\"bridge--toast\""));
    assert!(contents.contains("static component = 'toast';"));
    assert!(project.has("resources/js/types/hotwire-native-bridge.d.ts"));
}

#[tokio::test]
async fn bridge_types_are_only_for_typescript_and_kept_once_written() {
    let project = Project::new();
    project.write("resources/js/app.js", "");
    project
        .run("stimulus:make bridge/toast --bridge=toast", |_, result| {
            result.assert_successful();
        })
        .await;
    assert!(!project.has("resources/js/types"));

    let project = Project::skeleton();
    project.write("resources/js/types/hotwire-native-bridge.d.ts", "// mine\n");
    project
        .run("stimulus:make bridge/toast --bridge=toast", |_, result| {
            result
                .assert_successful()
                .assert_error_output_missing("since the bridge ships no types");
        })
        .await;
    assert_eq!(
        project.read("resources/js/types/hotwire-native-bridge.d.ts"),
        "// mine\n"
    );
}

#[tokio::test]
async fn it_keeps_an_existing_controller_unless_forced() {
    let project = Project::skeleton();
    project.write("resources/js/controllers/hello_controller.js", "// mine\n");

    project
        .run("stimulus:make hello", |_, result| {
            result
                .assert_failed()
                .assert_error_output_contains("resources/js/controllers/hello_controller.js exists. Pass --force");
        })
        .await;
    assert!(!project.has("resources/js/controllers/hello_controller.ts"));
    assert_eq!(
        project.read("resources/js/controllers/hello_controller.js"),
        "// mine\n"
    );

    project.write("resources/js/controllers/hello_controller.ts", "// mine\n");
    project
        .run("stimulus:make hello --force", |_, result| {
            result.assert_successful();
        })
        .await;
    assert!(
        project
            .read("resources/js/controllers/hello_controller.ts")
            .contains("extends Controller")
    );
}

#[tokio::test]
async fn it_warns_when_nothing_registers_controllers() {
    let project = Project::skeleton();

    project
        .run("stimulus:make hello", |_, result| {
            result.assert_successful().assert_error_output_contains(
                "resources/js/controllers/index.ts doesn't exist. Run `stimulus:install`",
            );
        })
        .await;
}

#[tokio::test]
async fn it_refuses_names_without_a_controller() {
    let project = Project::skeleton();

    project
        .run("stimulus:make _controller", |_, result| {
            result
                .assert_failed()
                .assert_error_output_contains("`_controller` isn't a controller name.");
        })
        .await;
}
