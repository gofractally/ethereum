// Compile exactly the client plugin queries consumed by the UI and its tests.
import { readFile, writeFile, mkdir, readdir } from "node:fs/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { join, resolve } from "node:path";
const sdk = process.env.PSIDE_SDK;
if (!sdk) throw Error("Set PSIDE_SDK to the PsiDE SDK directory.");
const root = fileURLToPath(new URL("../", import.meta.url));
const { prepareQueries } = await import(pathToFileURL(resolve(sdk, "engine.mjs")).href);
const schema = "rust/ethereum-client-api/schema.bin", sdl = "rust/ethereum-client-api/schema.graphql", queries = "ui/src/queries", generated = "ui/src/generated";
const files = new Map();
for (const path of [schema, sdl, ...(await readdir(join(root, queries))).filter(s => s.endsWith(".graphql")).map(s => queries + "/" + s)]) {
    files.set(path, await readFile(join(root, path)));
}
await prepareQueries(files, { schema, sdl, queries, generated });
const check = process.argv.includes("--check");
if (!check) await mkdir(join(root, generated), { recursive: true });
for (const [name, bytes] of files) {
    if (!name.startsWith(generated + "/")) continue;
    const path = join(root, name);
    if (check) {
        if (!(await readFile(path)).equals(bytes)) throw Error("Stale " + name);
    } else await writeFile(path, bytes);
}
for (const path of await readdir(join(root, generated))) {
    if (!files.has(generated + "/" + path)) throw Error("Obsolete generated query " + path);
}
