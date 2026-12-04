# Controllers

## Making one

```sh
laravel stimulus:make clipboard            # resources/js/controllers/clipboard_controller.ts → "clipboard"
laravel stimulus:make admin/UserProfile    # admin/user_profile_controller.ts → "admin--user-profile"
```

The file is `.ts` when the app's entry file is `app.ts` or `app.tsx`, and `.js` otherwise. `controllers/index` registers it on the next Vite reload; there's nothing to rebuild or register.

## Structure

```js
// resources/js/controllers/slideshow_controller.js
import { Controller } from '@hotwired/stimulus';

export default class extends Controller {
    static targets = ['slide'];
    static values = { index: Number, autoplay: Boolean, delay: { type: Number, default: 5000 } };
    static classes = ['active'];
    static outlets = ['progress'];

    connect() { /* the element entered the DOM */ }
    disconnect() { /* it left: clean up here */ }

    next() { /* an action */ }
    indexValueChanged() { /* runs on connect and on every change */ }
}
```

In TypeScript, declare what the static properties create:

```ts
import { Controller } from '@hotwired/stimulus';

export default class extends Controller<HTMLElement> {
    static targets = ['slide'];
    static values = { index: Number };

    declare readonly slideTargets: HTMLElement[];
    declare indexValue: number;
}
```

## Naming

| File | Identifier |
| --- | --- |
| `hello_controller.js` | `hello` |
| `user_profile_controller.ts` | `user-profile` |
| `admin/users_controller.js` | `admin--users` |

## Targets

```html
<div data-controller="slideshow">
    <div data-slideshow-target="slide">1</div>
    <div data-slideshow-target="slide">2</div>
</div>
```

`static targets = ["slide"]` creates `this.slideTarget` (the first, throws without one), `this.slideTargets` and `this.hasSlideTarget`, plus `slideTargetConnected(element)` and `slideTargetDisconnected(element)` callbacks.

## Values

```html
<div data-controller="slideshow" data-slideshow-index-value="1" data-slideshow-autoplay-value="true"></div>
```

Types are `Array`, `Boolean`, `Number`, `Object` and `String`. `static values = { index: Number }` creates `this.indexValue` (read and write, which updates the attribute), `this.hasIndexValue` and the `indexValueChanged(value, previous)` callback. Multi-word names are camelCase in JavaScript and kebab-case in HTML: `perPage` is `data-slideshow-per-page-value`.

## Classes

```html
<div data-controller="search" data-search-loading-class="opacity-50 pointer-events-none"></div>
```

`static classes = ["loading"]` creates `this.loadingClass`, `this.loadingClasses` and `this.hasLoadingClass`.

## Outlets

```html
<div data-controller="chat" data-chat-user-status-outlet=".online-user"></div>
<li class="online-user" data-controller="user-status"></li>
```

`static outlets = ["user-status"]` creates `this.userStatusOutlet`, `this.userStatusOutlets` and `this.hasUserStatusOutlet`, which are the other controllers' instances, plus `userStatusOutletConnected(outlet, element)`.

## Actions

```html
<button data-action="click->slideshow#next">Next</button>
<button data-action="slideshow#next">Next</button>              <!-- click is the button's default -->
<input data-action="focus->form#highlight blur->form#reset">
<div data-action="resize@window->gallery#layout"></div>          <!-- global events -->
<input data-action="keydown.enter->search#submit">              <!-- key filters -->
<form data-action="submit->form#save:prevent"></form>           <!-- options: prevent, stop, self, once -->
```

Default events: `click` for `a` and `button`, `submit` for `form`, `input` for `input` and `textarea`, `change` for `select`, `toggle` for `details`.

## Action params

```html
<button data-action="cart#add" data-cart-id-param="42" data-cart-quantity-param="1">Add</button>
```

```js
add({ params: { id, quantity } }) {
    // id === 42 and quantity === 1: numbers, booleans and JSON are typecast
}
```

## Lifecycle and cleanup

```js
connect() {
    this.timer = setInterval(() => this.refresh(), 1000);
}

disconnect() {
    clearInterval(this.timer);
}
```

## Progressive enhancement

```js
static classes = ['supported'];

connect() {
    if ('clipboard' in navigator) {
        this.element.classList.add(this.supportedClass);
    }
}
```

## Error handling

```js
// resources/js/stimulus.{js,ts}, once for every controller
Stimulus.handleError = (error, message, detail) => {
    console.warn(message, detail);
};
```

Catch errors from `fetch` and other async work in the action itself, and show them in the page.
