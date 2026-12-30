//! A PERSON'S OWN PROOF of their deposit: what it is made of, and every
//! check that is made on this device before any of it is offered.
//!
//! NOTHING HERE ASKS ANYBODY. `own` asks (an Ethereum node, a beacon node,
//! the bridge's query service) and hands the answers over; what is made
//! here is the steps `prove` publishes, each a fact and its witness in the
//! relay's own form.
//!
//! WHO IS BELIEVED: NOBODY THAT IS ASKED. An Ethereum node and a beacon
//! node are strangers, so:
//! - a transaction's receipt is a deposit only by the bridge's own rule
//!   for the vault's `Deposit` event (`ethbridge_core::deposit`): the
//!   vault's address, the event's one topic, its four words;
//! - a block's header is encoded here from the node's answer and HASHED,
//!   and is the block's only if that hash is the one its child's header
//!   names as its parent (or the one the beacon chain's finality proves);
//!   the node's own `hash` member is never read;
//! - a block's receipts are the block's only if the trie built of them
//!   here (`trie`) has the root that block's header names;
//! - a beacon node's finality update is taken only with every branch of
//!   it checked, signed by a committee whose root is the one THE RELAY
//!   holds for that period, on the network the relay follows.
//!
//! WHAT IS NOT CHECKED HERE: THE COMMITTEE'S SIGNATURE (BLS, which is not
//! linked into the plugin). It is checked on the chain, by the relay's
//! validator (`ethrelay+255`), before the transaction that carries it
//! runs. So [`update_fact`] is `ethrelay_core::Witness::check` LESS THE
//! SIGNATURE: that function itself exists only with the validator's `bls`
//! feature, which this crate's tests turn on to hold the two together
//! (`tests/evidence.rs`).
use crate::{logic, trie};
use std::rc::Rc;
use ethrelay_core::{wire, Hash};
pub type Step = Rc<logic::Proof>;
use ethrelay_core::{
    branch, bytes, ensure, header_bytes, hex, keccak, Committee, ExecutionFact, Fact, Network,
    ReceiptFact, Update, UpdateFact, Witness, PERIOD,
};
use serde_json::Value;

/// How the relayer makes a witness of what a beacon node and an execution
/// node answer: THE RELAYER'S OWN FILE, read in here, so that a person's
/// proof and a relayer's are made by one rule. (It asks nobody either.)
#[allow(dead_code)]
mod witness;

/// What is said when something cannot be used: words for a person.
pub type Said<T> = std::result::Result<T, String>;

/// The most headers one proof walks back from a block the relay holds, or
/// that finality proves, to the deposit's block (what `prove` takes at
/// once, less the update and the receipt: `api::MAX_STEPS`).
pub const MAX_HEADERS: u64 = 128;
/// The most sync-committee periods a beacon node's newest finality may be
/// after the relay's: a relay's window of trust is seven periods at most
/// (its own rule), and one that has not expired is within it of now. It
/// is also the bound on the updates one read asks a beacon node for.
pub const MAX_PERIODS: u64 = 7;

// ---------------------------------------------------------------------------
// A WITNESS, CHECKED
// ---------------------------------------------------------------------------

