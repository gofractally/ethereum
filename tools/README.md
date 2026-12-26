# Ethereum browser checks

Open Tests in PsiDE to discover and run the cases in `tests/web.ts`. 125 checks cover the Home launch guard, live plugin requests and responses, amounts, wording and the actual React screens. The screen tests render with production React in PsiDE’s sandbox. It disables native form submission, so the harness dispatches a cancelable submit event after checking the submitter and form validity. Test replies come from the upstream Rust plugin fixtures under `tests/fixtures`. No wallet or chain is contacted.

The UI and its tests check against PsiDE’s strict TypeScript environment. The plugin’s binary schema and SDL under `rust/ethereum-client-api` are the source of the prepared queries committed in `ui/src/generated`. After changing a schema or query, regenerate them with `node tools/queries.mjs`. 
Set `PSIDE_SDK` to the matching SDK directory. From the repository root, verify the checked-in files and typecheck the project.

```sh
node tools/queries.mjs --check
node tools/check.mjs
```

## Refreshing browser dependencies

PsiDE uses committed ES modules and declarations, so running the app or tests requires no npm install. After updating package versions or imports, regenerate the modules and notices in a maintenance checkout.

```sh
cd tools/ui
npm ci --ignore-scripts
node prepare.mjs
node prepare.mjs --check
```

The refresh also builds the appearance preference script from `ui/common/preferences.ts`. Keep its script before the first paint when editing the HTML template.
