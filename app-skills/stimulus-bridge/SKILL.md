---
name: stimulus-bridge
description: >-
  Writing Hotwire Native bridge components in a Laravel Rust app that uses the stimulus-laravel crate. Activates when
  creating or changing files in resources/js/controllers/bridge; running `laravel stimulus:make --bridge`; using
  BridgeComponent, BridgeElement, data-bridge-* attributes or @hotwired/hotwire-native-bridge; or when the user
  mentions Hotwire Native, Strada, bridge components or native components.
---

<!-- Managed by stimulus-laravel. Run `laravel stimulus:skills` to update it, and add your own skill for app-specific notes. -->

# Stimulus Bridge Components

A bridge component is a Stimulus controller that talks to a native component in a [Hotwire Native](https://native.hotwired.dev) iOS or Android app. It extends `BridgeComponent` from `@hotwired/hotwire-native-bridge`.

## Rules

- Make them with `laravel stimulus:make bridge/{name} --bridge={component}`, which fills in `static component`. Keep them in `resources/js/controllers/bridge/`, so their identifiers read `bridge--{name}`.
- `static component` must match the native component's name exactly.
- The package must be installed: `laravel stimulus:install --bridge`, or `npm install @hotwired/hotwire-native-bridge`.
- The package ships no TypeScript types. In TypeScript apps, `stimulus:make --bridge` and `stimulus:install --bridge` write `resources/js/types/hotwire-native-bridge.d.ts`, which types `BridgeComponent` as a Stimulus `Controller` and `BridgeElement`. Edit it if you need more of the API; it's the app's file.
- Check `this.enabled` before sending, since browsers and native apps without the component don't support it.
- Keep the page working in a browser: the bridge enhances the native app, it doesn't replace the HTML.

## References

The detailed references ship with the installed crate, so they match its version. Find them with:

```sh
.agents/skills/stimulus-basics/scripts/app-skills-path.sh
```

Then read, under that path:

| Reference | Covers |
| --- | --- |
| `stimulus-bridge/references/bridge-components.md` | `BridgeComponent`, `BridgeElement`, sending messages, `data-bridge-*` attributes, opting out per platform |

The full guide is at https://native.hotwired.dev/reference/bridge-components.
