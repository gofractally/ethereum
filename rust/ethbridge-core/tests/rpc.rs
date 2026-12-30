// Compile the plugin's real Ethereum RPC adapter against the native proof
// verifier, without requiring a running client host or network access.
#[allow(dead_code)]
#[path = "../../ethereum-client-plugin/src/evidence/witness.rs"]
mod witness;
