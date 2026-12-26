# Ethereum

Review your Ethereum wallet, follow bridge transfers and check relay finality with test funds.

Use isolated development networks, test data and disposable keys. Browser tests do not require access to a funded account.

## Work in PsiDE

1. In **Open from GitHub**, choose **gofractally/ethereum** on `main` or open this directory. Use the SDK version in [pside.lock](pside.lock).
2. In **Tests**, run all cases, filter by suite, or rerun a single case. Tests are discovered from [tests/pside.json](tests/pside.json) in this checkout. They run in a browser with local fixtures.
3. Review the pinned service interfaces in **Dependencies**. Build the web view and the Rust targets in [pside.json](pside.json) together. A successful build includes the service schemas, documentation, source snapshot and module digests.
4. Use a disposable development chain for integration tests. Review @eth and all its companion accounts in [network.json](network.json) before approving installation.

## Reproduce the build

Set `PSIDE_SDK` to the directory containing the matching kit’s `pside.mjs`. Choose a fresh output directory outside the checkout.

```sh
node "$PSIDE_SDK/pside.mjs" deps check .
node "$PSIDE_SDK/pside.mjs" build . --out ../ethereum-build
node "$PSIDE_SDK/pside.mjs" verify ../ethereum-build
```

## Source and maintenance

* [API and service documentation](docs/API.md)
* [Browser development](tools/README.md)
* [Rust service and client sources](rust)
* [App Store listing](appstore/listing.md)

Make changes and run the tests in this repository. A platform release selects a reviewed commit and package digest independently of the latest development branch.

## Local checks

From the rust directory, run `cargo test --locked --workspace --all-features` with Rust and a C compiler. The portable workspace exercises the native libraries. Use PsiDE for the complete service, plugin and web build.

For a private-chain rehearsal, install the corresponding block relay and the `signhash` contract before the bridge. Signing providers, finality checkpoints and an external node require separate setup. A successful browser test only exercises simulated network replies. Do not use production keys or assets on a TestUsers chain.

## Psibase workspace

The platform mounts this repository at `apps/ethereum/app`. The original
`apps/ethereum` workspace paths point here. Services and plugin sources are
shared under `rust/`. Where the SDK needs prepared modules, the native
compiler uses the corresponding `rust/upstream/` inputs. Keep these
variants synchronized when changing their interfaces.

`platform/` holds the additional native tests, deployment metadata and
[workspace guide](platform/README.md). From a configured Psibase checkout
run `cd apps/ethereum && ./build.sh test` for the native suite. Run
`tests/walk.sh` only against a disposable development network. The PsiDE
browser suite is independent of those integration prerequisites.
