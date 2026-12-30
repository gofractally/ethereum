//! What a client shows of the Ethereum bridge: ONE GraphQL schema, SERVED
//! AS pql AND NOTHING ELSE (`psibase::serve_pql`: `POST /pql`,
//! `GET /pql-schema`). No query text is parsed here: the app's client
//! plugin sends a prepared binary request bound to the published schema.
//! A tool that posts text to `/graphql` is answered by
//! the node's virtual door. Asked as the signed-in account.
//!
//! WHO ASKS: the bridge's own client plugin (../client-plugin), once, when
//! it keeps nothing; from then on the service SAYS each change as it
//! happens (`ethbridge::ui::BridgeUi`), and nothing is read. Each field
//! answers what the event of the same name says, so that a client that
//! read and one that was told hold the same.
//!
//! `bridge`: the bridge's terms, its three signers and its one outstanding
//! batch. Anybody's to read.
//! `coins(after)`, `coin(token)`: the coins (ETH, and each ERC20 coin whose
//! registration was proven), each with its token, its contract and its
//! counts. Anybody's to read.
//! `mine(owner)`: what is one account's own (its credited deposits and its
//! withdrawals, each with its coin, and what the bridge holds for it of
//! ETH). `held(owner, tokens)`: what the bridge holds for it of any coins.
//! Answered to that account and to nobody else.
//! `batches`, `batch(nonce)`: the batches, each with its payments as
//! Ethereum will see them, and one batch's call. Anybody's to read;
//! neither says whose a payment is.
//! `credited(ids)`: whether the bridge has credited a deposit of the
//! vault's. The vault's deposits are public on Ethereum; it says nothing
//! of whose.
//! `relay`: what the Ethereum relay holds that a proof of finality must
//! agree with (its network, its period and that period's committee, the
//! next one's, its finalized block), as the relay answers it. Anybody's to
//! read. It is another app's: its three roots are bytes here (`Hash`),
//! whatever the relay keeps them as; its network is a selectable schedule.
//!
//! AN ADDRESS OR A HASH IS BYTES here as in the service's rows and events,
//! not text: the scalars `Address` (20 bytes), `Hash` (32), `Signature`
//! (65) and `Bytes` (any number) are their bytes in PQL. The client
//! plugin consumes these bytes directly. Text clients use the node's
//! GraphQL gateway instead.
//!
//! WHAT NO EVENT KEEPS CURRENT, and so is asked when it is wanted: what
//! the bridge holds for an account (`mine.held`, `held`: the token
//! service's, which the account moves without the bridge), `credited`
//! (said to a deposit's owner only), `batch.published` (the signing
//! app's) and `relay` (the relay's). And a row that is removed is not said (the service's text says
//! when: 548 days after a deposit was credited, a request finished or a
//! batch settled).
//!
//! Every list is bounded: at most the stated number. Nothing here writes.
use ethbridge::{BatchTable, CoinTable, ConfigTable, CustodyTable, DepositTable, RequestTable};
use psibase::{AccountNumber, ServiceWrapper, Table};

/// The most deposits, and withdrawals, of one account answered.
pub const MAX_ROWS: usize = 50;
/// The most batches answered.
pub const MAX_BATCHES: usize = 20;
/// The most deposits one `credited` asks about.
pub const MAX_IDS: usize = 32;
/// The most coins one `coins` answers, and one `held` asks about.
pub const MAX_COINS: usize = 50;