/// What `ethrelay_core::Update::check` checks of a finality update, LESS
/// THE COMMITTEE'S SIGNATURE: the network's schedule, the order of the
/// three slots, that two thirds of the committee are said to have signed,
/// the branch that makes the finalized header part of the attested state,
/// the next committee's branch, the form of every key and of the
/// signature, and the execution block under the finalized header. Answers
/// the fact the validator would.
pub fn update_fact(update: &Update) -> Said<UpdateFact> {
    update.network.validate()?;
    ensure(
        update.signature_slot > update.attested.slot
            && update.attested.slot >= update.finalized.slot
            && update.finalized.slot > 0,
        "Update slot order",
    )?;
    // (Each of the three slots is read by the fork of its own, as the
    // validator reads it.)
    let attested = update.network.fork(update.attested.slot)?.layout;
    let finalized = update.network.fork(update.finalized.slot)?.layout;
    update
        .network
        .fork(update.signature_slot.saturating_sub(1))?;
    let committee = update.committee.root()?;
    let bits = bytes::<64>(&update.bits)?;
    let count = bits.iter().map(|b| b.count_ones()).sum::<u32>();
    ensure(count >= 342, "Sync committee lacks supermajority")?;
    branch(
        update.finalized.root()?,
        &update.finality_branch,
        attested.finalized_root(),
        bytes(&update.attested.state_root)?,
    )?;
    let next = match &update.next {
        Some(next) => {
            let root = next.root()?;
            branch(
                root,
                &update.next_branch,
                attested.next_committee(),
                bytes(&update.attested.state_root)?,
            )?;
            Some(root)
        }
        None => {
            ensure(
                update.next_branch.is_empty(),
                "Unexpected next committee branch",
            )?;
            None
        }
    };
    let _: [u8; 96] = bytes(&update.signature)?;
    Ok(UpdateFact {
        network: update.network.root(),
        committee,
        attested_slot: update.attested.slot,
        signature_slot: update.signature_slot,
        finalized_slot: update.finalized.slot,
        finalized_root: update.finalized.root()?,
        next_committee: next,
        execution: update.execution.check(&update.finalized, finalized)?,
    })
}

/// The four RPC inputs are converted to structured values at their boundary.
/// Cache only the final bytes, which are also used to size the transaction.
fn step(fact: Fact, proof: Vec<u8>, block: Option<Hash>, child: Option<Hash>) -> Said<Step> {
    logic::packed_step(fact, proof, block, None, child, None)
        .map(Rc::new)
        .map_err(|e| e.text().to_string())
}

// ---------------------------------------------------------------------------
// WHAT THE RELAY HOLDS
// ---------------------------------------------------------------------------

/// What the relay holds that a finality update must agree with: read from
/// the chain, never from a beacon node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relay {
    /// The Ethereum network it follows, as it was set up with it.
    pub network: Network,
    /// The sync-committee period it is in.
    pub period: u64,
    /// The root of that period's committee, and of the next one's where
    /// the relay has been shown it.
    pub current: Hash,
    pub next: Option<Hash>,
    /// The finalized beacon block it holds: its slot and its root.
    pub slot: u64,
    pub root: Hash,
}

impl Relay {
    /// WHAT THE RELAY'S `update` WOULD DO with this fact, by the relay's
    /// own rules (apps/eth-relay/service: the network, whose committee
    /// signed, no finality before what is held, no period skipped): the
    /// relay as it would then be. `Err`: the relay would refuse it, or
    /// stop over it, said before a transaction is spent on finding out.
    /// (The chain is the judge all the same: this only saves the asking.)
    pub fn after(&self, fact: &UpdateFact) -> Said<Relay> {
        if fact.network != self.network.root() {
            return Err("it is of another Ethereum network than the relay follows".to_string());
        }
        let signed = fact.signature_slot / PERIOD;
        let expected = match signed {
            period if period == self.period => Some(&self.current),
            period if period == self.period + 1 => self.next.as_ref(),
            _ => None,
        };
        if expected != Some(&fact.committee) {
            return Err(match (signed == self.period || signed == self.period + 1, expected) {
                (true, Some(_)) => "it is signed by another committee than the relay holds for that period: the beacon node is of another network, or does not tell the truth".to_string(),
                _ => format!("it is signed in period {signed}, and the relay, in period {}, holds no committee for it", self.period),
            });
        }
        let (finalized, attested) = (fact.finalized_slot / PERIOD, fact.attested_slot / PERIOD);
        if fact.finalized_slot < self.slot || finalized > self.period + 1 {
            return Err(
                "its finalized block is before the one the relay holds, or a period beyond it"
                    .to_string(),
            );
        }
        if fact.finalized_slot == self.slot && fact.finalized_root != self.root {
            return Err("it names another finalized block for the slot the relay holds: publishing it would stop the relay".to_string());
        }
        let mut now = self.clone();
        if attested == now.period {
            match (&now.next, &fact.next_committee) {
                (Some(held), Some(said)) if held != said => {
                    return Err("it names another next committee than the relay holds: publishing it would stop the relay".to_string())
                }
                (None, Some(said)) => now.next = Some(*said),
                _ => {}
            }
        }
        if finalized == now.period + 1 {
            now.current = now
                .next
                .take()
                .ok_or("the relay does not hold the next committee yet")?;
            now.period = finalized;
            if attested == finalized {
                now.next = fact.next_committee;
            }
        }
        now.slot = fact.finalized_slot;
        now.root = fact.finalized_root;
        Ok(now)
    }
}

