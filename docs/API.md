# Ethereum service API

The authoritative interface is the schema embedded in the compiled service. The SDK checks the action annotations against that schema and binds the documentation to the exact schema bytes by SHA-256.

| Service | Action reference | Generated files under `schema/` |
| --- | --- | --- |
| @eth | [eth.rs](eth.rs) | `eth.json` and `eth.docs.json` |
| @eth+1 | [eth-rpc.rs](eth-rpc.rs) | `eth-rpc.json` and `eth-rpc.docs.json` |

## Proofs and custody

Bridge actions carry typed PSSZ facts. Block, child, root and digest fields are 32 bytes each. Vault, contract and receiver addresses are 20 bytes. The signing provider returns a 33-byte compressed public key and a 64-byte compact signature when complete. The Ethereum vault consumes signatures with an additional recovery byte.

The [CLI file reader](../rust/ethereum-cli-view/src/proof_file.rs) accepts external JSON proof files up to 512 KiB. It passes at most 136 [proof steps](../rust/ethereum-client-api/src/lib.rs) to the plugin. Each step carries a typed fact, binary witness, and optional block hash, batch number or child hash. The plugin checks the witness form before submitting. The relay validator checks the proof.

## Queries

The [query schema](../rust/ethbridge-query/query.graphql) describes the fields. The [client plugin](../rust/ethereum-client-plugin/src/queries.rs) sends prepared binary requests to `POST /pql` and reads PSSZ replies. `GET /pql-schema` returns the binary schema used to check the prepared selections.

Select `relay { network { genesisRoot genesisTime forks { epoch version layout } } }` for the relay schedule. A fork carries a four-byte version and the relay layout enum. Treasury, signing provider and deposit publisher are `AccountNumber` fields. For private balances and history the service requires an authenticated session on the bridge host belonging to the requested owner.

## Changing the interface

Update the Rust implementation and the matching action annotations. Document who may call each action, each argument and the result. Regenerate affected client queries and update their tests. Check service schemas and imported dependencies before publishing a new revision.
