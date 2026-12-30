//! Binary queries of the bridge service and the fold of its UI events.
//! The cache owns only the selected fields that must outlive each PQL reply.
//! Addresses, signatures, accounts and hashes retain their wire types.
//! The chain tests replay events and compare against the actual /pql response.
#[path = "prepared.rs"]
mod prepared;

#[cfg(test)]
pub fn check_schema(bytes: &[u8]) {
    prepared::check_schema(bytes);
}

use super::BridgeUi;
use psibase::AccountNumber;
use psio::{PsszPack, PsszUnpack};

/// The most deposits, and withdrawals, of one account that are held (the
/// query service's own bound).
pub const MAX_ROWS: usize = 50;
/// The most batches held (the query service's own bound).
pub const MAX_BATCHES: usize = 20;
/// The most coins held: the first of them, by their tokens (the query
/// service's own bound of one `coins`).
pub const MAX_COINS: usize = 50;
/// A batch's `status` when the vault's execution of it is proven.
const SETTLED: u8 = 1;

/// The maximum number of deposit IDs accepted by the service.
pub const MAX_CREDITED: usize = 32;

/// The owner's account number is a typed variable. The service independently
/// compares it with the authenticated caller before answering either query.
pub fn mine_query(owner: AccountNumber) -> Result<Vec<u8>, &'static str> {
    prepared::MINE.request(|values| values.value(&owner))
}
pub fn public_query() -> Result<Vec<u8>, &'static str> {
    prepared::PUBLIC.request(|_| {})
}
pub fn watch_query() -> Result<Vec<u8>, &'static str> {
    prepared::WATCH.request(|_| {})
}
pub fn batch_query(nonce: u64) -> Result<Vec<u8>, &'static str> {
    prepared::BATCH.request(|values| values.value(&nonce))
}
pub fn held_query(owner: AccountNumber, tokens: &[u32]) -> Result<Vec<u8>, &'static str> {
    if tokens.len() > MAX_COINS {
        return Err("at most 50 coins at a time");
    }
    prepared::HELD.request(|values| {
        values.value(&owner);
        values.value(tokens);
    })
}
pub fn credited_query(ids: &[u64]) -> Result<Vec<u8>, &'static str> {
    if ids.len() > MAX_CREDITED {
        return Err("at most 32 deposits at a time");
    }
    prepared::CREDITED.request(|values| values.value(ids))
}
pub fn proving_query(ids: &[u64]) -> Result<Vec<u8>, &'static str> {
    if ids.len() > MAX_CREDITED {
        return Err("at most 32 deposits at a time");
    }
    prepared::PROVING.request(|values| values.value(ids))
}

/// Lowercase digits for the display API only.
pub fn hex(bytes: &[u8]) -> String {
    ethrelay_core::hex(bytes)
}
/// Display a block hash as digits, and nothing for the
/// zeros that stand for no block yet.
pub fn block_hex(bytes: &[u8]) -> String {
    if bytes.iter().all(|byte| *byte == 0) {
        String::new()
    } else {
        hex(bytes)
    }
}
#[derive(PsszPack, PsszUnpack, Debug, Clone, PartialEq, Eq)]
pub struct Signer {
    pub index: u32,
    pub provider: AccountNumber,
    pub address: [u8; 20],
}

/// The bridge's terms, and its one outstanding batch.
#[derive(PsszPack, PsszUnpack, Debug, Clone, PartialEq, Eq)]
pub struct Bridge {
    pub chain_id: u64,
    pub vault: [u8; 20],
    pub paused: bool,
    pub fee_bps: u32,
    pub publisher_bps: u32,
    pub withdrawal_fee: u64,
    pub batch_size: u32,
    pub treasury: AccountNumber,
    pub signers: Vec<Signer>,
    pub batch: Option<u64>,
}

/// A coin: ETH (its contract is all zeros) or an ERC20 coin.
#[derive(PsszPack, PsszUnpack, Debug, Clone, PartialEq, Eq)]
pub struct Coin {
    pub token: u32,
    pub contract: [u8; 20],
    pub decimals: u8,
    pub places: u8,
    pub reserve: u64,
    pub locked: u64,
}
impl Coin {
    /// Whether it is ETH: the coin whose contract is all zeros.
    pub fn is_eth(&self) -> bool {
        self.contract == [0; 20]
    }
}