// ---------------------------------------------------------------------------
// WHAT A BEACON NODE ANSWERS
// ---------------------------------------------------------------------------

fn worded<T>(made: anyhow::Result<T>) -> Said<T> {
    made.map_err(|e| format!("{e:#}"))
}

/// A light-client answer's `data`.
pub fn data(answer: &Value) -> Said<&Value> {
    worded(witness::data(answer))
}

/// The slot an update was signed at.
pub fn signature_slot(data: &Value) -> Said<u64> {
    worded(witness::signature_slot(data))
}

/// The committee an update names as the next one (`next_sync_committee`).
pub fn next_committee(data: &Value) -> Said<Committee> {
    let named = data
        .get("next_sync_committee")
        .ok_or("the beacon node's update names no next committee")?;
    let keys = named
        .get("pubkeys")
        .and_then(Value::as_array)
        .ok_or("the next committee has no keys")?;
    let plain = |value: &Value| -> Said<String> {
        let text = value.as_str().ok_or("a committee's key is not a text")?;
        Ok(text.strip_prefix("0x").unwrap_or(text).to_ascii_lowercase())
    };
    Ok(Committee {
        pubkeys: keys.iter().map(plain).collect::<Said<_>>()?,
        aggregate_pubkey: plain(
            named
                .get("aggregate_pubkey")
                .ok_or("the next committee has no aggregate key")?,
        )?,
    })
}

/// The hash (`0x` and 64 hex digits) of the execution block an update's
/// finalized header builds on, where the witness must carry that block's
/// header from an execution node: from Gloas, by the relay's schedule.
/// None before it: the update holds all the witness needs.
pub fn built_on(network: &Network, data: &Value) -> Said<Option<String>> {
    worded(witness::update_header(data).and_then(|header| witness::built_on(network, header)))
}

/// The witness of a beacon node's finality update (or one of its period
/// updates), signed by `signing`, the committee of the signature's
/// period; `block`: the execution block [`built_on`] named, as an
/// execution node answered it. Checked ([`update_fact`]): `Err` where any
/// of it does not hold.
pub fn update(
    network: &Network,
    signing: &Committee,
    data: &Value,
    block: Option<&Value>,
) -> Said<(Update, UpdateFact)> {
    let Witness::Update(update) = worded(witness::update(network, signing, data, block))? else {
        return Err("no finality update was made".to_string());
    };
    let fact = update_fact(&update)?;
    Ok((update, fact))
}

// ---------------------------------------------------------------------------
// WHAT AN ETHEREUM NODE ANSWERS
// ---------------------------------------------------------------------------

/// A block's header as an Ethereum node answered it (`eth_getBlockByNumber`
/// or `ByHash`: its `result`), ONLY IF IT IS THE BLOCK `hash` NAMES: the
/// header is encoded here and hashed, and the node's own `hash` member is
/// not read. Keep the encoded RLP bytes for the witness.
pub fn header(block: &Value, hash: &Hash) -> Said<(Vec<u8>, ExecutionFact)> {
    let encoded = worded(witness::header_rlp(block))?;
    let fact = header_bytes(&encoded)?;
    if &fact.block_hash != hash {
        return Err(format!(
            "the header the Ethereum node answered for block {} does not hash to {}: it is another block, or altered",
            fact.block_number, hex(hash)
        ));
    }
    Ok((encoded, fact))
}

