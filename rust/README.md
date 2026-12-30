# Native tests

Start in a project materialized by `psidk deps fetch`. The source under
`libraries/` is verified against `dependencies.lock`. The local Cargo
workspace runs these same sources with the native dependencies in
`rust/Cargo.lock`. Its vector fixtures and test harnesses stay in this repo.

Run from the Ethereum repository root with Rust 1.100, Git and a C compiler.
Point the runner at the PSIO crate in the checkout prepared by Psibase.

```sh
tools/check-native.sh "$PSIBASE/external/psio/rust/psio"
```

For a standalone checkout, only the pinned PSIO source is required.

```sh
git clone https://github.com/gofractally/psio.git ../psio
git -C ../psio checkout --detach c9504032f069cdb49c6d6b7f6cf6a7add4a0413d
tools/check-native.sh ../psio/rust/psio
```

The pin matches Psibase `7c5cb13a14bc1841c935dbe57b0d503233a7c828`.
The runner checks the pin and the two local crates, then supplies a Cargo
path override for `psio`. It runs `cargo test --locked --workspace --all-features`
without changing the manifests PsiDE uses. The first run needs access to
the locked registry crates or a populated Cargo cache. Set
`CARGO_NET_OFFLINE=true` to require cached crates. By default the runner
removes its temporary build directory on exit. Set `CARGO_TARGET_DIR` to
an absolute path outside the project to reuse compiled artifacts.

The native workspace covers bridge rules, relay proof verification, signing
and the fixture generator. The bridge tests also compile the client plugin’s
Ethereum RPC adapter against the verifier with saved Sepolia responses. The tests use local vectors, including saved
mainnet and Sepolia evidence. They need no running chain, account or private
credentials. Use PsiDE for the service, plugin and browser tests.