/// One payment of a batch, as Ethereum sees it.
#[derive(PsszPack, PsszUnpack, Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    pub token: u32,
    pub receiver: [u8; 20],
    pub units: u64,
}

#[derive(PsszPack, PsszUnpack, Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub nonce: u64,
    pub status: u8,
    pub gathered: u8,
    pub made: u64,
    pub settled: u64,
    pub block: [u8; 32],
    pub digest: [u8; 32],
    pub payments: Vec<Payment>,
    /// Once two are gathered: the two the vault is called with.
    pub signatures: Vec<[u8; 65]>,
}
impl Batch {
    /// Two signatures are gathered: its call can be sent to the vault.
    pub fn ready(&self) -> bool {
        self.signatures.len() == 2
    }
    /// Its payments of the coin `token`: how many, and their units.
    pub fn of(&self, token: u32) -> (u32, u64) {
        self.payments
            .iter()
            .filter(|p| p.token == token)
            .fold((0, 0), |(count, units), p| {
                (count + 1, units.saturating_add(p.units))
            })
    }
}

/// What is everybody's, as [`public_query`] is answered and as the
/// service's `Terms`, `Coin` and `Batch` keep it.
#[derive(PsszPack, PsszUnpack, Debug, Clone, Default, PartialEq, Eq)]
pub struct Public {
    pub bridge: Option<Bridge>,
    /// By their tokens: ETH, the first made, is first.
    pub coins: Vec<Coin>,
    /// The newest first.
    pub batches: Vec<Batch>,
}
impl Public {
    /// ETH among the coins.
    pub fn eth(&self) -> Option<&Coin> {
        self.coins.iter().find(|coin| coin.is_eth())
    }
    /// The bridge as a view of ETH shows it; none: the bridge is not set
    /// up.
    pub fn of_eth(&self) -> Option<OfEth> {
        let (terms, eth) = (self.bridge.clone()?, self.eth()?);
        Some(OfEth {
            terms,
            token: eth.token,
            reserve: eth.reserve,
            locked: eth.locked,
        })
    }
}

/// THE BRIDGE'S TERMS WITH ETH'S COUNTS: its terms, and of ETH's coin its
/// token, what is in the vault and what of that is locked. (ETH is the
/// coin the bridge's fee is in; every coin is shown, `live.rs`.)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfEth {
    pub terms: Bridge,
    pub token: u32,
    pub reserve: u64,
    pub locked: u64,
}

#[derive(PsszPack, PsszUnpack, Debug, Clone, PartialEq, Eq)]
pub struct Deposit {
    pub id: u64,
    pub token: u32,
    pub amount: u64,
    pub credited: u64,
    pub fee: u64,
    pub bounty: u64,
    pub publisher: AccountNumber,
    pub block: [u8; 32],
    pub time: u64,
}

#[derive(PsszPack, PsszUnpack, Debug, Clone, PartialEq, Eq)]
pub struct Withdrawal {
    pub id: u64,
    pub token: u32,
    pub receiver: [u8; 20],
    pub amount: u64,
    pub fee: u64,
    pub created: u64,
    pub finished: u64,
    pub status: u8,
    pub batch: Option<u64>,
}

/// What is one account's own, as `mine(owner)` is answered and as the
/// service's `Credited` and `Request` keep it. (`held`, what the bridge
/// holds for the account of ETH, is the token service's to say: no event
/// of the bridge's changes it here. What is SHOWN as held, of ETH and of
/// every other coin, is not this figure: it is the wallet's word or a
/// read of `held(owner, tokens)`, `live.rs`.)
#[derive(PsszPack, PsszUnpack, Debug, Clone, Default, PartialEq, Eq)]
pub struct Mine {
    pub held: u64,
    pub deposits: Vec<Deposit>,
    pub withdrawals: Vec<Withdrawal>,
}