fn quantity(value: &Value, name: &str) -> Said<Vec<u8>> {
    let bytes = value
        .get(name)
        .and_then(crate::evm::quantity)
        .ok_or_else(|| format!("a receipt's `{name}` is not a number"))?;
    Ok(crate::evm::minimal(&bytes).to_vec())
}

fn raw(value: &Value, name: &str, length: Option<usize>) -> Said<Vec<u8>> {
    value
        .get(name)
        .and_then(crate::evm::data)
        .filter(|bytes| length.is_none_or(|length| bytes.len() == length))
        .ok_or_else(|| format!("a receipt's `{name}` cannot be read"))
}

/// A log as a receipt holds it: its emitter, its topics, its data.
fn log_item(log: &Value) -> Said<Vec<u8>> {
    let topics = log
        .get("topics")
        .and_then(Value::as_array)
        .ok_or("a log has no topics")?
        .iter()
        .map(|topic| {
            crate::evm::data(topic)
                .filter(|bytes| bytes.len() == 32)
                .map(|bytes| trie::rlp_bytes(&bytes))
                .ok_or_else(|| "a log's topic is not 32 bytes".to_string())
        })
        .collect::<Said<Vec<_>>>()?;
    Ok(trie::rlp_list(&[
        trie::rlp_bytes(&raw(log, "address", Some(20))?),
        trie::rlp_list(&topics),
        trie::rlp_bytes(&raw(log, "data", None)?),
    ]))
}

/// A receipt as a block's receipts trie holds it, from what an Ethereum
/// node answered (`eth_getTransactionReceipt`): its status, the gas used
/// up to it, its bloom filter and its logs, after its type's byte where it
/// has a type. (A receipt from before Ethereum's receipts had a status is
/// not one this bridge proves.)
pub fn receipt_item(receipt: &Value) -> Said<Vec<u8>> {
    let kind = match receipt.get("type") {
        None | Some(Value::Null) => 0,
        Some(kind) => crate::evm::quantity_small(kind)
            .filter(|kind| *kind < 0x80)
            .ok_or("a receipt's type cannot be read")?,
    };
    let logs = receipt
        .get("logs")
        .and_then(Value::as_array)
        .ok_or("a receipt has no logs")?
        .iter()
        .map(log_item)
        .collect::<Said<Vec<_>>>()?;
    let mut item = match kind {
        0 => vec![],
        kind => vec![kind as u8],
    };
    item.extend_from_slice(&trie::rlp_list(&[
        trie::rlp_bytes(&quantity(receipt, "status")?),
        trie::rlp_bytes(&quantity(receipt, "cumulativeGasUsed")?),
        trie::rlp_bytes(&raw(receipt, "logsBloom", Some(256))?),
        trie::rlp_list(&logs),
    ]));
    Ok(item)
}

/// A deposit into the vault, as a receipt's log says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deposit {
    /// Which of the receipt's logs: its place among them.
    pub log: u32,
    /// The vault's number of the deposit.
    pub id: u64,
    /// The number of the account it is for.
    pub owner: u64,
    /// The coin's contract; all zeros: ETH.
    pub coin: [u8; 20],
    /// How much, in the coin's units here.
    pub units: u64,
}

/// What log `index` of a receipt says, as the relay's fact has it. The
/// receipt's root is its block's, as the node said it: nothing is proven
/// yet.
fn log_fact(receipt: &Value, index: usize) -> Option<ReceiptFact> {
    let log = receipt.get("logs")?.as_array()?.get(index)?;
    Some(ReceiptFact {
        receipts_root: [0;32],
        transaction_index: 0,
        log_index: index as u32,
        address: crate::evm::fixed_data(log.get("address")?)?,
        topics: log
            .get("topics")?
            .as_array()?
            .iter()
            .map(crate::evm::fixed_data)
            .collect::<Option<_>>()?,
        data: crate::evm::data(log.get("data")?)?,
    })
}

