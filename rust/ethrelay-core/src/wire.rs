//! The validator's witness schema. Ethereum RPC spelling ends at the
//! producer. Hashes, keys, signatures, RLP and trie nodes travel as bytes.
//! Only a strictly validated view is used by the proof checker.
use super::*;
use psio::pssz_view::PsszView as View;
use psio::{PsszPack, PsszUnpack, PsszView};

#[derive(PsszPack, PsszUnpack, PsszView)]
pub enum Proof {
    Bootstrap(Initial),
    Update(Finality),
    Header(Vec<u8>),
    Receipt(Log),
    Account(State),
}
#[derive(PsszPack, PsszUnpack, PsszView)]
pub struct Block {
    slot: u64,
    proposer: u64,
    parent: Hash,
    state: Hash,
    body: Hash,
}
#[derive(PsszPack, PsszUnpack, PsszView)]
pub struct Members {
    keys: Vec<[u8; 48]>,
    aggregate: [u8; 48],
}
#[derive(PsszPack, PsszUnpack, PsszView)]
pub enum Payload {
    Fields(Vec<Hash>),
    Header(Vec<u8>),
}
#[derive(PsszPack, PsszUnpack, PsszView)]
pub struct Body {
    payload: Payload,
    branch: Vec<Hash>,
}
#[derive(PsszPack, PsszUnpack, PsszView)]
pub struct Initial {
    network: Network,
    header: Block,
    committee: Members,
    committee_branch: Vec<Hash>,
    execution: Body,
}
#[derive(PsszPack, PsszUnpack, PsszView)]
pub struct Finality {
    network: Network,
    committee: Members,
    attested: Block,
    finalized: Block,
    finality_branch: Vec<Hash>,
    signature_slot: u64,
    bits: [u8; 64],
    signature: [u8; 96],
    next: Option<Members>,
    next_branch: Vec<Hash>,
    execution: Body,
}
#[derive(PsszPack, PsszUnpack, PsszView)]
pub struct Log {
    pub root: Hash,
    pub transaction: u64,
    pub log: u32,
    pub nodes: Vec<Vec<u8>>,
}
#[derive(PsszPack, PsszUnpack, PsszView)]
pub struct State {
    root: Hash,
    address: [u8; 20],
    nodes: Vec<Vec<u8>>,
}

fn raw(s: &str, limit: usize) -> Result<Vec<u8>> {
    ensure(s.len() <= limit, "Ethereum binary field limit")?;
    hex::decode(s.strip_prefix("0x").unwrap_or(s)).map_err(|e| e.to_string())
}
fn hashes(values: &[String]) -> Result<Vec<Hash>> {
    values.iter().map(|v| bytes(v)).collect()
}
fn nodes(values: &[String]) -> Result<Vec<Vec<u8>>> {
    ensure(values.len() <= 64, "Trie proof node limit")?;
    values.iter().map(|v| raw(v, 65536)).collect()
}
fn schedule(n: &Network) -> Result<Network> {
    n.validate()?;
    Ok(n.clone())
}
fn block(b: &Beacon) -> Result<Block> {
    Ok(Block {
        slot: b.slot,
        proposer: b.proposer_index,
        parent: bytes(&b.parent_root)?,
        state: bytes(&b.state_root)?,
        body: bytes(&b.body_root)?,
    })
}
fn members(c: &Committee) -> Result<Members> {
    ensure(c.pubkeys.len() == 512, "Sync committee size")?;
    Ok(Members {
        keys: c.pubkeys.iter().map(|k| bytes(k)).collect::<Result<_>>()?,
        aggregate: bytes(&c.aggregate_pubkey)?,
    })
}
fn body(e: &ExecutionProof) -> Result<Body> {
    Ok(match e {
        ExecutionProof::Payload(p) => Body {
            payload: Payload::Fields(hashes(&p.fields)?),
            branch: hashes(&p.branch)?,
        },
        ExecutionProof::BuiltOn(p) => Body {
            payload: Payload::Header(raw(&p.header, 4096)?),
            branch: hashes(&p.branch)?,
        },
    })
}
impl Witness {
    /// Encode the Ethereum witness into the validator's canonical wire format.
    pub fn proof(&self) -> Result<Vec<u8>> {
        let proof = match self {
            Witness::Bootstrap(w) => Proof::Bootstrap(Initial {
                network: schedule(&w.network)?,
                header: block(&w.header)?,
                committee: members(&w.committee)?,
                committee_branch: hashes(&w.committee_branch)?,
                execution: body(&w.execution)?,
            }),
            Witness::Update(w) => Proof::Update(Finality {
                network: schedule(&w.network)?,
                committee: members(&w.committee)?,
                attested: block(&w.attested)?,
                finalized: block(&w.finalized)?,
                finality_branch: hashes(&w.finality_branch)?,
                signature_slot: w.signature_slot,
                bits: bytes(&w.bits)?,
                signature: bytes(&w.signature)?,
                next: w.next.as_ref().map(members).transpose()?,
                next_branch: hashes(&w.next_branch)?,
                execution: body(&w.execution)?,
            }),
            Witness::Header(h) => Proof::Header(raw(h, 4096)?),
            Witness::Receipt(w) => Proof::Receipt(Log {
                root: bytes(&w.receipts_root)?,
                transaction: w.transaction_index,
                log: w.log_index,
                nodes: nodes(&w.nodes)?,
            }),
            Witness::Account(w) => Proof::Account(State {
                root: bytes(&w.state_root)?,
                address: bytes(&w.address)?,
                nodes: nodes(&w.nodes)?,
            }),
        };
        let encoded = psio::to_pssz(&proof);
        ensure(encoded.len() <= MAX_WITNESS, "Ethereum witness size limit")?;
        Ok(encoded)
    }
}