/// One batch's detail, as `batch(nonce)` is answered: the batch, whose
/// signatures its providers have published (the signing app's, as of the
/// read), and the call that executes it (raw bytes, empty until two
/// signatures are gathered).
#[derive(PsszPack, PsszUnpack, Debug, Clone, PartialEq, Eq)]
pub struct BatchDetail {
    pub batch: Batch,
    pub published: Vec<bool>,
    pub call: Vec<u8>,
}

/// The prepared decoder checks both the PSSZ response envelope and the
/// exact selected record. A missing nullable resolver is only meaningful
/// after the server has returned a complete response with no field errors.
fn data_of<T: psio::pssz::PsszPack<psio::pssz::Pssz> + psio::pssz::PsszUnpack<psio::pssz::Pssz>>(
    body: &[u8],
) -> Result<T, String> {
    use psio::graphql::prepared::{read, Answer};
    match read::<T>(body)? {
        Answer::Data {
            data: Some(data),
            errors,
        } if errors.is_empty() => Ok(data),
        Answer::Refused(reason) => Err(format!("the bridge refused: {reason}")),
        Answer::OtherDefinitions => Err("the bridge schema changed".into()),
        _ => Err("the bridge did not return a complete answer".into()),
    }
}

pub fn public_of(body: &[u8]) -> Result<Public, String> {
    data_of(body)
}
pub fn mine_of(body: &[u8]) -> Result<Mine, String> {
    #[derive(PsszPack, PsszUnpack)]
    struct Data {
        mine: Option<Mine>,
    }
    data_of::<Data>(body)?
        .mine
        .ok_or_else(|| "missing account data".into())
}
pub fn batch_of(body: &[u8]) -> Result<Option<BatchDetail>, String> {
    #[derive(PsszPack, PsszUnpack)]
    struct Data {
        batch: Option<BatchDetail>,
    }
    Ok(data_of::<Data>(body)?.batch)
}
pub fn held_of(body: &[u8]) -> Result<Vec<u64>, String> {
    #[derive(PsszPack, PsszUnpack)]
    struct Data {
        held: Option<Vec<u64>>,
    }
    data_of::<Data>(body)?
        .held
        .ok_or_else(|| "missing balances".into())
}
pub fn credited_of(body: &[u8]) -> Result<Vec<bool>, String> {
    #[derive(PsszPack, PsszUnpack)]
    struct Data {
        credited: Option<Vec<bool>>,
    }
    data_of::<Data>(body)?
        .credited
        .ok_or_else(|| "missing deposit status".into())
}

#[derive(Debug, Clone, PartialEq, Eq, PsszPack, PsszUnpack)]
pub struct RelayNetwork {
    pub genesis_root: [u8; 32],
    pub genesis_time: u64,
    pub forks: Vec<RelayFork>,
}

#[derive(Debug, Clone, PartialEq, Eq, PsszPack, PsszUnpack)]
pub struct RelayFork {
    pub epoch: u64,
    pub version: [u8; 4],
    pub layout: ethrelay_core::Layout,
}

/// What the relay holds that a proof of finality must agree with: its
/// network's rules as a typed schedule, the sync-committee period
/// it is in, the root of that period's committee and of the next one (if
/// it was shown it), and the finalized block it holds (slot and root).
#[derive(Debug, Clone, PartialEq, Eq, PsszPack, PsszUnpack)]
pub struct RelayHeld {
    pub network: RelayNetwork,
    pub period: u64,
    pub current: [u8; 32],
    pub next: Option<[u8; 32]>,
    pub slot: u64,
    pub root: [u8; 32],
}
/// Decode the status and relay together. The two nullable layers
/// distinguish a missing answer from a relay that has never been initialized.
pub fn proving_of(body: &[u8]) -> Result<(Vec<bool>, Option<RelayHeld>), String> {
    #[derive(PsszPack, PsszUnpack)]
    struct Data {
        credited: Option<Vec<bool>>,
        relay: Option<Option<RelayHeld>>,
    }
    let data = data_of::<Data>(body)?;
    Ok((
        data.credited.ok_or("missing deposit status")?,
        data.relay.ok_or("missing relay answer")?,
    ))
}

