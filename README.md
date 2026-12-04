# Stimulus Laravel for Rust

<p>
<a href="https://crates.io/crates/stimulus-laravel"><img src="https://img.shields.io/crates/v/stimulus-laravel" alt="Latest Version"></a>
<a href="LICENSE.md"><img src="https://img.shields.io/crates/l/stimulus-laravel" alt="License"></a>
</p>

## Introduction

[Stimulus](https://stimulus.hotwired.dev/) is a JavaScript framework with modest ambitions. It doesn't seek to take over your entire front-end. In fact, it's not concerned with rendering HTML at all. Instead, it's designed to augment your HTML with just enough behavior to make it shine. Stimulus pairs beautifully with [Turbo](https://github.com/hotwired-laravel/turbo-laravel-rust) to provide a complete solution for fast, compelling applications with a minimal amount of effort. Together they form the core of [Hotwire](https://hotwired.dev/).

Stimulus Laravel for Rust makes it easy to use Stimulus in a [Laravel Rust](https://laravel.com/rust) application that bundles its JavaScript with Vite. It installs Stimulus, registers your controllers automatically, makes new controllers and gives your coding agents skills for writing them.

> [!NOTE]
> Stimulus is meant for server-rendered `.html` views. If your application renders its pages with Inertia and React, you probably don't need it.

#### Inspiration

This package was inspired by the [stimulus-rails gem](https://github.com/hotwired/stimulus-rails) and is the Rust port of [Stimulus Laravel](https://github.com/hotwired-laravel/stimulus-laravel).

## Installation

```shell
cargo add stimulus-laravel
```

Register the service provider in `src/app.rs`:

```rust
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(stimulus::StimulusServiceProvider);
    });
```

The provider only registers the package's commands, and only in the `local` and `testing` environments. It adds nothing to your application in production.

Then run the install command:

```shell
laravel stimulus:install
```

The command looks for your entry file (`resources/js/app.ts`, `app.tsx`, `app.js` or `app.jsx`) and writes TypeScript when it's `app.ts` or `app.tsx`, or JavaScript otherwise. It:

- writes `resources/js/stimulus.{ts,js}`, which starts Stimulus;
- writes `resources/js/controllers/index.{ts,js}`, which registers every controller in that folder;
- imports `./controllers` from your entry file;
- publishes the agent skills (see [Agent skills](#agent-skills));
- installs `@hotwired/stimulus` with the package manager your lockfile names.

| Option | |
| --- | --- |
| `--bridge` | Also install `@hotwired/hotwire-native-bridge`, for [bridge components](#making-a-hotwire-native-bridge-component), and its types in TypeScript applications |
| `--force` | Replace `stimulus.{ts,js}` and `controllers/index.{ts,js}` if they exist |
| `--no-install` | Don't install the npm packages |
| `--without-skills` | Don't publish the agent skills |

Running it again changes nothing.

## Making a New Controller

To make a new Stimulus controller, run:

```shell
laravel stimulus:make hello
```

This creates `resources/js/controllers/hello_controller.ts` (or `.js`) with a hint on how to use it in the DOM:

```js
import { Controller } from '@hotwired/stimulus';

// Connects to data-controller="hello"
export default class extends Controller {
    connect() {}
}
```

There's nothing to register or rebuild: `controllers/index` loads every `*_controller` file, and Vite picks up the new one. Controllers in folders get identifiers with `--`, and underscores become dashes:

```shell
laravel stimulus:make admin/UserProfile    # admin/user_profile_controller.ts → data-controller="admin--user-profile"
```

The command refuses to replace an existing controller unless you pass `--force`. `make:stimulus` is an alias.

### Making a Hotwire Native Bridge Component

Pass `--bridge=` with the name of the native component to make a [Hotwire Native bridge component](https://native.hotwired.dev/reference/bridge-components). For a native Toast component:

```shell
laravel stimulus:make bridge/toast --bridge=toast
```

```js
import { BridgeComponent } from '@hotwired/hotwire-native-bridge';

// Connects to data-controller="bridge--toast"
export default class extends BridgeComponent {
    static component = 'toast';

    //
}
```

`@hotwired/hotwire-native-bridge` ships no TypeScript types, so in a TypeScript application the command also writes `resources/js/types/hotwire-native-bridge.d.ts`, unless it exists. The file is yours to extend.

## Connecting Controllers

Write Stimulus's attributes in your MiniJinja views as plain HTML:

```html
<div data-controller="clipboard" data-clipboard-content-value="{{ invite.url }}">
    <input data-clipboard-target="source" value="{{ invite.url }}" readonly>
    <button data-action="clipboard#copy">Copy</button>
</div>
```

For Object and Array values, use the `js` filter, which is safe inside double quotes: `data-chart-points-value="{{ points|js }}"`.

## Agent Skills

The install command publishes two [Agent Skills](https://agentskills.io) to `.agents/skills/`: `stimulus-basics`, for writing controllers and their attributes, and `stimulus-bridge`, for bridge components. It also adds a section to your `AGENTS.md` that tells agents when to use them.

The package manages these files. After updating the crate, run this to update them:

```shell
laravel stimulus:skills
```

## Manual Installation

If you'd rather set things up yourself:

1. Install Stimulus:

    ```shell
    npm install @hotwired/stimulus
    ```

2. Create `resources/js/stimulus.js`:

    ```js
    import { Application } from '@hotwired/stimulus';

    const Stimulus = Application.start();

    // Configure Stimulus development experience
    Stimulus.debug = false;

    window.Stimulus = Stimulus;

    export { Stimulus };
    ```

3. Create `resources/js/controllers/index.js`, which registers every controller in the folder:

    ```js
    import { Stimulus } from '../stimulus';

    const controllers = import.meta.glob('./**/*_controller.{js,ts}', { eager: true });

    for (const [path, module] of Object.entries(controllers)) {
        const identifier = path
            .replace(/^\.\//, '')
            .replace(/_controller\.[jt]s$/, '')
            .replace(/\//g, '--')
            .replace(/_/g, '-');

        Stimulus.register(identifier, module.default);
    }
    ```

4. Import the controllers from your entry file, such as `resources/js/app.js`:

    ```js
    import './controllers';
    ```

## Contributing

Please see [CONTRIBUTING](https://github.com/hotwired-laravel/stimulus-laravel/blob/main/.github/CONTRIBUTING.md) for details.

## Security Vulnerabilities

Drop me an email at [tonysm@hey.com](mailto:tonysm@hey.com?subject=Security%20Vulnerability) if you want to report
security vulnerabilities.

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.

## Credits

- [Tony Messias](https://github.com/tonysm)
- [All Contributors](https://github.com/hotwired-laravel/stimulus-laravel-rust/graphs/contributors)
