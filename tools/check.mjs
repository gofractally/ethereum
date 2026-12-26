// Use the same offline compiler and declarations as PsiDE's editor.
import { resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const sdk = process.argv[2] || process.env.PSIDE_SDK;
if (!sdk) throw Error("Pass the PsiDE SDK directory as the first argument or set PSIDE_SDK.");
const load = name => import(pathToFileURL(resolve(sdk, name)).href);
const { readTree } = await load("host.mjs");
const { checkTypes } = await load("typecheck.mjs");
const project = await readTree(root);
const check = await checkTypes(project);
console.log(check.message);
if (!check.ok) process.exitCode = 1;