fn checked(bytes: &[u8]) -> Result<View<'_, Proof>> {
    ensure(bytes.len() <= MAX_WITNESS, "Ethereum witness size limit")?;
    View::new_strict(bytes).map_err(|_| "Invalid Ethereum witness".into())
}
/// Check shape and correspondence before handing the proof to the host.
/// Signature and proof verification still belong to the validator.
pub fn matches_fact(f: &Fact, bytes: &[u8]) -> Result<bool> {
    let w = checked(bytes)?;
    Ok(match f {
        Fact::Bootstrap(_) => w.as_Bootstrap().is_some(),
        Fact::Update(_) => w.as_Update().is_some(),
        Fact::Header(_) => w.as_Header().is_some(),
        Fact::Receipt(_) => w.as_Receipt().is_some(),
        Fact::Account(_) => w.as_Account().is_some(),
    })
}
fn fixed<const N: usize>(v: View<[u8; N]>) -> [u8; N] {
    v.bytes().try_into().expect("validated fixed-width bytes")
}
fn layout(f: View<NetworkFork>) -> Result<Layout> {
    match f.layout().raw_value() {
        0 => Ok(Layout::Deneb),
        1 => Ok(Layout::Electra),
        2 => Ok(Layout::Gloas),
        _ => Err("Unknown Ethereum fork layout".into()),
    }
}
fn validate(n: View<Network>) -> Result<()> {
    let forks = n.forks();
    ensure(
        !forks.is_empty() && forks.len() <= 16,
        "Fork schedule limit",
    )?;
    let mut last = None;
    for f in forks.iter() {
        let pair = (f.epoch().get(), layout(f)?);
        if let Some((epoch, l)) = last {
            ensure(pair.0 > epoch && pair.1 >= l, "Fork schedule order")?;
        }
        last = Some(pair);
    }
    Ok(())
}
fn fork(n: View<Network>, slot: u64) -> Result<View<NetworkFork>> {
    n.forks()
        .iter()
        .filter(|f| f.epoch().get() <= slot / 32)
        .last()
        .ok_or_else(|| "Unsupported pre-Deneb fork".into())
}
pub(super) fn network_root(data: &[u8]) -> Hash {
    committed(b"psibase.ethereum.network.v2\0", data)
}
/// The verifier processes 5, 17 or 512 leaves. Walking borrowed fields
/// needs only one unfinished subtree per height, including zero padding.
fn subtree(leaves: impl ExactSizeIterator<Item = Hash>) -> Hash {
    let count = leaves.len();
    assert!((1..=512).contains(&count));
    let width = count.next_power_of_two();
    let mut levels = [[0; 32]; 10];
    for (index, mut root) in leaves
        .chain(std::iter::repeat([0; 32]))
        .take(width)
        .enumerate()
    {
        let height = index.trailing_ones() as usize;
        for left in &levels[..height] {
            root = pair(*left, root);
        }
        levels[height] = root;
    }
    levels[width.trailing_zeros() as usize]
}
fn block_root(b: View<Block>) -> Hash {
    subtree(
        [
            uint(b.slot().get()),
            uint(b.proposer().get()),
            fixed(b.parent()),
            fixed(b.state()),
            fixed(b.body()),
        ]
        .into_iter(),
    )
}
fn signature_root(n: View<Network>, header: View<Block>, slot: u64) -> Result<Hash> {
    let mut version = [0; 32];
    version[..4].copy_from_slice(fork(n, slot.saturating_sub(1))?.version().bytes());
    let data = pair(version, fixed(n.genesis_root()));
    let mut domain = [0; 32];
    domain[0] = 7;
    domain[4..].copy_from_slice(&data[..28]);
    Ok(pair(block_root(header), domain))
}
fn committee(c: View<Members>) -> Result<Hash> {
    ensure(c.keys().len() == 512, "Sync committee size")?;
    let leaf = |key: View<[u8; 48]>| {
        let mut padded = [0; 64];
        padded[..48].copy_from_slice(key.bytes());
        hash(&padded)
    };
    Ok(pair(
        subtree(c.keys().iter().map(leaf)),
        leaf(c.aggregate()),
    ))
}
fn path(leaf: Hash, siblings: View<Vec<Hash>>, gindex: u64, root: Hash) -> Result<()> {
    branch_hashes(leaf, siblings.iter().map(fixed), gindex, root)
}
fn execution(body: View<Body>, header: View<Block>, layout: Layout) -> Result<ExecutionFact> {
    let root = fixed(header.body());
    if layout == Layout::Gloas {
        let rlp = body
            .payload()
            .as_Header()
            .ok_or("A Gloas slot has no execution payload header: prove the header it builds on")?;
        let result = execution::header_bytes(rlp.bytes())?;
        path(result.block_hash, body.branch(), BUILT_ON_BLOCK_HASH, root)?;
        Ok(result)
    } else {
        let fields = body
            .payload()
            .as_Fields()
            .ok_or("Before Gloas the execution proof is the payload header")?;
        ensure(fields.len() == 17, "Deneb payload field count")?;
        path(
            subtree(fields.iter().map(fixed)),
            body.branch(),
            EXECUTION_PAYLOAD,
            root,
        )?;
        payload_fact(|i| fixed(fields.get(i)))
    }
}