/// THE BYTES OF AN ANSWER: a scalar each, which is its bytes on the wire
/// (pql) and nothing else, of the length its name says. (psio's GraphQL has
/// no answer for a plain `[u8; 20]`; it has one for a type declared a
/// scalar, as the token service's `TransferData` is.)
macro_rules! bytes_scalar {
    ($(#[$doc:meta])* $name:ident($inner:ty) as $said:literal, $about:literal) => {
        $(#[$doc])*
        #[derive(
            Debug,
            Clone,
            PartialEq,
            Eq,
            psio::PsszPack,
            psio::PsszUnpack,
            psio::ToPsszSchema,
            psio::JsonText,
            psio::Serde,
        )]
        #[psio(transparent)]
        pub struct $name(pub $inner);
        psio::graphql_scalar!($name as $said, doc = $about);
    };
}
bytes_scalar!(
    /// An Ethereum address: an account's, or a coin's contract.
    Address([u8; 20]) as "Address",
    "An Ethereum address: its 20 bytes."
);
bytes_scalar!(
    /// A hash of 32 bytes: an Ethereum block's, a batch's digest.
    Hash([u8; 32]) as "Hash",
    "A hash: its 32 bytes."
);
bytes_scalar!(
    /// A signature as the vault reads it: r, s and v.
    Signature([u8; 65]) as "Signature",
    "A signature as the vault reads it: its 65 bytes (r, s and v)."
);
bytes_scalar!(
    /// Bytes of any number: the data of a call.
    Bytes(Vec<u8>) as "Bytes",
    "Bytes, of any number."
);
fn address(bytes: &[u8; 20]) -> Address {
    Address(*bytes)
}
fn hash(bytes: &[u8; 32]) -> Hash {
    Hash(*bytes)
}

pub struct Query {
    /// Who is asking, as the node says; none for a visitor.
    pub user: Option<AccountNumber>,
}

/// What a resolver answers: its value, or why not, in words.
type Answer<T> = Result<T, String>;

/// One of the vault's three signers.
#[derive(psio::GraphqlObject)]
pub struct Signer {
    /// 0, 1 or 2.
    pub index: u32,
    /// The signing provider whose key it is.
    pub provider: AccountNumber,
    /// The key's Ethereum address.
    pub address: Address,
}

/// The bridge: its terms (`BridgeUi::Terms`), and the one batch
/// outstanding (the batch `BridgeUi::Batch` last said outstanding).
#[derive(psio::GraphqlObject)]
pub struct Bridge {
    /// The Ethereum network the vault is on.
    pub chain_id: u64,
    /// The vault's address there.
    pub vault: Address,
    pub paused: bool,
    /// The share of a deposit kept as its fee, in hundredths of a percent.
    pub fee_bps: u32,
    /// The share of that fee paid to whoever published the deposit's
    /// proof, in hundredths of a percent; the rest is the treasury's.
    pub publisher_bps: u32,
    /// What a withdrawal of ETH costs, in units of ETH. A withdrawal of
    /// another coin costs nothing here.
    pub withdrawal_fee: u64,
    /// How many queued withdrawals make a batch at once.
    pub batch_size: u32,
    pub treasury: AccountNumber,
    /// The vault's three signers, two of whom must sign a batch.
    pub signers: Vec<Signer>,
    /// The one batch outstanding; null: none is.
    pub batch: Option<u64>,
}

/// A coin as it is now (`BridgeUi::Coin`).
#[derive(psio::GraphqlObject)]
pub struct Coin {
    /// The coin's token here. (Its name is the token service's.)
    pub token: u32,
    /// The coin's contract on Ethereum; all zeros: ETH.
    pub contract: Address,
    /// What the contract said when the vault registered it.
    pub decimals: u8,
    /// The decimal places of a unit here.
    pub places: u8,
    /// The units in the vault.
    pub reserve: u64,
    /// Of them, locked for withdrawals asked for and not yet paid.
    pub locked: u64,
}

/// A deposit that was proven and credited (`BridgeUi::Credited`).
#[derive(psio::GraphqlObject)]
pub struct Deposit {
    /// The vault's number of the deposit.
    pub id: u64,
    /// The coin's token.
    pub token: u32,
    /// In units of the coin: what was deposited, what of it is held for
    /// the account, what was kept as the fee, and what of the fee its
    /// publisher got.
    pub amount: u64,
    pub credited: u64,
    pub fee: u64,
    pub bounty: u64,
    /// Who published the proof.
    pub publisher: AccountNumber,
    /// The Ethereum block it was proven in.
    pub block: Hash,
    /// When it was credited (seconds since 1970).
    pub time: u64,
}

