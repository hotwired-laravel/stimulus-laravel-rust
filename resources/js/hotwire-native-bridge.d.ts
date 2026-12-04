// Types for @hotwired/hotwire-native-bridge, which ships none. Written by stimulus-laravel.
declare module '@hotwired/hotwire-native-bridge' {
    import { Controller } from '@hotwired/stimulus';

    export interface BridgeMessage {
        id: string;
        component: string;
        event: string;
        data: Record<string, any>;
    }

    export class BridgeComponent<ElementType extends Element = HTMLElement> extends Controller<ElementType> {
        static component: string;
        get component(): string;
        get platformOptingOut(): boolean;
        get enabled(): boolean;
        get bridgeElement(): BridgeElement;
        send(event: string, data?: Record<string, unknown>, callback?: (message: BridgeMessage) => void): void;
    }

    export class BridgeElement {
        constructor(element: Element);
        element: Element;
        get title(): string;
        get enabled(): boolean;
        get disabled(): boolean;
        get platform(): string | undefined;
        enableForComponent(component: BridgeComponent): void;
        hasClass(className: string): boolean;
        attribute(name: string): string | null;
        bridgeAttribute(name: string): string | null;
        setBridgeAttribute(name: string, value: string): void;
        removeBridgeAttribute(name: string): void;
        click(): void;
    }
}