/// Match the service's sorted, bounded projection. An event outside the
/// retained window cannot change it. Compare only the affected row.
fn upsert<T: PartialEq, K: Ord>(
    rows: &mut Vec<T>,
    row: T,
    key: impl Fn(&T) -> K,
    limit: usize,
) -> bool {
    match rows.binary_search_by_key(&key(&row), key) {
        Ok(at) if rows[at] == row => false,
        Ok(at) => {
            rows[at] = row;
            true
        }
        Err(at) if at >= limit => false,
        Err(at) => {
            if rows.len() == limit {
                rows.pop();
            }
            rows.insert(at, row);
            true
        }
    }
}

impl Public {
    /// ONE EVENT OF THE SERVICE THAT IS EVERYBODY'S (`Terms`, `Coin`,
    /// `Batch`), put into what is held. Whether anything changed.
    pub fn take(&mut self, event: &BridgeUi) -> bool {
        match event {
            BridgeUi::Terms {
                chain_id,
                vault,
                paused,
                fee_bps,
                publisher_bps,
                withdrawal_fee,
                batch_size,
                treasury,
                provider_0,
                signer_0,
                provider_1,
                signer_1,
                provider_2,
                signer_2,
            } => {
                // (The outstanding batch is `Batch`'s to say: it stays as
                // it is held, and a bridge first heard of here has none.)
                let batch = self.bridge.as_ref().and_then(|b| b.batch);
                let signer = |index: u32, provider: &AccountNumber, address: &[u8; 20]| Signer {
                    index,
                    provider: *provider,
                    address: *address,
                };
                let next = Some(Bridge {
                    chain_id: *chain_id,
                    vault: *vault,
                    paused: *paused,
                    fee_bps: *fee_bps as u32,
                    publisher_bps: *publisher_bps as u32,
                    withdrawal_fee: *withdrawal_fee,
                    batch_size: *batch_size,
                    treasury: *treasury,
                    signers: vec![
                        signer(0, provider_0, signer_0),
                        signer(1, provider_1, signer_1),
                        signer(2, provider_2, signer_2),
                    ],
                    batch,
                });
                if self.bridge == next {
                    return false;
                }
                self.bridge = next;
                true
            }
            BridgeUi::Coin {
                token,
                contract,
                decimals,
                places,
                reserve,
                locked,
            } => {
                let row = Coin {
                    token: *token,
                    contract: *contract,
                    decimals: *decimals,
                    places: *places,
                    reserve: *reserve,
                    locked: *locked,
                };
                upsert(&mut self.coins, row, |coin| coin.token, MAX_COINS)
            }
            BridgeUi::Batch {
                nonce,
                status,
                gathered,
                made,
                settled,
                block,
                digest,
                payments,
                signatures,
            } => {
                let row = Batch {
                    nonce: *nonce,
                    status: *status,
                    gathered: *gathered,
                    made: *made,
                    settled: *settled,
                    block: *block,
                    digest: *digest,
                    payments: payments
                        .0
                        .iter()
                        .map(|p| Payment {
                            token: p.token,
                            receiver: p.receiver,
                            units: p.units,
                        })
                        .collect(),
                    signatures: signatures.0.to_vec(),
                };
                // The bridge's one outstanding batch: this one until it is
                // settled, and none then.
                let mut changed = false;
                if let Some(bridge) = self.bridge.as_mut() {
                    let old = bridge.batch;
                    if *status != SETTLED {
                        bridge.batch = Some(*nonce);
                    } else if bridge.batch == Some(*nonce) {
                        bridge.batch = None;
                    }
                    changed = old != bridge.batch;
                }
                let updated = upsert(
                    &mut self.batches,
                    row,
                    |batch| std::cmp::Reverse(batch.nonce),
                    MAX_BATCHES,
                );
                updated || changed
            }
            _ => false,
        }
    }
}

