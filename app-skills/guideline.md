## Stimulus Laravel

- This app uses [Stimulus](https://stimulus.hotwired.dev) for small JavaScript behaviors on server-rendered MiniJinja views. Controllers live in `resources/js/controllers/` and register themselves: `controllers/index` loads every `*_controller` file.
- Connect controllers with plain `data-*` attributes in the views (`data-controller`, `data-action`, `data-{identifier}-target`, `data-{identifier}-{name}-value`). There are no template helpers for them.
- Make controllers with `laravel stimulus:make {name}`, and Hotwire Native bridge components with `laravel stimulus:make bridge/{name} --bridge={component}`.
- IMPORTANT: Activate the `stimulus-basics` skill when writing or changing a Stimulus controller, or the `data-*` attributes that connect one.
- IMPORTANT: Activate the `stimulus-bridge` skill when writing Hotwire Native bridge components.
- stimulus-laravel manages the `.agents/skills/stimulus-*` skills and this section: run `laravel stimulus:skills` to update them after `cargo update`, instead of editing them.
