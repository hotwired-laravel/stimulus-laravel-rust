# Bridge components

## Making one

```sh
laravel stimulus:make bridge/form --bridge=form    # controllers/bridge/form_controller.ts → "bridge--form"
```

## A component

```js
// resources/js/controllers/bridge/form_controller.js
import { BridgeComponent, BridgeElement } from '@hotwired/hotwire-native-bridge';

export default class extends BridgeComponent {
    static component = 'form'; // must match the native component's name
    static targets = ['submit'];

    submitTargetConnected(target) {
        const submitButton = new BridgeElement(target);
        const submitTitle = submitButton.title;

        this.send('connect', { submitTitle }, () => {
            target.click();
        });
    }
}
```

```html
<form method="post" action="{{ route('posts::store') }}" data-controller="bridge--form">
    <button type="submit" data-bridge--form-target="submit" data-bridge-title="Publish">
        Publish
    </button>
</form>
```

The native app shows its own "Publish" button. Tapping it runs the callback, which clicks the HTML button.

## `BridgeComponent`

It extends Stimulus's `Controller`, so targets, values and actions work as usual.

| Member | Purpose |
| --- | --- |
| `static component` | The native component's name |
| `this.enabled` | Whether the native app supports the component |
| `this.platformOptingOut` | Whether the element opts out on the current platform |
| `this.bridgeElement` | `this.element` as a `BridgeElement` |
| `this.send(event, data, callback)` | Sends a message to the native component; `callback` runs when it replies |

## `BridgeElement`

| Member | Purpose |
| --- | --- |
| `title` | From `data-bridge-title`, then `aria-label`, then the text or value |
| `disabled`, `enabled` | Whether `data-bridge-disabled` applies to the current platform |
| `enableForComponent(component)` | Removes `data-bridge-disabled` |
| `bridgeAttribute(name)` | Reads `data-bridge-{name}` |
| `setBridgeAttribute(name, value)` | Writes `data-bridge-{name}` |
| `removeBridgeAttribute(name)` | Removes `data-bridge-{name}` |

## Attributes

| Attribute | Purpose |
| --- | --- |
| `data-bridge-title="Save"` | The title the native component shows |
| `data-bridge-disabled="true"` | Disables the element for the bridge: `true`, `false`, `ios` or `android` |
| `data-bridge-{name}` | Custom data for the native component, read with `bridgeAttribute` |
| `data-controller-optout-ios` | Turns the component off on iOS |
| `data-controller-optout-android` | Turns the component off on Android |

## Communication

1. Set up bridge elements in target callbacks (`{name}TargetConnected`).
2. Check `this.enabled` before sending.
3. Send messages with `this.send(event, data, callback)`.
4. Handle the native reply in the callback.
