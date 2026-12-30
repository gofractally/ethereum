//! Prepared against the bridge's published binary query schema.
//! The source selections are test-only. The chain test recompiles each one
//! and checks its signature and bytecode against the installed service.
use psio::graphql::prepared::{request, Values};

pub(super) struct Prepared {
    signature: u64,
    pql: &'static [u8],
    params: usize,
    #[cfg(test)]
    text: &'static str,
}

impl Prepared {
    pub(super) fn request(&self, bind: impl FnOnce(&mut Values)) -> Result<Vec<u8>, &'static str> {
        let mut values = Values::new(self.params);
        bind(&mut values);
        Ok(request(self.signature, self.pql, &values.finish()?))
    }
}

#[cfg(test)]
pub(super) fn check_schema(bytes: &[u8]) {
    use psio::graphql::{GqlSchema, Query, Variables};
    let schema = GqlSchema::from_bytes(bytes).unwrap();
    for plan in [PUBLIC, MINE, HELD, BATCH, CREDITED, PROVING, WATCH] {
        let query = Query::prepare(&schema, plan.text, None, &Variables::new(), None).unwrap();
        assert_eq!(query.signature, plan.signature, "{}", plan.text);
        assert_eq!(query.pql, plan.pql, "{}", plan.text);
    }
}

pub(super) const PUBLIC: Prepared = Prepared {
    signature: 0xdc1611025c16bbf5,
    pql: &[112, 1, 0, 0, 39, 0, 0, 0, 0, 16, 14, 0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0, 7, 0, 8, 16, 3, 0, 0, 0, 1, 0, 2, 0, 9, 0, 1, 16, 6, 0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 5, 16, 13, 0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0, 7, 16, 3, 0, 0, 0, 1, 0, 2, 0, 8, 0],
    params: 0,
    #[cfg(test)]
    text: "query { bridge { chainId vault paused feeBps publisherBps withdrawalFee batchSize treasury signers { index provider address } batch } coins { token contract decimals places reserve locked } batches { nonce status gathered made settled block digest payments { token receiver units } signatures } }",
};

pub(super) const MINE: Prepared = Prepared {
    signature: 0xae352de2937f1fc3,
    pql: &[112, 1, 0, 1, 26, 0, 0, 0, 3, 48, 23, 0, 0, 131, 0, 0, 1, 16, 9, 0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0, 7, 0, 8, 0, 2, 16, 9, 0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0, 7, 0, 8, 0, 1, 0, 0, 0],
    params: 1,
    #[cfg(test)]
    text: "query($owner: AccountNumber!) { mine(owner: $owner) { held deposits { id token amount credited fee bounty publisher block time } withdrawals { id token receiver amount fee created finished status batch } } }",
};

pub(super) const HELD: Prepared = Prepared {
    signature: 0xb477b3315cdc10bd,
    pql: &[
        112, 1, 0, 2, 3, 0, 0, 0, 4, 32, 0, 3, 1, 135, 1, 0, 0, 0, 1, 0, 0, 0,
    ],
    params: 2,
    #[cfg(test)]
    text:
        "query($owner: AccountNumber!, $tokens: [Int!]!) { held(owner: $owner, tokens: $tokens) }",
};

pub(super) const BATCH: Prepared = Prepared {
    signature: 0xe81c5227ba793fe9,
    pql: &[112, 1, 0, 1, 20, 0, 0, 0, 6, 48, 17, 0, 0, 131, 0, 16, 13, 0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0, 7, 16, 3, 0, 0, 0, 1, 0, 2, 0, 8, 0, 1, 0, 2, 0, 1, 0, 0, 0],
    params: 1,
    #[cfg(test)]
    text: "query($nonce: UInt64!) { batch(nonce: $nonce) { batch { nonce status gathered made settled block digest payments { token receiver units } signatures } published call } }",
};

pub(super) const CREDITED: Prepared = Prepared {
    signature: 0xc35f64fe19820a96,
    pql: &[112, 1, 0, 1, 2, 0, 0, 0, 7, 32, 0, 131, 1, 0, 0, 0],
    params: 1,
    #[cfg(test)]
    text: "query($ids: [UInt64!]!) { credited(ids: $ids) }",
};

pub(super) const PROVING: Prepared = Prepared {
    signature: 0xdea4c8e72fad10d4,
    pql: &[112, 1, 0, 1, 18, 0, 0, 0, 7, 32, 0, 131, 8, 16, 14, 0, 0, 16, 7, 0, 0, 0, 1, 0, 2, 16, 3, 0, 0, 0, 1, 0, 2, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 1, 0, 0, 0],
    params: 1,
    #[cfg(test)]
    text: "query($ids: [UInt64!]!) { credited(ids: $ids) relay { network { genesisRoot genesisTime forks { epoch version layout } } period current next slot root } }",
};

pub(super) const WATCH: Prepared = Prepared {
    signature: 0x1bd5bf8a01c0d256,
    pql: &[112, 1, 0, 0, 3, 0, 0, 0, 0, 16, 1, 0, 2, 0],
    params: 0,
    #[cfg(test)]
    text: "query { bridge { paused } }",
};
