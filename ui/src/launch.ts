// Same guard in the bundled page and in the tests of tab/frame navigation.
import { onlyInHome } from "@psibase/common-lib";

export function launch(host: Parameters<typeof onlyInHome>[0], start: () => void) {
    if (!onlyInHome(host)) start();
}

/** An inline document has no application URL, history, or Home sign-in. */
export const isInlineDocument = (location: Pick<Location, "protocol" | "pathname">): boolean =>
    location.protocol === "about:" && location.pathname === "srcdoc";
