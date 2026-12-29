//! Hex spelling belongs to the external Ethereum file/RPC adapter only.
//! The PSSZ derives see ordinary binary fields. Fixed values decode
//! straight into the destination array, with a single canonical spelling.
use super::*;
use serde::{de::Error as _, Deserializer, Serializer};

mod fixed {
    use super::*;
    pub fn serialize<S: Serializer, const N: usize>(
        v: &[u8; N],
        s: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&hex(v))
    }
    pub fn deserialize<'de, D: Deserializer<'de>, const N: usize>(
        d: D,
    ) -> std::result::Result<[u8; N], D::Error> {
        plain(&String::deserialize(d)?).map_err(D::Error::custom)
    }
}
mod optional {
    use super::*;
    pub fn serialize<S: Serializer>(
        v: &Option<Hash>,
        s: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        v.as_ref().map(hex).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> std::result::Result<Option<Hash>, D::Error> {
        Option::<String>::deserialize(d)?
            .as_deref()
            .map(plain)
            .transpose()
            .map_err(D::Error::custom)
    }
}
mod payload {
    use super::*;
    pub fn serialize<S: Serializer>(v: &[u8], s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&hex(v))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Vec<u8>, D::Error> {
        let v = String::deserialize(d)?;
        if v.len() > 16384 {
            return Err(D::Error::custom("Receipt log data limit"));
        }
        hex::decode(v).map_err(D::Error::custom)
    }
}
mod topics {
    use super::*;
    pub fn serialize<S: Serializer>(v: &[Hash], s: S) -> std::result::Result<S::Ok, S::Error> {
        s.collect_seq(v.iter().map(hex))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> std::result::Result<Vec<Hash>, D::Error> {
        let v = Vec::<String>::deserialize(d)?;
        if v.len() > 4 {
            return Err(D::Error::custom("Receipt topic limit"));
        }
        v.iter()
            .map(|s| plain(s).map_err(D::Error::custom))
            .collect()
    }
}

macro_rules! external {
    ($model:ty, $adapter:ident) => {
        impl Serialize for $model {
            fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
                $adapter::serialize(self, s)
            }
        }
        impl<'de> Deserialize<'de> for $model {
            fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
                $adapter::deserialize(d)
            }
        }
    };
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Network", deny_unknown_fields)]
struct ExternalNetwork {
    #[serde(with = "fixed")]
    genesis_root: Hash,
    genesis_time: u64,
    forks: Vec<Fork>,
}
external!(Network, ExternalNetwork);

#[derive(Serialize, Deserialize)]
#[serde(remote = "ExecutionFact", deny_unknown_fields)]
struct ExternalExecutionFact {
    #[serde(with = "fixed")]
    block_hash: Hash,
    #[serde(with = "fixed")]
    parent_hash: Hash,
    #[serde(with = "fixed")]
    state_root: Hash,
    #[serde(with = "fixed")]
    receipts_root: Hash,
    block_number: u64,
}
external!(ExecutionFact, ExternalExecutionFact);

#[derive(Serialize, Deserialize)]
#[serde(remote = "BootstrapFact", deny_unknown_fields)]
struct ExternalBootstrapFact {
    #[serde(with = "fixed")]
    network: Hash,
    #[serde(with = "fixed")]
    beacon: Hash,
    slot: u64,
    #[serde(with = "fixed")]
    committee: Hash,
    execution: ExecutionFact,
}
external!(BootstrapFact, ExternalBootstrapFact);

#[derive(Serialize, Deserialize)]
#[serde(remote = "UpdateFact", deny_unknown_fields)]
struct ExternalUpdateFact {
    #[serde(with = "fixed")]
    network: Hash,
    #[serde(with = "fixed")]
    committee: Hash,
    attested_slot: u64,
    signature_slot: u64,
    finalized_slot: u64,
    #[serde(with = "fixed")]
    finalized_root: Hash,
    #[serde(with = "optional")]
    next_committee: Option<Hash>,
    execution: ExecutionFact,
}
external!(UpdateFact, ExternalUpdateFact);

#[derive(Serialize, Deserialize)]
#[serde(remote = "ReceiptFact", deny_unknown_fields)]
struct ExternalReceiptFact {
    #[serde(with = "fixed")]
    receipts_root: Hash,
    transaction_index: u64,
    log_index: u32,
    #[serde(with = "fixed")]
    address: [u8; 20],
    #[serde(with = "topics")]
    topics: Vec<Hash>,
    #[serde(with = "payload")]
    data: Vec<u8>,
}
external!(ReceiptFact, ExternalReceiptFact);

#[derive(Serialize, Deserialize)]
#[serde(remote = "AccountFact", deny_unknown_fields)]
struct ExternalAccountFact {
    #[serde(with = "fixed")]
    state_root: Hash,
    #[serde(with = "fixed")]
    address: [u8; 20],
    nonce: u64,
    #[serde(with = "fixed")]
    balance: Hash,
    #[serde(with = "fixed")]
    storage_root: Hash,
    #[serde(with = "fixed")]
    code_hash: Hash,
}
external!(AccountFact, ExternalAccountFact);