/// A withdrawal as it is now (`BridgeUi::Request`).
#[derive(psio::GraphqlObject)]
pub struct Withdrawal {
    pub id: u64,
    /// The coin's token.
    pub token: u32,
    /// The Ethereum address it pays.
    pub receiver: Address,
    /// In units of the coin: what is paid, and what it costs.
    pub amount: u64,
    pub fee: u64,
    /// When it was asked, and when it was paid or cancelled (seconds since
    /// 1970; zero while it is neither).
    pub created: u64,
    pub finished: u64,
    /// 0 waiting for a batch; 1 in a batch; 2 paid; 3 cancelled.
    pub status: u8,
    /// The batch it is in; null: none.
    pub batch: Option<u64>,
}

/// What is one account's own.
#[derive(psio::GraphqlObject)]
pub struct Mine {
    /// What the bridge holds for the account of ETH, in units. (Of another
    /// coin: `held`.)
    pub held: u64,
    /// Its credited deposits, the newest (the vault's highest number)
    /// first: at most 50.
    pub deposits: Vec<Deposit>,
    /// Its withdrawals, whatever became of them, the newest first: at
    /// most 50.
    pub withdrawals: Vec<Withdrawal>,
}

/// One payment of a batch, as Ethereum will see it: no request and no
/// account (whose it is, is its owner's to know).
#[derive(psio::GraphqlObject)]
pub struct Payment {
    /// The coin's token.
    pub token: u32,
    pub receiver: Address,
    /// In units of the coin.
    pub units: u64,
}

/// A batch as it is now (`BridgeUi::Batch`).
#[derive(psio::GraphqlObject)]
pub struct Batch {
    pub nonce: u64,
    /// 0 outstanding; 1 settled (its execution by the vault is proven).
    pub status: u8,
    /// Bit `i` is set when signer `i`'s signature is gathered.
    pub gathered: u8,
    /// When it was made, and when it was settled (seconds since 1970;
    /// zero while it is outstanding).
    pub made: u64,
    pub settled: u64,
    /// The Ethereum block whose proof settled it; all zeros before.
    pub block: Hash,
    /// What the three signers sign.
    pub digest: Hash,
    /// What it pays, in the vault's order: at most 32.
    pub payments: Vec<Payment>,
    /// Once two signatures are gathered: the two the vault is called
    /// with, in the order it asks for (65 bytes each); none before.
    pub signatures: Vec<Signature>,
}

/// A batch, and how to execute it.
#[derive(psio::GraphqlObject)]
pub struct BatchDetail {
    pub batch: Batch,
    /// For each of the three signers: its provider has published its
    /// signature, so `gather` for that signer can succeed. THE SIGNING
    /// APP'S, AS OF THIS READ: the bridge is not told when one is
    /// published, and says nothing of it.
    pub published: Vec<bool>,
    /// The data of the call to the vault that executes the batch, once
    /// two signatures are gathered; empty before. (It is the batch's
    /// number, its payments with each coin's contract, and its two
    /// signatures, as the vault's `execute` takes them.)
    pub call: Bytes,
}

fn coin_said(row: &ethbridge::Coin) -> Coin {
    Coin {
        token: row.token,
        contract: address(&row.contract),
        decimals: row.decimals,
        places: row.places,
        reserve: row.reserve,
        locked: row.locked,
    }
}

use ethbridge::{BatchPsszAccessors, PaidPsszAccessors};
use signing::HashRequestPsszAccessors;

type BatchView<'a> = psio::PsszView<'a, ethbridge::Batch>;

fn batch_view(bytes: &[u8]) -> BatchView<'_> {
    BatchView::new_strict(bytes).expect("Invalid ETH batch")
}

fn batch_said(
    row: BatchView<'_>,
    signers: &[[u8; 20]; 3],
    make_call: impl FnOnce(&[[u8; 65]]) -> Vec<u8>,
) -> (Batch, Vec<u8>) {
    let slots = std::array::from_fn(|i| {
        row.signatures()
            .get(i)
            .get()
            .map(|s| s.bytes().try_into().unwrap())
    });
    let signatures = ethbridge::call_signatures(slots, signers);
    let call = if signatures.is_empty() {
        vec![]
    } else {
        make_call(&signatures)
    };
    let batch = Batch {
        nonce: row.nonce().get(),
        status: row.status().get(),
        gathered: slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_some())
            .fold(0, |bits, (i, _)| bits | 1 << i),
        made: row.made().get(),
        settled: row.settled().get(),
        block: Hash(row.block().bytes().try_into().unwrap()),
        digest: Hash(row.digest().bytes().try_into().unwrap()),
        // The payments name private requests. Only project public fields.
        payments: row
            .payments()
            .iter()
            .map(|p| Payment {
                token: p.token().get(),
                receiver: Address(p.receiver().bytes().try_into().unwrap()),
                units: p.units().get(),
            })
            .collect(),
        signatures: signatures.into_iter().map(Signature).collect(),
    };
    (batch, call)
}

