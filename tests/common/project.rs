//! A temporary application folder to run the commands in.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::process;
use laravel::testing::prelude::*;

pub const ENTRY: &str = "import '../css/app.css';\nimport { createApp } from './setup';\n\ncreateApp();\n";

/// A temporary application folder, removed when dropped.
pub struct Project(pub PathBuf);

impl Project {
    pub fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "stimulus-project-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// A project like the laravel-rust skeleton's: a TypeScript entry file and an npm lockfile.
    pub fn skeleton() -> Self {
        let project = Self::new();
        project.write("resources/js/app.tsx", ENTRY);
        project.write("package-lock.json", "{}");
        project
    }

    pub fn write(&self, path: &str, contents: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }

    pub fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.0.join(path)).unwrap()
    }

    pub fn has(&self, path: &str) -> bool {
        self.0.join(path).exists()
    }

    pub fn app(&self) -> Application {
        Application::configure()
            .for_testing(&self.0)
            .with_providers(|providers| {
                providers.add(stimulus::StimulusServiceProvider);
            })
            .create()
    }

    /// Runs `command` in the project's application, with processes faked.
    pub async fn run(
        &self,
        command: &str,
        check: impl FnOnce(&process::ProcessFake, &laravel::testing::TestCommandResult),
    ) {
        let app = self.app();
        app.scope(async || {
            let processes = process::fake();
            let result = app.command(command).await;
            check(&processes, &result);
        })
        .await;
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
