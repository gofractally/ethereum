// Use the real SDK redirect logic with an isolated window and a recorded start callback.
import { suite } from "./spec";
const { describe, expect, it } = suite("main");

import { isInlineDocument, launch } from "../ui/src/launch";

const started: string[] = [];
type Played = {
    window: Record<string, unknown>;
    /** Every call made on the window, its document, its history or its place, and everything asked, in order. */
    did: string[];
};

/** A window at `address`: the top of its tab, or (`framedBy`) a frame of a page at that address. */
const play = (address: string, framedBy?: string): Played => {
    const at = new URL(address);
    const did: string[] = [];
    const told =
        (what: string) =>
        (...said: unknown[]) =>
            void did.push(`${what}(${said.map((one) => (typeof one === "string" ? one : typeof one)).join(", ")})`);
    // Of a place, a history and a document, what is not played is not
    // there: an entry that reaches for it fails here by name.
    const whole = <T extends object>(name: string, members: T): T =>
        new Proxy(members, {
            get: (target, key, receiver) => {
                if (typeof key === "symbol" || key in target) return Reflect.get(target, key, receiver);
                throw new Error(`the entry reached for ${name}.${key}, which this test does not play`);
            },
        });
    const location = whole("location", {
        protocol: at.protocol,
        host: at.host,
        hostname: at.hostname,
        port: at.port,
        origin: at.origin,
        href: at.href,
        pathname: at.pathname,
        search: at.search,
        hash: at.hash,
        replace: told("location.replace"),
        assign: told("location.assign"),
        reload: told("location.reload"),
    });
    const history = whole("history", {
        state: null,
        length: 1,
        replaceState: told("history.replaceState"),
        pushState: told("history.pushState"),
    });
    const document = whole("document", {
        getElementById: told("document.getElementById"),
        querySelector: told("document.querySelector"),
        createElement: told("document.createElement"),
        addEventListener: told("document.addEventListener"),
        removeEventListener: told("document.removeEventListener"),
    });
    const window: Record<string, unknown> = {
        location,
        history,
        document,
        addEventListener: told("window.addEventListener"),
        removeEventListener: told("window.removeEventListener"),
        postMessage: told("window.postMessage"),
        open: told("window.open"),
    };
    const outer = framedBy ? { location: { host: new URL(framedBy).host }, postMessage: told("parent.postMessage") } : window;
    window.self = window;
    window.window = window;
    window.top = outer;
    window.parent = outer;
    return { window, did };
};

const load = async (played: Played) => {
    started.length = 0;
    launch(played.window as unknown as Window, () => { started.push("the page"); });
    return played.did;
};

describe("the Ethereum app's page, opened", () => {
    it("only the inline document requires Home before opening the wallet", () => {
        expect(isInlineDocument(new URL("about:srcdoc"))).toBe(true);
        expect(isInlineDocument(new URL("about:blank"))).toBe(false);
        expect(isInlineDocument(new URL("https://eth.psibase.example:8080/relay?next=about:srcdoc"))).toBe(false);
        expect(isInlineDocument(new URL("http://localhost:5173/relay"))).toBe(false);
    });

    it("at its own address, as the top of a tab: hands the tab to Home at the same place, and does nothing more", async () => {
        const played = play("https://eth.psibase.example:8080/relay?from=bridge&note=two+words#here");
        expect(await load(played)).toEqual(["location.replace(https://home.psibase.example:8080/@eth/relay?from=bridge&note=two+words#here)"]);
        expect(started).toEqual([]);
    });

    it("at its own address with nothing after it: Home, with the app at its first screen", async () => {
        const played = play("https://eth.psibase.example:8080/");
        expect(await load(played)).toEqual(["location.replace(https://home.psibase.example:8080/@eth/)"]);
        expect(started).toEqual([]);
    });

    it("in Home's frame: the page starts, and the entry itself touches nothing", async () => {
        const played = play("https://eth.psibase.example:8080/about?part=terms#move-out", "https://home.psibase.example:8080/@eth/about?part=terms#move-out");
        expect(await load(played)).toEqual([]);
        expect(started).toEqual(["the page"]);
    });

    it("on a host with no network above it (a developer's own server): there is no Home for it, and the page starts", async () => {
        const played = play("http://localhost:5173/relay");
        expect(await load(played)).toEqual([]);
        expect(started).toEqual(["the page"]);
    });
});