fn published(bytes: &[u8]) -> bool {
    psio::PsszView::<Option<signing::HashRequest>>::new_strict(bytes)
        .expect("Invalid signing response")
        .get()
        .is_some_and(|r| r.complete().get())
}

/// WHAT THE ETHEREUM RELAY HOLDS THAT A PROOF OF FINALITY MUST AGREE
/// WITH: the relay's own row, as the relay answers it (`findState`). A
/// person who brings their own deposit over makes the proof on their
/// device from a beacon node's answer, and the relay takes it only on the
/// network it was set up with and signed by the committee it holds for
/// the period: so the client holds the proof to these before it spends a
/// transaction on it, and takes neither from the beacon node. (The
/// relay's own app says its state as it changes, for what is shown; it
/// does not say these.)
#[derive(psio::GraphqlObject)]
pub struct RelayHeld {
    /// The network and fork schedule used to verify finality.
    pub network: RelayNetwork,
    /// The sync-committee period the relay is in.
    pub period: u64,
    /// The root of that period's committee.
    pub current: Hash,
    /// The root of the next period's committee; null: the relay has not
    /// been shown it.
    pub next: Option<Hash>,
    /// The finalized beacon block the relay holds: its slot and its root.
    pub slot: u64,
    pub root: Hash,
}

#[derive(psio::GraphqlObject)]
pub struct RelayNetwork {
    pub genesis_root: Hash,
    pub genesis_time: u64,
    pub forks: Vec<RelayFork>,
}

#[derive(psio::GraphqlObject)]
pub struct RelayFork {
    pub epoch: u64,
    pub version: ForkVersion,
    pub layout: ForkLayout,
}

bytes_scalar!(
    ForkLayout(ethrelay_core::Layout) as "ForkLayout",
    "The relay fork layout enum."
);

bytes_scalar!(
    ForkVersion([u8; 4]) as "ForkVersion",
    "An Ethereum fork version, four bytes."
);

/// Whether the bridge is set up (its signers are known then).
fn set_up() -> bool {
    ConfigTable::read().get_index_pk().get(&()).is_some()
}

#[psio::graphql_object]
impl Query {
    /// The bridge's terms; null before the bridge is set up. Anybody's to
    /// read.
    fn bridge(&self) -> Option<Bridge> {
        let config = ConfigTable::read().get_index_pk().get(&())?;
        Some(Bridge {
            chain_id: config.chain_id,
            vault: address(&config.vault),
            paused: config.paused,
            fee_bps: config.fee_bps as u32,
            publisher_bps: config.publisher_bps as u32,
            withdrawal_fee: config.withdrawal_fee,
            batch_size: config.batch_size,
            treasury: config.treasury,
            signers: CustodyTable::read()
                .get_index_pk()
                .iter()
                .take(3)
                .map(|custody| Signer {
                    index: custody.index as u32,
                    provider: custody.provider,
                    address: address(&custody.address),
                })
                .collect(),
            batch: config.active,
        })
    }

    /// The coins, in the order of their tokens (ETH, the first made, is
    /// first): at most 50, those whose token is above `after` (null: from
    /// the first). Anybody's to read.
    fn coins(&self, after: Option<u32>) -> Vec<Coin> {
        let from = after.map_or(0, |token| token.saturating_add(1));
        if after == Some(u32::MAX) {
            return vec![];
        }
        CoinTable::read()
            .get_index_pk()
            .range(from..=u32::MAX)
            .take(MAX_COINS)
            .map(|row| coin_said(&row))
            .collect()
    }