impl Mine {
    /// ONE EVENT OF THE SERVICE THAT IS `me`'S OWN (`Credited`, `Request`),
    /// put into what is held. Another account's, and what is everybody's,
    /// is nothing here. Whether anything changed.
    //
    // (Told apart BY NUMBER: a number turned to text is not always the
    // account's name.)
    pub fn take(&mut self, me: AccountNumber, event: &BridgeUi) -> bool {
        match event {
            BridgeUi::Credited {
                owner,
                id,
                token,
                amount,
                credited,
                fee,
                bounty,
                publisher,
                block,
                time,
            } if *owner == me => {
                // A credit is immutable, even when an old event is replayed.
                let place = match self
                    .deposits
                    .binary_search_by_key(&std::cmp::Reverse(*id), |d| std::cmp::Reverse(d.id))
                {
                    Ok(_) => return false,
                    Err(at) if at >= MAX_ROWS => return false,
                    Err(at) => at,
                };
                if self.deposits.len() == MAX_ROWS {
                    self.deposits.pop();
                }
                self.deposits.insert(
                    place,
                    Deposit {
                        id: *id,
                        token: *token,
                        amount: *amount,
                        credited: *credited,
                        fee: *fee,
                        bounty: *bounty,
                        publisher: *publisher,
                        block: *block,
                        time: *time,
                    },
                );
                true
            }
            BridgeUi::Request {
                owner,
                id,
                token,
                receiver,
                amount,
                fee,
                created,
                finished,
                status,
                batch,
            } if *owner == me => {
                let row = Withdrawal {
                    id: *id,
                    token: *token,
                    receiver: *receiver,
                    amount: *amount,
                    fee: *fee,
                    created: *created,
                    finished: *finished,
                    status: *status,
                    batch: *batch,
                };
                upsert(
                    &mut self.withdrawals,
                    row,
                    |w| std::cmp::Reverse(w.id),
                    MAX_ROWS,
                )
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_are_bounded_and_failed_answers_are_never_empty_successes() {
        let alice = psibase::account!("alice");
        assert!(held_query(alice, &[1; MAX_COINS]).is_ok());
        assert!(held_query(alice, &[1; MAX_COINS + 1]).is_err());
        assert!(credited_query(&[1; MAX_CREDITED]).is_ok());
        assert!(proving_query(&[1; MAX_CREDITED + 1]).is_err());
        for reply in [&[][..], &[0, 1, 0, 0, 0], &[1, b'x'], &[2]] {
            assert!(public_of(reply).is_err());
            assert!(mine_of(reply).is_err());
            assert!(batch_of(reply).is_err());
            assert!(held_of(reply).is_err());
            assert!(credited_of(reply).is_err());
            assert!(proving_of(reply).is_err());
        }
    }

    #[test]
    fn coin_updates_keep_the_first_page_and_only_report_real_changes() {
        let mut public = Public::default();
        let coin = |token, reserve| BridgeUi::Coin {
            token,
            reserve,
            contract: [0x80; 20],
            decimals: 18,
            places: 8,
            locked: 0,
        };
        for id in (0..=MAX_COINS as u32).rev() {
            assert!(public.take(&coin(id, 10)));
        }
        assert_eq!(public.coins.len(), MAX_COINS);
        assert_eq!(public.coins.last().unwrap().token, MAX_COINS as u32 - 1);
        assert!(!public.take(&coin(MAX_COINS as u32, 99)));
        assert!(!public.take(&coin(0, 10)));
        assert!(public.take(&coin(0, 11)));
        assert_eq!(public.coins[0].reserve, 11);
    }

    #[test]
    fn credits_ignore_other_owners_duplicates_and_rows_older_than_the_window() {
        let mut mine = Mine::default();
        let alice = psibase::account!("alice");
        let credit = |id, amount| BridgeUi::Credited {
            owner: alice,
            id,
            token: 1,
            amount,
            credited: amount,
            fee: 0,
            bounty: 0,
            publisher: alice,
            block: [0x80; 32],
            time: 0,
        };
        assert!(!mine.take(psibase::account!("bob"), &credit(0, 10)));
        for id in 0..=MAX_ROWS as u64 {
            assert!(mine.take(alice, &credit(id, 10)));
        }
        assert_eq!(mine.deposits.len(), MAX_ROWS);
        assert_eq!(mine.deposits.last().unwrap().id, 1);
        assert!(!mine.take(alice, &credit(0, 10)));
        assert!(!mine.take(alice, &credit(1, 20)));
        assert_eq!(mine.deposits.last().unwrap().credited, 10);
    }
}
