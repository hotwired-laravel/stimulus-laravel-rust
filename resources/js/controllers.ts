// Registers every controller in this folder: `hello_controller.ts` as `hello`, and
// `admin/user_profile_controller.ts` as `admin--user-profile`. Make one with
// `laravel stimulus:make hello`.

import type { ControllerConstructor } from '@hotwired/stimulus';
import { Stimulus } from '../stimulus';

const controllers = import.meta.glob<{ default?: ControllerConstructor }>('./**/*_controller.{js,ts}', {
    eager: true,
});

for (const [path, module] of Object.entries(controllers)) {
    const identifier = path
        .replace(/^\.\//, '')
        .replace(/_controller\.[jt]s$/, '')
        .replace(/\//g, '--')
        .replace(/_/g, '-');

    if (typeof module.default === 'function') {
        Stimulus.register(identifier, module.default);
    } else {
        console.warn(`Stimulus: ${path} has no default export, so it wasn't registered.`);
    }
}
