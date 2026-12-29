//! Ethereum evidence verified without objective state. Consumers must bind every
//! fact to their own network, trusted checkpoint and replay-protected state.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub type Result<T> = std::result::Result<T, String>;
pub type Hash = [u8; 32];
pub const PERIOD: u64 = 8192;
pub const MAX_WITNESS: usize = 196_608;
mod rpc;
pub mod wire;
/// The account of the validator that checks a [`Witness`]: the relay's
/// sub-account 255, where a deploy puts the validator. The relay requires
/// its current code hash and a network-authorized `isVerify` flag.
pub const VALIDATOR: &str = "ethrelay+255";

/// The claim shared by the transaction reader and the validator. The SDK
/// preview still uses an account here. The pinned network supplies the
/// full hash of the stored verifier code. See providers/dependencies.lock.
#[derive(
    Debug,
    Clone,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
)]
#[allow(non_snake_case)]
pub struct EvidenceClaim {
    pub verifier: Hash,
    pub rawData: Vec<u8>,
}

pub fn ensure(ok: bool, message: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into())
    }
}
pub fn bytes<const N: usize>(s: &str) -> Result<[u8; N]> {
    hex::decode(s.strip_prefix("0x").unwrap_or(s))
        .map_err(|e| e.to_string())?
        .try_into()
        .map_err(|_| format!("Expected {N} bytes"))
}
/// The `N` bytes `s` writes, when it writes them the ONE way a schedule
/// does: 2N lower-case hex digits and nothing else. A schedule's hash is
/// over binary fields (`Network::root`), with one canonical spelling at the boundary:
/// "0x07000000" and "0700000A" are not taken for "07000000" and "0700000a",
/// which would give the same fork multiple spellings.
pub fn plain<const N: usize>(s: &str) -> Result<[u8; N]> {
    ensure(
        s.len() == 2 * N && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        "Fork schedule hex form",
    )?;
    bytes(s)
}
pub fn hash(data: &[u8]) -> Hash {
    Sha256::digest(data).into()
}
pub fn keccak(data: &[u8]) -> Hash {
    <sha3::Keccak256 as sha3::Digest>::digest(data).into()
}
pub fn hex(data: impl AsRef<[u8]>) -> String {
    hex::encode(data)
}
/// A length cap on canonical evidence bytes, shared by producer and consumer.
pub const MAX_FACT: usize = 32_768;
fn committed(domain: &[u8], bytes: &[u8]) -> Hash {
    Sha256::new()
        .chain_update(domain)
        .chain_update(bytes)
        .finalize()
        .into()
}
pub fn pair(a: Hash, b: Hash) -> Hash {
    let mut d = [0; 64];
    d[..32].copy_from_slice(&a);
    d[32..].copy_from_slice(&b);
    hash(&d)
}
pub fn uint(n: u64) -> Hash {
    let mut r = [0; 32];
    r[..8].copy_from_slice(&n.to_le_bytes());
    r
}
pub fn tree(mut leaves: Vec<Hash>) -> Hash {
    leaves.resize(leaves.len().max(1).next_power_of_two(), [0; 32]);
    while leaves.len() > 1 {
        leaves = leaves.chunks_exact(2).map(|p| pair(p[0], p[1])).collect();
    }
    leaves[0]
}
pub fn branch(leaf: Hash, siblings: &[String], gindex: u64, root: Hash) -> Result<()> {
    let values = siblings
        .iter()
        .map(|s| bytes(s))
        .collect::<Result<Vec<Hash>>>()?;
    branch_hashes(leaf, values.into_iter(), gindex, root)
}
fn branch_hashes(
    mut leaf: Hash,
    siblings: impl ExactSizeIterator<Item = Hash>,
    mut gindex: u64,
    root: Hash,
) -> Result<()> {
    ensure(
        gindex > 1 && siblings.len() == (63 - gindex.leading_zeros()) as usize,
        "Merkle branch length",
    )?;
    for s in siblings {
        leaf = if gindex & 1 == 1 {
            pair(s, leaf)
        } else {
            pair(leaf, s)
        };
        gindex >>= 1;
    }
    ensure(leaf == root, "Merkle branch mismatch")
}
/// Where a fork keeps what a proof shows: the positions (generalized
/// indices) of the finalized root and of the sync committees in its beacon
/// state, and the form of the execution part of a witness
/// ([`ExecutionProof`]). Deneb's are Deneb's; Electra's serve Electra and
/// Fulu; Gloas's serve Gloas. A schedule never goes back to an earlier one.
#[repr(u8)]
#[derive(
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
)]
pub enum Layout {
    Deneb,
    Electra,
    Gloas,
}
impl Layout {
    /// `finalized_checkpoint.root` in the beacon state.
    pub fn finalized_root(self) -> u64 {
        match self {
            Self::Deneb => 105,
            Self::Electra => 169,
            Self::Gloas => 735,
        }
    }
    /// `current_sync_committee` in the beacon state.
    pub fn current_committee(self) -> u64 {
        match self {
            Self::Deneb => 54,
            Self::Electra => 86,
            Self::Gloas => 2945,
        }
    }
    /// `next_sync_committee` in the beacon state.
    pub fn next_committee(self) -> u64 {
        match self {
            Self::Deneb => 55,
            Self::Electra => 87,
            Self::Gloas => 2946,
        }
    }
}
/// `execution_payload` in a beacon block body before Gloas.
pub const EXECUTION_PAYLOAD: u64 = 25;
/// `signed_execution_payload_bid.message.parent_block_hash` in a Gloas
/// beacon block body: the hash of the execution block the beacon block
/// BUILDS ON. A Gloas body holds no payload of its own.
pub const BUILT_ON_BLOCK_HASH: u64 = 2856;
/// A fork of the schedule: from `epoch` on, a signature's domain carries
/// `version` and proofs have `layout`.
#[derive(
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    Clone,
    Debug,
    PartialEq,
    Eq,
)]
pub struct NetworkFork {
    pub epoch: u64,
    pub version: String,
    pub layout: Layout,
}
pub type Fork = NetworkFork;
impl Fork {
    /// The fork of the version `version`, written the one way a schedule
    /// writes a version (`plain`). A fork that is not read from a
    /// schedule's text is made by this and by nothing else.
    pub fn new(epoch: u64, version: [u8; 4], layout: Layout) -> Self {
        Self {
            epoch,
            version: hex(version),
            layout,
        }
    }
}
#[derive(
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    Clone,
    Debug,
    Serialize,
    Deserialize,
    PartialEq,
    Eq,
)]
pub struct Network {
    pub genesis_root: String,
    pub genesis_time: u64,
    pub forks: Vec<Fork>,
}
impl Network {
    pub fn validate(&self) -> Result<()> {
        let _: Hash = plain(&self.genesis_root)?;
        ensure(
            !self.forks.is_empty() && self.forks.len() <= 16,
            "Fork schedule limit",
        )?;
        for (i, f) in self.forks.iter().enumerate() {
            let _: [u8; 4] = plain(&f.version)?;
            ensure(
                i == 0
                    || (f.epoch > self.forks[i - 1].epoch && f.layout >= self.forks[i - 1].layout),
                "Fork schedule order",
            )?;
        }
        Ok(())
    }
    pub fn fork(&self, slot: u64) -> Result<&Fork> {
        self.forks
            .iter()
            .rev()
            .find(|f| f.epoch <= slot / 32)
            .ok_or_else(|| "Unsupported pre-Deneb fork".into())
    }
    /// This schedule with the forks still AHEAD of `slot` set to `ahead`.
    /// A fork has BEGUN at `slot` when its first slot (`epoch * 32`) is
    /// `slot` or before it: it is the fork of that slot or of an earlier
    /// one (`fork`). Every fork that has begun stays as it is, and `ahead`
    /// follows them; each fork of `ahead` begins after `slot`. So `ahead`
    /// adds a fork, changes one that has not begun, or, by leaving it out,
    /// takes one back. It cannot change a fork that has begun, the genesis
    /// root or the genesis time. The result is a schedule `validate` takes.
    ///
    /// `begun` is how many forks the caller holds to have begun. It must be
    /// this schedule's own count at `slot`. Otherwise a caller who is late
    /// by one slot would be answered as if its list had done what it
    /// meant: a list that leaves out a fork that began a moment ago takes
    /// nothing back, and one that names it at a later epoch adds a fork
    /// nobody meant.
    pub fn with_forks_ahead(&self, slot: u64, begun: usize, ahead: Vec<Fork>) -> Result<Self> {
        let epoch = slot / 32;
        let mut forks: Vec<Fork> = self
            .forks
            .iter()
            .filter(|f| f.epoch <= epoch)
            .cloned()
            .collect();
        if forks.len() != begun {
            return Err(format!(
                "Forks that have begun: {}, not {begun}",
                forks.len()
            ));
        }
        ensure(
            ahead.iter().all(|f| f.epoch > epoch),
            "A fork that has begun cannot be set",
        )?;
        forks.extend(ahead);
        let network = Self {
            genesis_root: self.genesis_root.clone(),
            genesis_time: self.genesis_time,
            forks,
        };
        network.validate()?;
        Ok(network)
    }
    pub fn root(&self) -> String {
        wire::network_root(&psio::to_pssz(
            &wire::schedule(self).expect("validated network"),
        ))
    }
    pub fn slot(&self, now: u64) -> Result<u64> {
        Ok(now
            .checked_sub(self.genesis_time)
            .ok_or("Before Ethereum genesis")?
            / 12)
    }
    pub fn signing_root(&self, header: &Beacon, signature_slot: u64) -> Result<Hash> {
        let fork = self.fork(signature_slot.saturating_sub(1))?;
        let mut version = [0; 32];
        version[..4].copy_from_slice(&bytes::<4>(&fork.version)?);
        let data = pair(version, bytes(&self.genesis_root)?);
        let mut domain = [0; 32];
        domain[..4].copy_from_slice(&[7, 0, 0, 0]);
        domain[4..].copy_from_slice(&data[..28]);
        Ok(pair(header.root()?, domain))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Beacon {
    pub slot: u64,
    pub proposer_index: u64,
    pub parent_root: String,
    pub state_root: String,
    pub body_root: String,
}
impl Beacon {
    pub fn root(&self) -> Result<Hash> {
        Ok(tree(vec![
            uint(self.slot),
            uint(self.proposer_index),
            bytes(&self.parent_root)?,
            bytes(&self.state_root)?,
            bytes(&self.body_root)?,
        ]))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Committee {
    pub pubkeys: Vec<String>,
    pub aggregate_pubkey: String,
}
impl Committee {
    pub fn root(&self) -> Result<Hash> {
        ensure(self.pubkeys.len() == 512, "Sync committee size")?;
        fn pk(s: &str) -> Result<Hash> {
            let p = bytes::<48>(s)?;
            let mut tail = [0; 32];
            tail[..16].copy_from_slice(&p[32..]);
            Ok(pair(p[..32].try_into().unwrap(), tail))
        }
        Ok(pair(
            tree(self.pubkeys.iter().map(|p| pk(p)).collect::<Result<_>>()?),
            pk(&self.aggregate_pubkey)?,
        ))
    }
}
/// The execution part of a witness BEFORE Gloas: the beacon block's own
/// execution payload header, under its body root at [`EXECUTION_PAYLOAD`].
///
/// SSZ roots of all 17 Deneb ExecutionPayloadHeader fields. Only authenticated
/// facts needed by consumers are extracted; other fields remain committed roots.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Execution {
    pub fields: Vec<String>,
    pub branch: Vec<String>,
}
/// The execution part of a witness FROM Gloas: the header (RLP, as
/// [`Witness::Header`] carries one) of the execution block the beacon
/// block builds on, whose hash is under the body root at
/// [`BUILT_ON_BLOCK_HASH`]. A Gloas light-client header proves that hash
/// and nothing more of the block, so the facts are read from the header
/// itself, which must hash to it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuiltOn {
    pub header: String,
    pub branch: Vec<String>,
}
impl BuiltOn {
    pub fn check(&self, beacon: &Beacon) -> Result<ExecutionFact> {
        let fact = execution_header(&self.header)?;
        branch(
            bytes(&fact.block_hash)?,
            &self.branch,
            BUILT_ON_BLOCK_HASH,
            bytes(&beacon.body_root)?,
        )?;
        Ok(fact)
    }
}
/// Which form a beacon header takes follows the fork of ITS slot, and the
/// other one is refused: the two are under different places of the body
/// root, and a body of one fork is not to be read by the rule of another.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(try_from = "rpc::ExecutionJson", into = "rpc::ExecutionJson")]
pub enum ExecutionProof {
    Payload(Execution),
    BuiltOn(BuiltOn),
}
impl ExecutionProof {
    /// The execution block that `beacon` commits to, where `layout` is the
    /// layout of the fork of `beacon`'s slot.
    pub fn check(&self, beacon: &Beacon, layout: Layout) -> Result<ExecutionFact> {
        match (self, layout) {
            (Self::Payload(e), Layout::Deneb | Layout::Electra) => e.check(beacon),
            (Self::BuiltOn(e), Layout::Gloas) => e.check(beacon),
            (Self::Payload(_), Layout::Gloas) => Err(
                "A Gloas slot has no execution payload header: prove the header it builds on"
                    .into(),
            ),
            (Self::BuiltOn(_), _) => {
                Err("Before Gloas the execution proof is the payload header".into())
            }
        }
    }
}
#[derive(
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    Clone,
    Debug,
    Serialize,
    Deserialize,
    PartialEq,
    Eq,
)]
pub struct ExecutionFact {
    pub block_hash: String,
    pub parent_hash: String,
    pub state_root: String,
    pub receipts_root: String,
    pub block_number: u64,
}
impl Execution {
    pub fn check(&self, beacon: &Beacon) -> Result<ExecutionFact> {
        ensure(self.fields.len() == 17, "Deneb payload field count")?;
        let fields = self
            .fields
            .iter()
            .map(|f| bytes(f))
            .collect::<Result<Vec<Hash>>>()?;
        branch(
            tree(fields.clone()),
            &self.branch,
            EXECUTION_PAYLOAD,
            bytes(&beacon.body_root)?,
        )?;
        payload_fact(|i| fields[i])
    }
}
fn payload_fact(field: impl Fn(usize) -> Hash) -> Result<ExecutionFact> {
    let number = field(6);
    ensure(
        number[8..].iter().all(|b| *b == 0),
        "SSZ block number overflow",
    )?;
    Ok(ExecutionFact {
        block_hash: hex(field(12)),
        parent_hash: hex(field(0)),
        state_root: hex(field(2)),
        receipts_root: hex(field(3)),
        block_number: u64::from_le_bytes(number[..8].try_into().unwrap()),
    })
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bootstrap {
    pub network: Network,
    pub header: Beacon,
    pub committee: Committee,
    pub committee_branch: Vec<String>,
    pub execution: ExecutionProof,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Update {
    pub network: Network,
    pub committee: Committee,
    pub attested: Beacon,
    pub finalized: Beacon,
    pub finality_branch: Vec<String>,
    pub signature_slot: u64,
    pub bits: String,
    pub signature: String,
    pub next: Option<Committee>,
    pub next_branch: Vec<String>,
    pub execution: ExecutionProof,
}
#[derive(
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    Clone,
    Debug,
    Serialize,
    Deserialize,
    PartialEq,
    Eq,
)]
pub struct BootstrapFact {
    pub network: String,
    pub beacon: String,
    pub slot: u64,
    pub committee: String,
    pub execution: ExecutionFact,
}
#[derive(
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    Clone,
    Debug,
    Serialize,
    Deserialize,
    PartialEq,
    Eq,
)]
pub struct UpdateFact {
    pub network: String,
    pub committee: String,
    pub attested_slot: u64,
    pub signature_slot: u64,
    pub finalized_slot: u64,
    pub finalized_root: String,
    pub next_committee: Option<String>,
    pub execution: ExecutionFact,
}
impl Bootstrap {
    pub fn check(&self) -> Result<BootstrapFact> {
        match Witness::Bootstrap(self.clone()).check()? {
            Fact::Bootstrap(f) => Ok(f),
            _ => unreachable!(),
        }
    }
}
impl Update {
    pub fn check(&self) -> Result<UpdateFact> {
        match Witness::Update(self.clone()).check()? {
            Fact::Update(f) => Ok(f),
            _ => unreachable!(),
        }
    }
}
#[derive(
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    Clone,
    Debug,
    PartialEq,
    Eq,
)]
pub enum Fact {
    Bootstrap(BootstrapFact),
    Update(UpdateFact),
    Header(ExecutionFact),
    Receipt(ReceiptFact),
    Account(AccountFact),
}
impl Fact {
    pub fn commitment(&self) -> Hash {
        let encoded = psio::to_pssz(self);
        assert!(encoded.len() <= MAX_FACT, "Ethereum fact size limit");
        committed(b"psibase.ethereum.evidence.v2\0", &encoded)
    }
}
mod execution;
pub use execution::*;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "witness", deny_unknown_fields)]
pub enum Witness {
    Bootstrap(Bootstrap),
    Update(Update),
    Header(String),
    Receipt(ReceiptProof),
    Account(AccountProof),
}
impl Witness {
    /// The owned model is for evidence producers. Validate its actual wire
    /// encoding using the same path as the verifier.
    pub fn check(&self) -> Result<Fact> {
        wire::verify(&self.proof()?)
    }
}
