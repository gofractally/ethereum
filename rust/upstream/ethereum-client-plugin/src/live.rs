//! Inputs for PSIO generation of the two prepared client reads in src/live.rs.
//! Schema paths are relative to the ethereum-client-plugin crate.

mod wallet {
    psio_pql_macros::pql_query! {
        pub mod said,
        schema = "../../libraries/tokens-client-api/schema.bin",
        query = "query($tokens: [Int!]!) { heldBy(tokens: $tokens) { rows { tokenId kind tag amount } more } tokens(ids: $tokens) { id name label } }",
    }
}

mod relay {
    psio_pql_macros::pql_query! {
        pub mod state,
        schema = "../../libraries/ethrelay-client-api/schema.bin",
        query = "{ relay { ready network slot root time period kept capacity staleAt expiresAt paused reason } headers { number hash } }",
    }
}