    /// The coin whose token is `token`; null: the bridge has no such coin.
    /// Anybody's to read.
    fn coin(&self, token: u32) -> Option<Coin> {
        CoinTable::read()
            .get_index_pk()
            .get(&token)
            .map(|row| coin_said(&row))
    }

    /// What is `owner`'s own. Only `owner` may ask.
    fn mine(&self, owner: AccountNumber) -> Answer<Mine> {
        if self.user != Some(owner) {
            return Err("this is the account's own: only that account may read it".to_string());
        }
        // (ETH's coin is there once the bridge is set up.)
        let held = ethbridge::coin_of(&ethbridge::ETH).map_or(0, |eth| {
            ethbridge::Wrapper::call().heldFor(eth.token, owner)
        });
        let deposits = DepositTable::read()
            .get_index_by_owner()
            .range((owner, 0)..=(owner, u64::MAX))
            .rev()
            .take(MAX_ROWS)
            .map(|d| Deposit {
                id: d.id,
                token: d.token,
                amount: d.amount,
                credited: d.credited,
                fee: d.fee,
                bounty: d.bounty,
                publisher: d.publisher,
                block: hash(&d.block),
                time: d.time,
            })
            .collect();
        let withdrawals = RequestTable::read()
            .get_index_by_owner()
            .range((owner, 0)..=(owner, u64::MAX))
            .rev()
            .take(MAX_ROWS)
            .map(|r| Withdrawal {
                id: r.id,
                token: r.token,
                receiver: address(&r.receiver),
                amount: r.amount,
                fee: r.fee,
                created: r.created,
                finished: r.finished,
                status: r.status,
                batch: r.batch,
            })
            .collect();
        Ok(Mine {
            held,
            deposits,
            withdrawals,
        })
    }

    /// What the bridge holds for `owner` of each of the coins `tokens`, in
    /// units, in the order given: at most 50 at a time. Only `owner` may
    /// ask.
    fn held(&self, owner: AccountNumber, tokens: Vec<u32>) -> Answer<Vec<u64>> {
        if self.user != Some(owner) {
            return Err("this is the account's own: only that account may read it".to_string());
        }
        if tokens.len() > MAX_COINS {
            return Err("at most 50 coins at a time".to_string());
        }
        let coins = CoinTable::read();
        tokens
            .iter()
            .map(|token| match coins.get_index_pk().get(token) {
                Some(_) => Ok(ethbridge::Wrapper::call().heldFor(*token, owner)),
                None => Err(format!("the bridge has no coin with the token {token}")),
            })
            .collect()
    }

    /// The batches, the newest first: at most 20. Anybody's to read.
    fn batches(&self) -> Vec<Batch> {
        if !set_up() {
            return vec![];
        }
        let signers = ethbridge::signers();
        // As in TableIter::next_back, stay inside the primary index. Keep
        // the host buffer through projection instead of unpacking its lists.
        let index = BatchTable::read().get_index_pk();
        let mut key: Option<Vec<u8>> = None;
        std::iter::from_fn(|| {
            let (found, bytes) = match &key {
                None => psibase::kv_max_bytes(&index.db, &index.prefix),
                Some(k) => psibase::kv_less_than_bytes(&index.db, k, index.prefix.len() as u32),
            }?;
            key = Some(found);
            Some(batch_said(batch_view(&bytes), &signers, |_| vec![]).0)
        })
        .take(MAX_BATCHES)
        .collect()
    }

    /// The batch `nonce` and how to execute it; null for no batch.
    /// Anybody's to read: it is what the vault is asked to do, public on
    /// Ethereum once sent.
    fn batch(&self, nonce: u64) -> Option<BatchDetail> {
        let table = BatchTable::read();
        let key = table.serialize_key(0, &nonce);
        let bytes = psibase::kv_get_bytes(table.handle(), &key.data)?;
        let row = batch_view(&bytes);
        let (batch, call) = batch_said(row, &ethbridge::signers(), |pair| {
            ethbridge::call_of(row, pair)
        });
        Some(BatchDetail {
            batch,
            // Read the completion flag without allocating the signature and path.
            published: (0..3)
                .map(|i| {
                    let id = row.signing_requests().get(i);
                    let a =
                        signing::Wrapper::pack_from(psibase::get_service()).findRequest(id.get());
                    published(&psibase::call_or_abort(
                        a.sender, a.service, a.method, &a.rawData, 0,
                    ))
                })
                .collect(),
            call: Bytes(call),
        })
    }

