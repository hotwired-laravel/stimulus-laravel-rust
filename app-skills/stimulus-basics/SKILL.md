---
name: stimulus-basics
description: >-
  Writing Stimulus controllers in a Laravel Rust app that uses the stimulus-laravel crate. Activates when creating or
  changing files in resources/js/controllers; running `laravel stimulus:make`; writing data-controller, data-action,
  data-*-target, data-*-value, data-*-class, data-*-outlet or data-*-param attributes in MiniJinja views; or when the
  user mentions Stimulus, Stimulus controllers, sprinkles of JavaScript or progressive enhancement.
---

<!-- Managed by stimulus-laravel. Run `laravel stimulus:skills` to update it, and add your own skill for app-specific notes. -->

# Stimulus Basics

[Stimulus](https://stimulus.hotwired.dev) adds behavior to server-rendered HTML. Handlers render MiniJinja views under `resources/views`, and controllers attach to elements through `data-*` attributes. State lives in the HTML, not in JavaScript objects.

## Rules

- Make controllers with `laravel stimulus:make {name}` (or `make:stimulus`), not by hand. It writes `resources/js/controllers/{name}_controller.{ts,js}` in the app's language and prints the identifier to use.
- Never register controllers by hand. `resources/js/controllers/index` registers every `*_controller.{js,ts}` file under that folder, by its path: `hello_controller` is `hello`, `admin/user_profile_controller` is `admin--user-profile`.
- Write the attributes by hand in the views. There are no template helpers for them.
- Use the `js` filter for Object and Array values in double-quoted attributes: `data-chart-points-value="{{ points|js }}"`. Never put `tojson` inside double quotes, since it doesn't escape them.
- Keep each controller to one responsibility, and design it for several instances on the same page.
- Clean up in `disconnect()` whatever `connect()` set up: timers, observers, listeners on `window` or `document`. With Turbo, controllers connect and disconnect on every visit.
- Build the page so it works without JavaScript first, then enhance it.

## Pitfalls

- An identifier uses dashes where the file name has underscores, and `--` where it has folders. `data-user_profile-target` never matches; `data-user-profile-target` does.
- Targets, values and classes are scoped to the identifier: `data-{identifier}-{name}-target` is wrong, `data-{identifier}-target="{name}"` is right.
- A controller only sees targets inside its own element.
- `{name}ValueChanged()` also runs once on connect, with the initial value.

## References

The detailed references ship with the installed crate, so they match its version. Find them with:

```sh
.agents/skills/stimulus-basics/scripts/app-skills-path.sh
```

Then read, under that path:

| Reference | Covers |
| --- | --- |
| `stimulus-basics/references/controllers.md` | Controller structure, lifecycle, targets, values, classes, outlets, actions and params, error handling |
| `stimulus-basics/references/templates.md` | Writing the attributes in MiniJinja views: loops, values from handlers, escaping, Turbo |

The full Stimulus handbook is at https://stimulus.hotwired.dev/handbook/introduction.
