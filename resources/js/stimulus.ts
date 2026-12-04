import { Application } from '@hotwired/stimulus';

declare global {
    interface Window {
        Stimulus: Application;
    }
}

const Stimulus = Application.start();

// Configure Stimulus development experience
Stimulus.debug = false;

window.Stimulus = Stimulus;

export { Stimulus };
