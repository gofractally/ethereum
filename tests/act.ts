// PsiDE runs production React in a real browser. Flush each interaction,
// then use browser tasks for pending effects, transitions and plugin results.
import { flushSync } from "react-dom";
export const act = <T,>(work: () => T) => flushSync(work);
const events = new MessageChannel();
const waiting: Array<() => void> = [];
events.port1.onmessage = () => waiting.shift()?.();
export async function settle() {
    for (let i = 0; i < 5; ++i) {
        await new Promise<void>(done => {
            waiting.push(done);
            events.port2.postMessage(null);
        });
    }
}

const restored: Array<() => void> = [];
export function spyOn(host: typeof globalThis, key: "setTimeout" | "setInterval") {
    const old = host[key];
    const calls: unknown[][] = [];
    const timer = new Proxy(old, {
        apply(target, self, args) {
            calls.push(args);
            return Reflect.apply(target, self, args);
        },
    });
    const mockRestore = () => { if (host[key] === timer) host[key] = old; };
    restored.push(mockRestore);
    host[key] = timer;
    return { mock: { calls }, mockRestore };
}
export function restoreTimers() {
    while (restored.length) restored.pop()!();
}
