//! `stimulus:make`, which makes a Stimulus controller or a Hotwire Native bridge component.

use std::path::Path;

use laravel::console::{Console, clap};
use laravel::str::Str as _;

use crate::frontend::{self, Language};

const CONTROLLER: &str = include_str!("../resources/js/controller.js");
const BRIDGE: &str = include_str!("../resources/js/bridge.js");

/// Make a Stimulus controller, or a Hotwire Native bridge component with `--bridge`.
#[derive(clap::Parser)]
#[command(name = "stimulus:make", visible_alias = "make:stimulus")]
pub(crate) struct Make {
    /// The controller's name, such as `hello` or `admin/user_profile`.
    name: String,
    /// Make a bridge component for this native component, such as `toast`.
    #[arg(long, value_name = "COMPONENT")]
    bridge: Option<String>,
    /// Replace the controller if it exists.
    #[arg(long)]
    force: bool,
}

#[laravel::console::command]
impl Make {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let config = laravel::config();
        let base = config.app.base_path.clone();
        let js = config.app.resource_path("js");
        let show = |path: &Path| path.strip_prefix(&base).unwrap_or(path).display().to_string();

        let Some(name) = controller_name(&self.name) else {
            console.error(format!("`{}` isn't a controller name.", self.name));
            return Ok(1);
        };
        let identifier = identifier(&name);
        let language = Language::of(frontend::entry(&js).as_deref());

        let controllers = js.join("controllers");
        let stem = controllers.join(format!("{name}_controller"));
        let path = stem.with_extension(language.extension());

        if let Some(existing) = frontend::existing(&stem)
            && !self.force
        {
            console.error(format!("{} exists. Pass --force to replace it.", show(&existing)));
            return Ok(1);
        }

        let contents = match &self.bridge {
            Some(component) => BRIDGE.replace("[component]", component),
            None => CONTROLLER.to_owned(),
        }
        .replace("[identifier]", &identifier);
        frontend::write(&path, &contents)?;

        if self.bridge.is_some()
            && language == Language::TypeScript
            && let Some(types) = frontend::write_bridge_types(&js, false)?
        {
            console.info(format!("Wrote {}, since the bridge ships no types", show(&types)));
        }

        let kind = if self.bridge.is_some() {
            "bridge component"
        } else {
            "controller"
        };
        console.success(format!("Made the {kind} {}", show(&path)));
        console.info(format!("Connect it with data-controller=\"{identifier}\""));

        if frontend::existing(&controllers.join("index")).is_none() {
            console.warn(format!(
                "Nothing registers the {kind}: {} doesn't exist. Run `stimulus:install` to set it up.",
                show(&controllers.join(format!("index.{}", language.extension())))
            ));
        }

        Ok(0)
    }
}

/// The controller's path under `resources/js/controllers`, without the `_controller` suffix, as
/// in `admin/user_profile` for `Admin/UserProfileController`. `None` when nothing's left.
fn controller_name(input: &str) -> Option<String> {
    let input = input.trim().trim_end_matches(".js").trim_end_matches(".ts");

    let segments: Vec<String> = input
        .split('/')
        .filter(|segment| !segment.is_empty())
        .map(|segment| {
            let snake = segment.replace('-', "_").snake();
            snake
                .split('_')
                .filter(|word| !word.is_empty())
                .collect::<Vec<_>>()
                .join("_")
        })
        .collect();

    let (last, folders) = segments.split_last()?;
    let last = last.strip_suffix("_controller").unwrap_or(last);
    if last.is_empty() || last == "controller" || folders.iter().any(String::is_empty) {
        return None;
    }

    Some(
        folders
            .iter()
            .map(String::as_str)
            .chain([last])
            .collect::<Vec<_>>()
            .join("/"),
    )
}

/// The identifier Stimulus registers a controller under: `admin--user-profile` for
/// `admin/user_profile`. `controllers/index` derives the same one from the file's path.
fn identifier(name: &str) -> String {
    name.replace('/', "--").replace('_', "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_follow_the_php_package() {
        for (input, expected) in [
            ("hello", "hello"),
            ("hello_controller", "hello"),
            ("HelloController", "hello"),
            ("hello.ts", "hello"),
            ("hello_controller.js", "hello"),
            ("HelloWorld", "hello_world"),
            ("hello-world", "hello_world"),
            ("nested/hello_controller", "nested/hello"),
            ("Admin/UserProfile", "admin/user_profile"),
            ("admin/user-profile", "admin/user_profile"),
            ("bridge/toast_controller", "bridge/toast"),
            ("/hello/", "hello"),
        ] {
            assert_eq!(controller_name(input).as_deref(), Some(expected), "{input}");
        }
    }

    #[test]
    fn empty_names_are_refused() {
        for input in ["", "/", "_controller", "controller", "Controller.js"] {
            assert_eq!(controller_name(input), None, "{input}");
        }
    }

    #[test]
    fn identifiers_use_dashes() {
        assert_eq!(identifier("hello"), "hello");
        assert_eq!(identifier("type_script"), "type-script");
        assert_eq!(identifier("admin/user_profile"), "admin--user-profile");
        assert_eq!(identifier("bridge/toast"), "bridge--toast");
    }
}