/// THE DEPOSITS INTO `vault` that a transaction's receipt holds, by the
/// bridge's own rule for the vault's event (`ethbridge_core::deposit`:
/// the very function the bridge's service reads a deposit's proof with).
/// A log of any other contract, or another event of the vault's, is not
/// one. Read from the node's answer: what is PROVEN is proven later, and
/// held to this ([`receipt_steps`]).
pub fn deposits(receipt: &Value, vault: &[u8; 20]) -> Vec<Deposit> {
    let count = receipt
        .get("logs")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    (0..count)
        .filter_map(|index| {
            let fact = log_fact(receipt, index)?;
            let deposited = ethbridge_core::deposit(&fact, vault).ok()?;
            Some(Deposit {
                log: index as u32,
                id: deposited.id,
                owner: deposited.owner,
                coin: deposited.coin,
                units: deposited.units,
            })
        })
        .collect()
}

/// THE PROOF OF A TRANSACTION'S DEPOSITS, from every receipt of its block
/// as an Ethereum node answered them, in the block's order: the trie is
/// built of them here, and ITS ROOT MUST BE `receipts_root`, which is the
/// root the block's proven header names. A node that left a receipt out,
/// altered one or answered another block's is refused here, and no step
/// is made. Then one step for each of `deposits` (the receipt at `place`
/// in the block): its witness, checked as the validator checks it, whose
/// fact must be that deposit by the bridge's own rule for `vault`.
pub fn receipt_steps(
    receipts: &[Value],
    place: usize,
    receipts_root: &Hash,
    block: &Hash,
    deposits: &[Deposit],
    vault: &[u8; 20],
) -> Said<Vec<Step>> {
    let items = receipts
        .iter()
        .map(receipt_item)
        .collect::<Said<Vec<_>>>()?;
    let built = trie::list(&items, Some(place), keccak);
    if &built.root != receipts_root {
        return Err(format!(
            "the receipts the Ethereum node answered are not this block's: their root is {}, and the block's header names {}", hex(built.root), hex(receipts_root)
        ));
    }
    if place >= receipts.len() {
        return Err("the block has no receipt at the transaction's place".to_string());
    }
    let mut witness = wire::Proof::Receipt(wire::Log {
        root: built.root,
        transaction_index: place as u64,
        log: 0,
        nodes: built.nodes,
    });
    let mut steps = Vec::with_capacity(deposits.len());
    for deposit in deposits {
        // Reuse the same raw node list for every log of this transaction.
        let wire::Proof::Receipt(log) = &mut witness else { unreachable!() };
        log.log = deposit.log;
        let fact = ethrelay_core::receipt_bytes(
            log.root, log.transaction_index, log.log, log.nodes.iter().map(Vec::as_slice),
        ).map_err(|why| {
            format!("the receipt's proof is not one the relay's validator takes: {why}")
        })?;
        let proven = ethbridge_core::deposit(&fact, vault)
            .map_err(|why| format!("what is proven is not a deposit into the vault: {why}"))?;
        if (proven.id, proven.owner, proven.coin, proven.units)
            != (deposit.id, deposit.owner, deposit.coin, deposit.units)
        {
            return Err("what is proven is another deposit than the one shown".to_string());
        }
        steps.push(step(Fact::Receipt(fact), psio::to_pssz(&witness), Some(*block), None)?);
    }
    Ok(steps)
}

/// A header's step: the parent of the block `child`, which the relay
/// holds or a step before this one gives it.
pub fn header_step(encoded: Vec<u8>, fact: ExecutionFact, child: Hash) -> Said<Step> {
    step(Fact::Header(fact), psio::to_pssz(&wire::Proof::Header(encoded)), None, Some(child))
}

/// The finality check already computed the authenticated fact.
pub fn update_step(update: Update, fact: UpdateFact) -> Said<Step> {
    step(Fact::Update(fact), Witness::Update(update).proof()?, None, None)
}
