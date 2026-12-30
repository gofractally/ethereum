# Native tests

`psidk deps fetch` fills a shared cache. Cargo needs real files under
`libraries/`, so run the native checks in a disposable workspace.
The stage reads the app’s committed sources and checks library CIDs against
`dependencies.lock`. No running chain, wallet or live RPC is required.

Use Python 3.12+, Rust 1.100, Git, a C compiler and the matching `psidk`
on PATH. Start at the Psinet root with the app, Psibase and provider
submodules initialized. Use a clean app checkout and a new output
directory outside the checkouts. Set `PSIO` to a clean PSIO Git checkout
at `c9504032f069cdb49c6d6b7f6cf6a7add4a0413d`.

```sh
python3 tools/native-workspace.py apps/ethereum ../ethereum-native --psio "$PSIO"
sh ../ethereum-native/app/tools/check-native.sh "$PSIO/rust/psio"
```

For a standalone app checkout, replace `apps/ethereum` with its path.
The staging command still needs Psinet’s tools and Psibase checkout.
It looks up pinned commits in Psinet’s local provider mirrors. Alternatively,
add `--source DIR` to the first command to read `DIR/<CID>` folders
or verified inputs under `DIR/libraries/`.

The runner uses a local Cargo path override for PSIO. It covers the bridge rules, relay proofs, signing and fixture generator. RPC adapter tests use saved Sepolia responses and the verifier.

The runner uses the locked workspace and all features. The first run may
need registry access. Set `CARGO_NET_OFFLINE=true` with a populated cache.
Set `CARGO_TARGET_DIR` outside the workspace to reuse compiled artifacts.