    /// For each of the vault's deposits (its number), in the order given:
    /// whether the bridge has credited it. At most 32 at a time.
    fn credited(&self, ids: Vec<u64>) -> Answer<Vec<bool>> {
        if ids.len() > MAX_IDS {
            return Err("at most 32 deposits at a time".to_string());
        }
        Ok(ids.iter().map(|id| ethbridge::is_credited(*id)).collect())
    }

    /// What the Ethereum relay holds that a proof of finality must agree
    /// with; null before the relay is set up. Anybody's to read: all of it
    /// is public on Ethereum. (Another service's rows are not this one's
    /// to open: the relay is ASKED.)
    fn relay(&self) -> Answer<Option<RelayHeld>> {
        let Some(held) = ethrelay::Wrapper::call().findState() else {
            return Ok(None);
        };
        Ok(Some(RelayHeld {
            network: RelayNetwork {
                genesis_root: Hash(held.network.genesis_root),
                genesis_time: held.network.genesis_time,
                forks: held
                    .network
                    .forks
                    .into_iter()
                    .map(|f| RelayFork {
                        epoch: f.epoch,
                        version: ForkVersion(f.version),
                        layout: ForkLayout(f.layout),
                    })
                    .collect(),
            },
            period: held.period,
            current: Hash(held.current),
            next: held.next.map(Hash),
            slot: held.finalized_slot,
            root: Hash(held.finalized_root),
        }))
    }
}

#[cfg(test)]
mod projection_tests {
    use super::*;

    #[test]
    fn batch_borrows_signature_data_and_projects_in_signer_order() {
        let mut example = ethbridge::Batch {
            nonce: 12,
            payments: vec![ethbridge::Paid {
                request: 31,
                token: 7,
                receiver: [5; 20],
                units: 42,
            }],
            payments_hash: [0; 32],
            digest: [8; 32],
            signing_requests: [2, 3, 4],
            signatures: [Some([1; 65]), Some([2; 65]), Some([3; 65])],
            status: 1,
            block: [9; 32],
            made: 30,
            settled: 31,
        };
        let encoded = psio::to_pssz(&example);
        let row = batch_view(&encoded);
        assert!(encoded
            .as_ptr_range()
            .contains(&row.signatures().get(2).get().unwrap().bytes().as_ptr()));
        let signers = [[3; 20], [1; 20], [2; 20]];
        let (public, call) = batch_said(row, &signers, |pair| {
            assert_eq!(pair, &[[2; 65], [3; 65]]);
            vec![]
        });
        assert!(call.is_empty());
        assert_eq!(
            (public.nonce, public.gathered, public.payments[0].units),
            (12, 7, 42)
        );
        assert_eq!(public.signatures[0].0, [2; 65]);
        assert_eq!(public.signatures[1].0, [3; 65]);
        assert!(BatchView::new_strict(&encoded[..encoded.len() - 1]).is_err());
        example.signatures[0] = None;
        example.signatures[1] = None;
        let (waiting, call) = batch_said(batch_view(&psio::to_pssz(&example)), &signers, |_| {
            panic!("one signature cannot execute")
        });
        assert_eq!(waiting.gathered, 4);
        assert!(waiting.signatures.is_empty() && call.is_empty());
    }

    #[test]
    fn request_none_pending_and_complete() {
        assert!(!published(&psio::to_pssz(&None::<signing::HashRequest>)));
        for complete in [false, true] {
            let value = signing::HashRequest {
                id: 1,
                key: 2,
                provider: "alice".parse().unwrap(),
                path: vec![0, 1],
                hash: [0; 32],
                public_key: [0; 33],
                requested_block: 1,
                signature: if complete { vec![2; 64] } else { vec![] },
                complete,
            };
            assert_eq!(published(&psio::to_pssz(&Some(value))), complete);
        }
    }
}
