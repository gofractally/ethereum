# Native tests

From this directory run the following command with Rust 1.100 and a C toolchain.

```sh
cargo test --locked --workspace --all-features
```

These tests exercise the local bridge, relay and signing rules with test vectors. The first run needs the locked registry packages or a populated Cargo cache. No chain, account, private credentials or Psibase checkout is required. The client interface, chain services and browser tests use PsiDE and the project manifest one directory above.

The full native suite enables the BLS verifier and checks the saved relay and vault evidence against the fixture generator. The Ethereum app uses the deployed relay for verification.
