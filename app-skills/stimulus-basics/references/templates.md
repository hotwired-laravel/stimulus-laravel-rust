# Attributes in MiniJinja views

Views are MiniJinja templates under `resources/views`. Write Stimulus's attributes as plain HTML; `{{ }}` escapes every value.

## Scalars

```html
<div data-controller="countdown"
     data-countdown-seconds-value="{{ seconds }}"
     data-countdown-expired-class="text-red-600">
    <span data-countdown-target="clock"></span>
</div>
```

Booleans render as `true` and `false`, which is what Boolean values expect:

```html
<details data-controller="disclosure" data-disclosure-open-value="{{ open }}"></details>
```

## Objects and arrays

Use the `js` filter, which is safe inside double quotes:

```html
<canvas data-controller="chart" data-chart-points-value="{{ points|js }}"></canvas>
```

Never write `"{{ points|tojson }}"`: `tojson` doesn't escape double quotes, so user data could break out of the attribute. If you need `tojson`, wrap it in single quotes: `data-chart-points-value='{{ points|tojson }}'`.

## Several controllers on one element

```html
<div data-controller="dropdown clipboard"></div>
```

Build the list in the view when it depends on data:

```html
<div data-controller="card{% if editable %} inline-edit{% endif %}"></div>
```

## Loops

Each iteration gets its own controller instance:

```html
{% for post in posts %}
    <article data-controller="reveal" data-reveal-id-param="{{ post.id }}">
        <button data-action="reveal#toggle">{{ post.title }}</button>
        <div data-reveal-target="body" hidden>{{ post.excerpt }}</div>
    </article>
{% endfor %}
```

## URLs from routes

Pass URLs as values, so controllers never hardcode paths:

```html
<input data-controller="autocomplete"
       data-autocomplete-url-value="{{ route('search::index') }}"
       data-action="input->autocomplete#search">
```

## Forms and CSRF

A controller that sends a non-GET `fetch` needs the CSRF token. Read it from the meta tag in the layout:

```js
const token = document.querySelector('meta[name="csrf-token"]').content;
await fetch(this.urlValue, { method: 'POST', headers: { 'X-CSRF-Token': token } });
```

Prefer a regular form, submitted with `this.element.requestSubmit()`, when Turbo can handle the response.

## With Turbo

- Turbo replaces the `<body>` on every visit, so controllers disconnect and connect again. Keep state in values and the DOM, not in module variables.
- Elements added by Turbo Streams and Frames connect their controllers automatically.
- To act before Turbo caches a page, listen for `turbo:before-cache` in `connect()` and remove the listener in `disconnect()`.
