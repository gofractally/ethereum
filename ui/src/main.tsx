// Redirect standalone tabs before starting a router, a session or a plugin.
import { launch } from "./launch";
launch(window, () => { void import("./start").then(page => page.start()); });
