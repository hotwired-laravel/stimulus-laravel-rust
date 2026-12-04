# Stimulus for Laravel Rust — Specification

This crate brings [Stimulus](https://stimulus.hotwired.dev) to [Laravel Rust](https://laravel.com/rust) applications.
It is a rewrite of the PHP [`hotwired-laravel/stimulus-laravel`](https://github.com/hotwired-laravel/stimulus-laravel)
package, following the same approach as [`turbo-laravel-rust`](https://github.com/hotwired-laravel/turbo-laravel-rust).

This document records every design decision. Each pull request implements one or more sections and links back here.

## Contents

1. [Goals and non-goals](#1-goals-and-non-goals)
2. [Package shape](#2-package-shape)
3. [Making controllers: `stimulus:make`](#3-making-controllers-stimulusmake)
4. [Frontend setup: `stimulus:install`](#4-frontend-setup-stimulusinstall)
5. [Agent skills: `stimulus:skills`](#5-agent-skills-stimulusskills)
6. [Delivery plan](#6-delivery-plan)
7. [Later](#7-later)

---

## 1. Goals and non-goals

**Goals**

- It's a Laravel Rust package, built by following the [package development guide](https://laravel.com/rust/docs/packages).
- It's tooling: it sets Stimulus up in a Vite application, makes controllers and publishes agent skills. It adds
  nothing to the application at runtime.
- Commands and output read like turbo-laravel's, so the two packages feel like one family.

**Kept from the PHP package**

| PHP | Here |
| --- | --- |
| `stimulus:install` (Vite path) | `stimulus:install` (§4) |
| `stimulus:make` / `make:stimulus`, `--bridge=` | `stimulus:make`, with `make:stimulus` as a visible alias (§3) |
| `stimulus:publish-boost` | `stimulus:skills` (§5) |
| `install --strada` | `install --bridge` (§4) |

**Dropped**

- **The `@controller` and `@target` Blade directives.** They save little over writing `data-controller` and
  `data-{controller}-target` by hand, and they hide the attributes the Stimulus docs, agents and readers expect to see.
  The `stimulus-basics` skill shows how to write the attributes in MiniJinja instead. With them go the
  `StimulusLaravel` facade and `Features`.
- **The generated manifest and `stimulus:manifest`.** `controllers/index` registers every controller with
  `import.meta.glob` (§4), so Vite picks up new controllers by itself, and `stimulus:make` no longer regenerates a file or
  runs `npm run build`.
- **Importmap support**: `stimulus:publish`, `stimulus-loading.js`, the importmap install path and the
  `stimulus-laravel-assets` tag. laravel-rust has no importmap yet (§7).
- **The config file.** `controllers_path` is always `resources/js/controllers`, which the PHP manifest command already
  assumed.

---

## 2. Package shape

### Crate

- The package is named `stimulus-laravel` on crates.io, with `[lib] name = "stimulus"`.
- It's a single crate, with no proc macros.
- It depends on `laravel-rust = { version = "0.2", default-features = false }`, with no features. It doesn't render
  views, so it doesn't need `minijinja`.
- It's a regular dependency, not a dev-dependency: commands run through the application's binary
  (`laravel stimulus:make` is `cargo run -- stimulus:make`), which dev-dependencies aren't linked into.

### Layout

```
src/
  lib.rs          crate docs, re-exports
  provider.rs     StimulusServiceProvider
  make.rs         stimulus:make
  install.rs      stimulus:install
  skills.rs       stimulus:skills
  frontend.rs     what the commands share: the entry file, JS or TS
resources/js/     the files the commands write, embedded with include_str!
app-skills/       the agent skills and their references
tests/            integration tests, run in a temporary application folder
```

### Service provider

`StimulusServiceProvider::register` adds `stimulus:install`, `stimulus:make` and `stimulus:skills`, only in the `local`
and `testing` environments, since they change the application's files. In other environments it does nothing.

### JavaScript or TypeScript

The commands look for the entry file the way turbo-laravel does: `resources/js/app.{ts,tsx,js,jsx}`, in that order.
When it's `app.ts` or `app.tsx`, they write TypeScript (`.ts`); otherwise JavaScript (`.js`). There's no flag to pick
one.

The files the commands write follow the laravel-rust skeleton's formatter (single quotes, semicolons, four spaces), so
`vp check` passes on a fresh application.

### Tests

Integration tests run the commands in a temporary application folder, with processes faked, like turbo-laravel's
`tests/common/project.rs`. The pure functions (names, identifiers, import insertion) have unit tests.

---

## 3. Making controllers: `stimulus:make`

```shell
laravel stimulus:make hello                          # resources/js/controllers/hello_controller.ts
laravel stimulus:make admin/UserProfile              # admin/user_profile_controller.ts, "admin--user-profile"
laravel stimulus:make bridge/toast --bridge=toast    # a Hotwire Native bridge component
laravel make:stimulus hello                          # the same command
```

### Names

They follow the PHP package:

- A trailing `_controller` is dropped, so `hello_controller` and `hello` make the same file. So is an extension
  (`hello.ts`).
- Each path segment is snake_cased, and dashes become underscores: `admin/UserProfile` and `admin/user-profile` both
  make `admin/user_profile_controller`.
- The identifier is the path with `/` as `--` and `_` as `-`: `admin--user-profile`. It's the same rule as
  `controllers/index` (§4).

### Files

- The file is `resources/js/controllers/{name}_controller.{ts,js}`, by the entry file (§2). Without an entry file it's
  `.js`.
- The stub is `resources/js/controller.js`, or `resources/js/bridge.js` with `--bridge=<component>`, which fills in
  `static component = "<component>"`. They're valid TypeScript too, so both languages share them. Both carry a
  `// Connects to data-controller="<identifier>"` hint, as in PHP. The bridge stub doesn't import `BridgeElement`,
  which it doesn't use, so a fresh component passes the application's linter.
- `@hotwired/hotwire-native-bridge` ships no types. In a TypeScript application, making a bridge component also writes
  `resources/js/types/hotwire-native-bridge.d.ts`, which declares `BridgeComponent` (a typed Stimulus `Controller`)
  and `BridgeElement`, unless the file exists.
- When `{name}_controller.js` or `{name}_controller.ts` exists, the command fails and changes nothing, unless
  `--force` is passed. `--force` replaces the file at the path it would write. (PHP overwrote it silently.)
- It prints the file it wrote and the identifier: `Connect it with data-controller="admin--user-profile"`.
- When there's no `resources/js/controllers/index.{js,ts}`, it warns that nothing registers the controller and suggests
  `stimulus:install`.

---

## 4. Frontend setup: `stimulus:install`

laravel-rust has no `vendor:publish`, so the command writes the files itself, from copies embedded with `include_str!`.
In order, it:

1. Finds the entry file (§2). Without one it fails before writing anything, and prints what to set up by hand.
2. Writes `resources/js/stimulus.{ts,js}`, which starts the application:

   ```js
   import { Application } from '@hotwired/stimulus';

   const Stimulus = Application.start();

   // Configure Stimulus development experience
   Stimulus.debug = false;

   window.Stimulus = Stimulus;

   export { Stimulus };
   ```

   The TypeScript version declares `Window.Stimulus`.
3. Writes `resources/js/controllers/index.{ts,js}`, which registers every controller in the folder:

   ```js
   import { Stimulus } from '../stimulus';

   const controllers = import.meta.glob('./**/*_controller.{js,ts}', { eager: true });

   for (const [path, module] of Object.entries(controllers)) {
       const identifier = path
           .replace(/^\.\//, '')
           .replace(/_controller\.[jt]s$/, '')
           .replace(/\//g, '--')
           .replace(/_/g, '-');
       // registers module.default, or warns when there's none
   }
   ```

   Both versions glob `.js` and `.ts`, so a TypeScript application can still hold JavaScript controllers. Files that
   don't end in `_controller` are ignored. It replaces PHP's generated manifest without needing the
   `stimulus-vite-helpers` package.
4. Keeps either file when it exists (in either extension), unless `--force` is passed.
5. Adds `import './controllers'` after the entry file's last import, with a semicolon when that import has one. It
   never rewrites the rest of the file, so running it again changes nothing. There's no `libs/` folder.
6. With `--bridge`, in a TypeScript application, writes the bridge's types (§3) unless they exist or `--force` is
   passed.
7. Unless `--without-skills`, publishes the agent skills (§5).
8. Unless `--no-install`, installs `@hotwired/stimulus` (and `@hotwired/hotwire-native-bridge` with `--bridge`) with the
   package manager the lockfile names: pnpm, yarn, bun, or npm otherwise. It doesn't build, since `npm run dev` runs
   Vite.

It installs in any application, Inertia included, without comment. The README says Stimulus is meant for
server-rendered `.html` views.

The entry-file and package-manager code is adapted from turbo-laravel, not shared, so the crates stay independent.

---

## 5. Agent skills: `stimulus:skills`

laravel-rust has no way for packages to add skills, so stimulus-laravel follows turbo-laravel's pattern, replacing the
PHP package's Boost guidelines:

- `app-skills/` holds two skills:
  - `stimulus-basics`: controllers, targets, values, classes, actions and outlets, written as plain `data-*` attributes
    in MiniJinja views; the `js` filter for Object and Array values in double-quoted attributes; `stimulus:make`; file
    and identifier naming; and controllers across Turbo visits (`connect` and `disconnect`).
  - `stimulus-bridge`: Hotwire Native bridge components.
- Each `SKILL.md` is thin: when to use it, rules, pitfalls and the list of its references. The references
  (`app-skills/*/references/*.md`) stay in the installed crate, and `stimulus-basics/scripts/app-skills-path.sh` prints
  where. They're mostly HTML and JavaScript, so they aren't doctests; a test checks every reference exists and is listed.
- `laravel stimulus:skills` writes the `SKILL.md` files (and the script) to `.agents/skills/stimulus-*/`, rewriting them
  every run and reporting each as written, updated or skipped. Every `SKILL.md` has a "Managed by stimulus-laravel"
  comment.
- It removes `stimulus-*` skill folders this version no longer ships, but only ones with that comment.
- It writes `app-skills/guideline.md` between `<!-- stimulus-laravel -->` and `<!-- /stimulus-laravel -->` in
  `AGENTS.md`, replacing the block on later runs. Without an `AGENTS.md`, it warns.

---

## 6. Delivery plan

The scaffold and this spec are committed to `0.x`. The rest are stacked pull requests, each with its own tests:

| # | PR | Branch | Sections | Depends on |
| --- | --- | --- | --- | --- |
| 0 | Scaffold and spec | `0.x` | §1, §2 | — |
| 1 | `stimulus:make` | `make-command` | §3 | 0 |
| 2 | `stimulus:install` | `install-command` | §4 | 1 |
| 3 | `stimulus:skills` | `agent-skills` | §5 | 2 |
| 4 | README | `readme` | §1 | 3 |

Before the last PR is ready, the stack is checked end to end in a laravel-rust application, through a path dependency:
`stimulus:install`, `stimulus:make`, then `vp build` and `tsc --noEmit`.

---

## 7. Later

- Importmap support, once laravel-rust has importmaps: the `stimulus-loading` module, eager and lazy loading, and the
  importmap path in `stimulus:install`.