fn initial(w: View<Initial>) -> Result<BootstrapFact> {
    let n = w.network();
    validate(n)?;
    let h = w.header();
    let slot = h.slot().get();
    let rule = layout(fork(n, slot)?)?;
    let root = committee(w.committee())?;
    path(
        root,
        w.committee_branch(),
        rule.current_committee(),
        fixed(h.state()),
    )?;
    Ok(BootstrapFact {
        network: network_root(n.bytes()),
        beacon: block_root(h),
        slot,
        committee: root,
        execution: execution(w.execution(), h, rule)?,
    })
}

fn finality(w: View<Finality>) -> Result<UpdateFact> {
    use blst::{min_pk::*, BLST_ERROR};
    let n = w.network();
    validate(n)?;
    let attested = w.attested();
    let finalized = w.finalized();
    let signature_slot = w.signature_slot().get();
    let attested_slot = attested.slot().get();
    let finalized_slot = finalized.slot().get();
    ensure(
        signature_slot > attested_slot && attested_slot >= finalized_slot && finalized_slot > 0,
        "Update slot order",
    )?;
    // State branches use the attested fork, the body uses the finalized
    // fork, and the signature domain uses the slot before the signature.
    let state = layout(fork(n, attested_slot)?)?;
    let payload = layout(fork(n, finalized_slot)?)?;
    let current = committee(w.committee())?;
    let bits = w.bits().bytes();
    ensure(
        bits.iter().map(|b| b.count_ones()).sum::<u32>() >= 342,
        "Sync committee lacks supermajority",
    )?;
    let finalized_root = block_root(finalized);
    path(
        finalized_root,
        w.finality_branch(),
        state.finalized_root(),
        fixed(attested.state()),
    )?;
    let next = if let Some(members) = w.next().get() {
        let root = committee(members)?;
        path(
            root,
            w.next_branch(),
            state.next_committee(),
            fixed(attested.state()),
        )?;
        Some(root)
    } else {
        ensure(
            w.next_branch().is_empty(),
            "Unexpected next committee branch",
        )?;
        None
    };
    // Each selected key is validated and added immediately. Keep neither a
    // second committee nor a list of decoded points in the proof heap.
    let mut sum: Option<AggregatePublicKey> = None;
    for (i, k) in w.committee().keys().iter().enumerate() {
        if bits[i / 8] & (1 << (i % 8)) != 0 {
            let key = PublicKey::key_validate(k.bytes())
                .map_err(|e| format!("Invalid BLS key: {e:?}"))?;
            if let Some(acc) = sum.as_mut() {
                acc.add_public_key(&key, false)
                    .map_err(|e| format!("BLS aggregate public key: {e:?}"))?;
            } else {
                sum = Some(AggregatePublicKey::from_public_key(&key));
            }
        }
    }
    let sig = Signature::sig_validate(w.signature().bytes(), true)
        .map_err(|e| format!("Invalid BLS signature: {e:?}"))?;
    let aggregate = sum.ok_or("Missing committee keys")?.to_public_key();
    let public_affine: &blst::blst_p1_affine = (&aggregate).into();
    let signature_affine: &blst::blst_p2_affine = (&sig).into();
    // Use blst's synchronous pairing API. The proof VM has no thread scheduler.
    let mut pairing = blst::Pairing::new(true, b"BLS_SIG_BLS12381G2_XMD:SHA-256_SSWU_RO_POP_");
    ensure(
        pairing.aggregate(
            public_affine,
            true,
            signature_affine,
            true,
            &signature_root(n, attested, signature_slot)?,
            &[],
        ) == BLST_ERROR::BLST_SUCCESS,
        "Invalid Ethereum BLS signature",
    )?;
    pairing.commit();
    ensure(pairing.finalverify(None), "Invalid Ethereum BLS signature")?;
    Ok(UpdateFact {
        network: network_root(n.bytes()),
        committee: current,
        attested_slot,
        signature_slot,
        finalized_slot,
        finalized_root,
        next_committee: next,
        execution: execution(w.execution(), finalized, payload)?,
    })
}

/// The host has copied the action envelope into Wasm. No second
/// deserialization of the proof or allocation per proof field occurs.
pub fn verify(bytes: &[u8]) -> Result<Fact> {
    let w = checked(bytes)?;
    if let Some(v) = w.as_Bootstrap() {
        Ok(Fact::Bootstrap(initial(v)?))
    } else if let Some(v) = w.as_Update() {
        Ok(Fact::Update(finality(v)?))
    } else if let Some(v) = w.as_Header() {
        Ok(Fact::Header(execution::header_bytes(v.bytes())?))
    } else if let Some(v) = w.as_Receipt() {
        Ok(Fact::Receipt(execution::receipt_bytes(
            fixed(v.root()),
            v.transaction().get(),
            v.log().get(),
            v.nodes().iter().map(|x| x.bytes()),
        )?))
    } else if let Some(v) = w.as_Account() {
        Ok(Fact::Account(execution::account(
            fixed(v.root()),
            fixed(v.address()),
            v.nodes().iter().map(|x| x.bytes()),
        )?))
    } else {
        Err("Unknown Ethereum evidence kind".into())
    }
}
