//! Everything of the plugin that needs no host and is not a query: an
//! Ethereum address as a person writes it, the Ethereum calls the plugin
//! describes but never sends, and the proof steps `prove` publishes.

use crate::api::{self, coin_text, eth, EthCall, WEI_PER_UNIT};
use crate::queries;
use psibase_client_plugin::{Error, Result};

// ---------------------------------------------------------------- addresses

/// An Ethereum address a person typed: 40 hex digits, with or without
/// `0x`. Answers the 40 digits in lower case.
pub fn address(text: &str) -> Result<String> {
    let text = text.trim();
    let hex = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    if hex.len() != 40 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::new("an Ethereum address is 0x and 40 hex digits"));
    }
    Ok(hex.to_lowercase())
}

// ---------------------------------------------------------------- Ethereum calls

/// The selector of the vault's `deposit(uint64)`.
pub const DEPOSIT_SELECTOR: [u8; 4] = [0x13, 0x76, 0x58, 0x38];
/// The selector of the vault's `depositToken(address,uint256,uint64)`: the
/// coin, how much of it in its smallest part, and the recipient.
pub const DEPOSIT_TOKEN_SELECTOR: [u8; 4] = [0x7a, 0x20, 0x32, 0x36];
/// The selector of a coin's own `approve(address,uint256)`: who may take,
/// and how much.
pub const APPROVE_SELECTOR: [u8; 4] = [0x09, 0x5e, 0xa7, 0xb3];
/// The selector of the vault's `register(address)`.
pub const REGISTER_SELECTOR: [u8; 4] = [0x44, 0x20, 0xe4, 0x86];
/// The selector of the vault's `claimFor(address,address)`: the coin (all
/// zeros: ETH) and the recipient.
pub const CLAIM_SELECTOR: [u8; 4] = [0xb4, 0xba, 0x9e, 0x11];
/// The selector of the vault's `claimable(address,address)`: what it
/// keeps of a coin (all zeros: ETH) for an address.
pub const CLAIMABLE_SELECTOR: [u8; 4] = [0xd4, 0x57, 0x0c, 0x1c];

fn open(bridge: &queries::Bridge) -> Result<()> {
    if bridge.paused {
        return Err(Error::new("the bridge is paused"));
    }
    Ok(())
}

/// An address as a call carries it: 32 bytes, the address last.
fn padded(address: &[u8]) -> [u8; 32] {
    let mut word = [0; 32];
    word[32 - address.len().min(20)..].copy_from_slice(&address[..address.len().min(20)]);
    word
}

/// The 20 bytes of an address held as hex digits.
fn address_of(hex: &str) -> Result<[u8; 20]> {
    ethrelay_core::bytes(hex).map_err(|_| Error::new("an Ethereum address is 0x and 40 hex digits"))
}

/// `units` of a coin in the coin's smallest part, as a call carries an
/// amount (32 bytes, the big end first): a unit is 10^(decimals - places)
/// of them. None: more than 256 bits hold.
pub fn smallest(units: u64, coin: &api::Coin) -> Option<[u8; 32]> {
    let mut word = [0u8; 32];
    word[24..].copy_from_slice(&units.to_be_bytes());
    for _ in 0..coin.decimals.saturating_sub(coin.places) {
        let mut carry = 0u16;
        for byte in word.iter_mut().rev() {
            let n = *byte as u16 * 10 + carry;
            *byte = n as u8;
            carry = n >> 8;
        }
        if carry != 0 {
            return None;
        }
    }
    Some(word)
}

/// An amount of a coin in words: with the coin's own places, and what the
/// coin is called here.
pub fn amount_words(units: u64, coin: &api::Coin) -> String {
    format!("{} {}", coin_text(units, coin.places), coin.label)
}

/// The signed-in account's number, as the vault takes a deposit's
/// recipient: the credit can go to nobody else.
fn recipient(user: &str) -> Result<u64> {
    // (The empty name is account 0: nobody.)
    psibase::AccountNumber::from_exact(user)
        .ok()
        .map(|account| account.value)
        .filter(|value| *value != 0)
        .ok_or_else(|| Error::new("a deposit is credited to the account that is signed in"))
}

/// THE DEPOSIT OF `units` OF `coin` for the signed-in account. ETH:
/// `vault.deposit(uint64 recipient)` with the ETH itself. Another coin:
/// `vault.depositToken(address coin, uint256 amount, uint64 recipient)`,
/// which takes the coins the vault was allowed ([`approve_call`]) and
/// carries no ETH.
pub fn deposit_call(
    bridge: &queries::Bridge,
    coin: &api::Coin,
    user: &str,
    units: u64,
) -> Result<EthCall> {
    open(bridge)?;
    let account = recipient(user)?;
    if units == 0 {
        return Err(Error::new("an amount is more than nothing"));
    }
    if coin.contract.is_empty() {
        let mut data = DEPOSIT_SELECTOR.to_vec();
        data.extend_from_slice(&[0; 24]);
        data.extend_from_slice(&account.to_be_bytes());
        return Ok(EthCall {
            chain_id: bridge.chain_id,
            to: bridge.vault.clone(),
            value_wei: (units as u128 * WEI_PER_UNIT).to_string(),
            data,
            text: format!(
                "Deposit {} into the vault, to be credited to {user}",
                eth(units)
            ),
        });
    }
    let amount =
        smallest(units, coin).ok_or_else(|| Error::new("that is more than the coin can count"))?;
    let mut data = DEPOSIT_TOKEN_SELECTOR.to_vec();
    data.extend_from_slice(&padded(&coin.contract));
    data.extend_from_slice(&amount);
    data.extend_from_slice(&[0; 24]);
    data.extend_from_slice(&account.to_be_bytes());
    Ok(EthCall {
        chain_id: bridge.chain_id,
        to: bridge.vault.clone(),
        value_wei: "0".to_string(),
        data,
        text: format!(
            "Deposit {} (the coin at 0x{}) into the vault, to be credited to {user}. The vault takes what it was allowed first.",
            amount_words(units, coin),
            queries::hex(&coin.contract)
        ),
    })
}

/// BEFORE A COIN IS DEPOSITED: the coin's own `approve(address spender,
/// uint256 amount)`, sent to the COIN'S contract, with THE VAULT as the
/// spender and nobody else. ETH needs none.
pub fn approve_call(bridge: &queries::Bridge, coin: &api::Coin, units: u64) -> Result<EthCall> {
    open(bridge)?;
    if coin.contract.is_empty() {
        return Err(Error::new(
            "ETH is deposited with the deposit itself: nothing is allowed first",
        ));
    }
    if units == 0 {
        return Err(Error::new("an amount is more than nothing"));
    }
    let amount =
        smallest(units, coin).ok_or_else(|| Error::new("that is more than the coin can count"))?;
    let mut data = APPROVE_SELECTOR.to_vec();
    data.extend_from_slice(&padded(&address_of(&bridge.vault)?));
    data.extend_from_slice(&amount);
    Ok(EthCall {
        chain_id: bridge.chain_id,
        to: queries::hex(&coin.contract),
        value_wei: "0".to_string(),
        data,
        text: format!(
            "Allow the vault (0x{}) to take {} from you: a call to the coin at 0x{}",
            bridge.vault,
            amount_words(units, coin),
            queries::hex(&coin.contract)
        ),
    })
}

/// BEFORE A NEW ALLOWANCE, WHERE ONE OF ANOTHER AMOUNT IS UNSPENT: the
/// coin's `approve(vault, 0)`. Some coins (Tether among them) refuse to
/// change an allowance that is not nothing, so it is set to nothing first.
pub fn revoke_call(bridge: &queries::Bridge, coin: &api::Coin) -> Result<EthCall> {
    open(bridge)?;
    if coin.contract.is_empty() {
        return Err(Error::new(
            "ETH is deposited with the deposit itself: nothing is allowed first",
        ));
    }
    let mut data = APPROVE_SELECTOR.to_vec();
    data.extend_from_slice(&padded(&address_of(&bridge.vault)?));
    data.extend_from_slice(&[0; 32]);
    Ok(EthCall {
        chain_id: bridge.chain_id,
        to: queries::hex(&coin.contract),
        value_wei: "0".to_string(),
        data,
        text: format!(
            "Set what the vault (0x{}) may take of {} back to nothing: the coin at 0x{} may refuse a new amount otherwise",
            bridge.vault,
            coin.label,
            queries::hex(&coin.contract)
        ),
    })
}

/// BRINGING A COIN OVER: `vault.register(address coin)` for the contract a
/// person gave. `coins`: the bridge's coins as they are held, none of
/// which is registered again.
pub fn register_call(
    bridge: &queries::Bridge,
    coins: &[api::Coin],
    contract: &str,
) -> Result<EthCall> {
    open(bridge)?;
    let contract = address(contract)?;
    let bytes = address_of(&contract)?;
    if bytes == [0; 20] {
        return Err(Error::new(
            "that is no contract: ETH is the bridge's already",
        ));
    }
    if contract == bridge.vault {
        return Err(Error::new("that is the vault itself, not a coin"));
    }
    if let Some(coin) = coins.iter().find(|coin| coin.contract == bytes) {
        return Err(Error::new(format!(
            "the bridge has that coin already: {}",
            coin.label
        )));
    }
    let mut data = REGISTER_SELECTOR.to_vec();
    data.extend_from_slice(&padded(&bytes));
    Ok(EthCall {
        chain_id: bridge.chain_id,
        to: bridge.vault.clone(),
        value_wei: "0".to_string(),
        data,
        text: format!(
            "Register the coin at 0x{contract} with the vault. Anybody may; the vault reads the coin's decimals and supply itself."
        ),
    })
}

/// `vault.execute(...)` for a batch that has two signatures: the call the
/// bridge itself made of them (`call`, bytes). `coins`: the bridge's coins
/// as they are held, by which the batch's payments are summed for the
/// words, each with its own places.
pub fn batch_call(
    bridge: &queries::Bridge,
    coins: &[api::Coin],
    batch: &queries::Batch,
    detail: &queries::BatchDetail,
) -> Result<EthCall> {
    open(bridge)?;
    if batch.status != crate::api::batch_status::OUTSTANDING {
        return Err(Error::new("that batch is settled already"));
    }
    if detail.call.is_empty() {
        return Err(Error::new("that batch does not have two signatures yet"));
    }
    let data = detail.call.clone();
    let recipients = |count: usize| {
        if count == 1 {
            "recipient"
        } else {
            "recipients"
        }
    };
    let (mut sums, mut said) = (Vec::new(), 0usize);
    for coin in coins {
        let (count, total) = batch.of(coin.token);
        if count > 0 {
            said += count as usize;
            sums.push(format!(
                "{} to {count} {}",
                amount_words(total, coin),
                recipients(count as usize)
            ));
        }
    }
    // (What it pays of a coin that is not held here is said plainly, as
    // a count: its amounts cannot be written without the coin.)
    let others = batch.payments.len() - said;
    if others > 0 {
        sums.push(format!(
            "coins not listed here to {others} {}",
            recipients(others)
        ));
    }
    Ok(EthCall {
        chain_id: bridge.chain_id,
        to: bridge.vault.clone(),
        value_wei: "0".to_string(),
        data,
        text: format!("Execute batch {}: {}", batch.nonce, sums.join(", ")),
    })
}

/// `vault.claimFor(address coin, address recipient)` for THE COIN GIVEN
/// (all zeros for ETH) and the recipient: what the vault keeps of that
/// coin for that address is sent on to it.
pub fn claim_call(bridge: &queries::Bridge, coin: &api::Coin, recipient: &str) -> Result<EthCall> {
    open(bridge)?;
    let recipient = address(recipient)?;
    let mut data = CLAIM_SELECTOR.to_vec();
    data.extend_from_slice(&padded(&coin.contract));
    data.extend_from_slice(&padded(&address_of(&recipient)?));
    Ok(EthCall {
        chain_id: bridge.chain_id,
        to: bridge.vault.clone(),
        value_wei: "0".to_string(),
        data,
        text: format!(
            "Send on what the vault keeps of {} for 0x{recipient}",
            coin.label
        ),
    })
}

/// The data of the vault's `claimable(address coin, address recipient)`,
/// which an Ethereum node is asked: what the vault keeps of the coin (all
/// zeros: ETH) for the address.
pub fn claimable(coin: &[u8; 20], recipient: &[u8; 20]) -> Vec<u8> {
    let mut data = CLAIMABLE_SELECTOR.to_vec();
    data.extend_from_slice(&padded(coin));
    data.extend_from_slice(&padded(recipient));
    data
}

/// The bytes hex digits say; none: they are not whole bytes of hex.
pub fn bytes_of(hex: &str) -> Option<Vec<u8>> {
    crate::evm::unhex(hex)
}

// ---------------------------------------------------------------- proofs

/// The chain's verify service that checks Ethereum evidence: the relay's
/// validator. It is the RELAY's, so this plugin never names it in
/// evidence itself (a host takes it only from the relay's own plugin):
/// the relay's plugin attaches a step's proof to the transaction this
/// plugin opens (`ethrelay_client_api`'s `attach`, gofractally/psibase#2954).
pub const VERIFY_SERVICE: &str = ethrelay_client_api::VALIDATOR;
/// The most bytes of one proof and its fact.
pub const MAX_STEP: usize = 262_144;
/// The most bytes of a fact, as the bridge's service takes it.
pub const MAX_FACT: usize = ethrelay_core::MAX_FACT;
const _: () = assert!(MAX_FACT + ethrelay_core::MAX_WITNESS <= MAX_STEP);

/// One proof step, ready to send: the bridge's action and the evidence
/// its transaction carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    /// The bridge's action: `relay`, `register`, `deposit` or `complete`.
    pub method: &'static str,
    /// Its arguments, packed as the service takes them.
    pub args: Vec<u8>,
    /// The typed relay fact: what the action carries, and what
    /// the relay's plugin is handed with the proof.
    pub fact: ethrelay_core::Fact,
    /// The claim the relay's validator (`ethrelay+255`) checks: the fact's commitment, 32 bytes.
    pub claim: ethrelay_core::Hash,
    /// The proof for it: the binary PSSZ witness.
    pub proof: Vec<u8>,
    /// What was published, in words.
    pub text: String,
}

/// Validate the complete typed submission before opening any transaction.
pub fn proofs(steps: Vec<api::ProofStep>, vault: Option<&[u8; 20]>) -> Result<Vec<Proof>> {
    use ethrelay_core::Fact;
    if steps.is_empty() || steps.len() > api::MAX_STEPS {
        return Err(Error::new("invalid number of Ethereum proof steps"));
    }
    let mut remaining = api::MAX_PROOF_BYTES;
    steps.into_iter().enumerate().map(|(index, step)| {
        if matches!(&step.fact, Fact::Bootstrap(_) | Fact::Account(_)) {
            return Err(Error::new("only the operator can publish setup proofs"));
        }
        if !ethrelay_core::wire::matches_fact(&step.fact, &step.proof).map_err(Error::new)? {
            return Err(Error::new("the witness is not of the fact's kind"));
        }
        let proof = packed_step(step.fact, step.proof, step.block, step.batch, step.child, vault)
            .map_err(|e| Error::new(format!("step {}: {}", index + 1, e.text())))?;
        remaining = remaining.checked_sub(proof.proof.len() + proof.args.len())
            .ok_or_else(|| Error::new("Ethereum proof submission exceeds the size limit"))?;
        Ok(proof)
    }).collect()
}

fn registered_topic() -> ethrelay_core::Hash {
    ethrelay_core::keccak(ethbridge_core::REGISTERED.as_bytes())
}

/// A registration is identified by the typed topic, never by scanning a file or witness.
pub fn may_register(steps: &[api::ProofStep]) -> bool {
    let topic = registered_topic();
    steps.iter().any(|s| s.batch.is_none() && matches!(&s.fact,
        ethrelay_core::Fact::Receipt(log) if log.topics.first() == Some(&topic)))
}

/// The internal path receives bytes once. The relay claim binds exactly the
/// structured fact carried in the bridge action. Only file imports use JSON.
pub(crate) fn packed_step(
    fact: ethrelay_core::Fact,
    proof: Vec<u8>,
    block: Option<ethrelay_core::Hash>,
    batch: Option<u64>,
    child: Option<ethrelay_core::Hash>,
    vault: Option<&[u8; 20]>,
) -> Result<Proof> {
    use ethrelay_core::Fact;
    if proof.len() > ethrelay_core::MAX_WITNESS {
        return Err(Error::new("Ethereum witness size limit"));
    }
    // checked_commitment enforces MAX_FACT while packing. Together these
    // two limits also bound MAX_STEP, without serializing the fact twice.
    let claim = fact.checked_commitment().map_err(Error::new)?;
    let carried = format!(
        "a proof of {} bytes, checked by {VERIFY_SERVICE}",
        proof.len()
    );
    let (method, args, text) = match &fact {
        Fact::Update(update) => {
            if block.is_some() || batch.is_some() || child.is_some() {
                return Err(Error::new(
                    "a finality update names no block, batch or child",
                ));
            }
            // The service's `relay(fact: Fact, child: Option<Hash>)`.
            (
                "relay",
                psio::to_pssz(&(&fact, None::<ethrelay_core::Hash>)),
                format!(
                    "Ethereum finality published: slot {} ({carried})",
                    update.finalized_slot
                ),
            )
        }
        Fact::Header(header) => {
            if block.is_some() || batch.is_some() {
                return Err(Error::new("a block header names no block or batch"));
            }
            (
                "relay",
                psio::to_pssz(&(&fact, child)),
                format!(
                    "Ethereum block {} published ({carried})",
                    header.block_number
                ),
            )
        }
        _ => {
            if child.is_some() {
                return Err(Error::new("a receipt names no child"));
            }
            let block = block.ok_or_else(|| {
                Error::new("a receipt's proof names the Ethereum block it is in")
            })?;
            let registered = matches!(&fact, Fact::Receipt(log)
                if log.topics.first() == Some(&registered_topic()));
            match (batch, &fact) {
                // The service's `complete(batch: u64, block: Hash, fact: Fact)`.
                (Some(batch), _) => (
                    "complete",
                    psio::to_pssz(&(batch, block, &fact)),
                    format!("Batch {batch}'s execution on Ethereum published ({carried})"),
                ),
                // The service's `register(block: Hash, fact: Fact)`.
                (None, Fact::Receipt(log)) if registered => {
                    let vault = vault.ok_or_else(|| {
                        Error::new(
                            "a coin's registration is the vault's to say, and the bridge is not set up here",
                        )
                    })?;
                    let coin = ethbridge_core::registered(log, vault).map_err(|why| {
                        Error::new(format!(
                            "this is not the vault's registration of a coin ({why}): nothing was published"
                        ))
                    })?;
                    (
                        "register",
                        psio::to_pssz(&(block, &fact)),
                        format!(
                            "The vault's registration of the coin at 0x{} published ({carried})",
                            queries::hex(&coin.coin)
                        ),
                    )
                }
                // The service's `deposit(block: Hash, fact: Fact)`.
                (None, _) => (
                    "deposit",
                    psio::to_pssz(&(block, &fact)),
                    format!("Deposit proof published ({carried})"),
                ),
            }
        }
    };
    Ok(Proof {
        method,
        args,
        fact,
        claim,
        proof,
        text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_forty_hex_digits() {
        assert_eq!(
            address("0xAbCDEFabcdefABCDEF0123456789abcdefABCDEF").unwrap(),
            "abcdefabcdefabcdef0123456789abcdefabcdef"
        );
        assert!(address("abcdefabcdefabcdef0123456789abcdefabcdef").is_ok());
        for bad in [
            "",
            "0x",
            "0x123",
            "0xZZcdefabcdefabcdef0123456789abcdefabcdef",
            "abcdefabcdefabcdef0123456789abcdefabcdef00",
        ] {
            assert!(address(bad).is_err(), "{bad}");
        }
    }

    fn bridge() -> queries::Bridge {
        queries::Bridge {
            chain_id: 1337,
            vault: "ab".repeat(20),
            paused: false,
            fee_bps: 10,
            publisher_bps: 5000,
            withdrawal_fee: 1000,
            batch_size: 1,
            treasury: "treasury".to_string(),
            signers: vec![],
            batch: None,
        }
    }

    /// ETH, as the plugin shows it (its token is 7 here).
    fn ether() -> api::Coin {
        api::Coin {
            token: 7,
            name: Some("eth".to_string()),
            label: "eth".to_string(),
            contract: vec![],
            decimals: 18,
            places: 8,
            ..Default::default()
        }
    }

    /// A coin of six places whose token (9) the bridge's account named.
    fn tether() -> api::Coin {
        api::Coin {
            token: 9,
            name: Some("usdt".to_string()),
            label: "eth.usdt".to_string(),
            contract: vec![0xc0; 20],
            decimals: 6,
            places: 6,
            said: Some("USDT".to_string()),
            ..Default::default()
        }
    }

    /// A coin of 18 decimals counted here in eight places, not named yet
    /// (its token is 11), whose contract calls itself "USDT" too.
    fn unnamed() -> api::Coin {
        api::Coin {
            token: 11,
            name: None,
            label: "eth.#11".to_string(),
            contract: vec![0xd1; 20],
            decimals: 18,
            places: 8,
            said: Some("USDT".to_string()),
            ..Default::default()
        }
    }

    #[test]
    fn the_selectors_are_the_vaults_functions_and_the_coins_approve() {
        let selector = |signature: &str| -> [u8; 4] {
            ethrelay_core::keccak(signature.as_bytes())[..4]
                .try_into()
                .unwrap()
        };
        assert_eq!(selector("deposit(uint64)"), DEPOSIT_SELECTOR);
        assert_eq!(
            selector("depositToken(address,uint256,uint64)"),
            DEPOSIT_TOKEN_SELECTOR
        );
        assert_eq!(selector("approve(address,uint256)"), APPROVE_SELECTOR);
        assert_eq!(selector("register(address)"), REGISTER_SELECTOR);
        assert_eq!(selector("claimFor(address,address)"), CLAIM_SELECTOR);
        assert_eq!(selector("claimable(address,address)"), CLAIMABLE_SELECTOR);
    }

    #[test]
    fn the_deposit_names_the_signed_in_account_and_an_exact_value() {
        let call = deposit_call(&bridge(), &ether(), "alicesmith", 10_000_000).unwrap();
        assert_eq!(
            (call.chain_id, call.to.as_str()),
            (1337, "ab".repeat(20).as_str())
        );
        assert_eq!(call.value_wei, "100000000000000000");
        let alicesmith = psibase::AccountNumber::from_exact("alicesmith")
            .unwrap()
            .value;
        assert_eq!(call.data.len(), 36);
        assert_eq!(call.data[..4], DEPOSIT_SELECTOR);
        assert_eq!(call.data[4..28], [0; 24]);
        assert_eq!(call.data[28..], alicesmith.to_be_bytes());
        assert!(call.text.contains("0.10000000 ETH") && call.text.contains("alicesmith"));
        // Nobody signed in, nothing, and a stopped bridge: refused.
        assert!(deposit_call(&bridge(), &ether(), "", 1).is_err());
        assert!(deposit_call(&bridge(), &ether(), "alicesmith", 0).is_err());
        let stopped = queries::Bridge {
            paused: true,
            ..bridge()
        };
        assert!(deposit_call(&stopped, &ether(), "alicesmith", 1).is_err());
    }

    /// A coin is moved in by two calls: the coin's own `approve`, whose
    /// spender is THE VAULT, then the vault's `depositToken`, which names
    /// the coin, the amount in the coin's smallest part and the signed-in
    /// account. Neither carries ETH.
    ///
    /// The faults this catches: the approve call naming another spender
    /// than the vault (whoever that is could then take the coins), or
    /// sent to the vault instead of the coin; the deposit naming another
    /// coin or another account; an amount in units where the contract
    /// counts its smallest part (a coin of 18 decimals and eight places
    /// would move 10^10 times less), and the words written with ETH's
    /// places or under the contract's own symbol.
    #[test]
    fn a_coin_is_moved_in_by_allowing_the_vault_and_then_depositing() {
        let (vault, alicesmith) = (
            [0xab; 20],
            psibase::AccountNumber::from_exact("alicesmith")
                .unwrap()
                .value,
        );
        // 2.5 of a coin of six places: 2,500,000 units, and as many of
        // its smallest part.
        let allow = approve_call(&bridge(), &tether(), 2_500_000).unwrap();
        assert_eq!(allow.to, "c0".repeat(20), "sent to the coin's contract");
        assert_eq!((allow.chain_id, allow.value_wei.as_str()), (1337, "0"));
        assert_eq!(allow.data.len(), 4 + 32 + 32);
        assert_eq!(allow.data[..4], APPROVE_SELECTOR);
        assert_eq!(allow.data[4..16], [0; 12]);
        assert_eq!(allow.data[16..36], vault, "the spender is the vault");
        assert_eq!(allow.data[36..60], [0; 24]);
        assert_eq!(allow.data[60..], 2_500_000u64.to_be_bytes());
        assert_eq!(
            allow.text,
            format!(
                "Allow the vault (0x{}) to take 2.500000 eth.usdt from you: a call to the coin at 0x{}",
                "ab".repeat(20),
                "c0".repeat(20)
            )
        );
        let deposit = deposit_call(&bridge(), &tether(), "alicesmith", 2_500_000).unwrap();
        assert_eq!(deposit.to, "ab".repeat(20), "sent to the vault");
        assert_eq!(deposit.value_wei, "0", "no ETH goes with a coin");
        assert_eq!(deposit.data.len(), 4 + 3 * 32);
        assert_eq!(deposit.data[..4], DEPOSIT_TOKEN_SELECTOR);
        assert_eq!(deposit.data[4..16], [0; 12]);
        assert_eq!(deposit.data[16..36], [0xc0; 20], "the coin");
        assert_eq!(deposit.data[36..60], [0; 24]);
        assert_eq!(deposit.data[60..68], 2_500_000u64.to_be_bytes());
        assert_eq!(deposit.data[68..92], [0; 24]);
        assert_eq!(deposit.data[92..], alicesmith.to_be_bytes());
        assert!(
            deposit.text.starts_with(&format!(
                "Deposit 2.500000 eth.usdt (the coin at 0x{}) into the vault, to be credited to alicesmith",
                "c0".repeat(20)
            )),
            "{}",
            deposit.text
        );
        // A coin of 18 decimals counted in eight places: a unit is 10^10
        // of its smallest part, and the words have eight places. The
        // contract's own symbol ("USDT") is nowhere in them.
        let allow = approve_call(&bridge(), &unnamed(), 150_000_000).unwrap();
        assert_eq!(allow.data[16..36], vault);
        assert_eq!(allow.data[36..], word_of(1_500_000_000_000_000_000));
        assert!(allow.text.contains("1.50000000 eth.#11"), "{}", allow.text);
        assert!(!allow.text.contains("USDT"), "{}", allow.text);
        let deposit = deposit_call(&bridge(), &unnamed(), "alicesmith", 150_000_000).unwrap();
        assert_eq!(deposit.data[16..36], [0xd1; 20]);
        assert_eq!(deposit.data[36..68], word_of(1_500_000_000_000_000_000));
        assert!(!deposit.text.contains("USDT"), "{}", deposit.text);
        // ETH is allowed nothing; nothing, nobody and a stopped bridge
        // are refused.
        assert!(approve_call(&bridge(), &ether(), 1).is_err());
        assert!(approve_call(&bridge(), &tether(), 0).is_err());
        assert!(deposit_call(&bridge(), &tether(), "", 1).is_err());
        assert!(deposit_call(&bridge(), &tether(), "alicesmith", 0).is_err());
        let stopped = queries::Bridge {
            paused: true,
            ..bridge()
        };
        assert!(approve_call(&stopped, &tether(), 1).is_err());
        // More than 256 bits hold: refused, not cut.
        let huge = api::Coin {
            decimals: 77,
            places: 0,
            ..tether()
        };
        assert!(approve_call(&bridge(), &huge, u64::MAX).is_err());
        assert!(approve_call(&bridge(), &huge, 1).is_ok());
    }

    /// 32 bytes of a number, the big end first.
    fn word_of(n: u128) -> [u8; 32] {
        let mut word = [0; 32];
        word[16..].copy_from_slice(&n.to_be_bytes());
        word
    }

    /// The faults this catches: a registration call for the vault's own
    /// address, for ETH, for a coin the bridge has already, and for what
    /// is no address; and the call naming another contract than the one
    /// the person gave.
    #[test]
    fn bringing_a_coin_over_is_the_vaults_register_for_the_contract_given() {
        let coins = [ether(), tether()];
        let call = register_call(&bridge(), &coins, &format!("0x{}", "D1".repeat(20))).unwrap();
        assert_eq!(
            (call.to.as_str(), call.value_wei.as_str()),
            ("ab".repeat(20).as_str(), "0")
        );
        assert_eq!(call.data.len(), 4 + 32);
        assert_eq!(call.data[..4], REGISTER_SELECTOR);
        assert_eq!(call.data[4..16], [0; 12]);
        assert_eq!(call.data[16..], [0xd1; 20]);
        assert!(call.text.contains(&format!("0x{}", "d1".repeat(20))));
        for (bad, why) in [
            ("0x12".to_string(), "40 hex digits"),
            (
                format!("0x{}", "00".repeat(20)),
                "ETH is the bridge's already",
            ),
            (format!("0x{}", "ab".repeat(20)), "the vault itself"),
            (
                format!("0x{}", "c0".repeat(20)),
                "has that coin already: eth.usdt",
            ),
        ] {
            let refused = register_call(&bridge(), &coins, &bad).unwrap_err();
            assert!(refused.text().contains(why), "{bad}: {}", refused.text());
        }
        let stopped = queries::Bridge {
            paused: true,
            ..bridge()
        };
        assert!(register_call(&stopped, &coins, &"d1".repeat(20)).is_err());
    }

    /// The fault this catches: a claim call for another coin than the one
    /// kept (ETH's zeros where a coin was kept, or one coin's contract
    /// for another): the vault would send on nothing, or something else.
    #[test]
    fn collecting_names_the_coin_kept_and_its_recipient() {
        let to = format!("0x{}", "CD".repeat(20));
        let claim = claim_call(&bridge(), &ether(), &to).unwrap();
        assert_eq!(claim.value_wei, "0");
        // (The coin, which is ETH: all zeros; then the recipient.)
        assert_eq!(claim.data.len(), 4 + 32 + 32);
        assert_eq!(claim.data[..4], CLAIM_SELECTOR);
        assert_eq!(claim.data[4..48], [0; 44]);
        assert_eq!(claim.data[48..], [0xcd; 20]);
        assert!(claim.text.contains("of eth for 0x"), "{}", claim.text);
        assert!(claim_call(&bridge(), &ether(), "0x12").is_err());
        // A coin: its own contract, and no other's.
        let claim = claim_call(&bridge(), &tether(), &to).unwrap();
        assert_eq!(claim.to, "ab".repeat(20), "sent to the vault");
        assert_eq!(claim.data[..4], CLAIM_SELECTOR);
        assert_eq!(claim.data[4..16], [0; 12]);
        assert_eq!(claim.data[16..36], [0xc0; 20], "the coin kept");
        assert_eq!(claim.data[36..48], [0; 12]);
        assert_eq!(claim.data[48..], [0xcd; 20]);
        assert!(claim.text.contains("of eth.usdt for 0x"), "{}", claim.text);
        let claim = claim_call(&bridge(), &unnamed(), &to).unwrap();
        assert_eq!(claim.data[16..36], [0xd1; 20]);
        assert!(!claim.text.contains("USDT"), "{}", claim.text);
        // What a node is asked: the same coin and address.
        let asked = claimable(&[0xc0; 20], &[0xcd; 20]);
        assert_eq!(asked[..4], CLAIMABLE_SELECTOR);
        assert_eq!(asked[16..36], [0xc0; 20]);
        assert_eq!(asked[48..], [0xcd; 20]);
    }

    /// The faults this catches: a batch's words summing one coin's units
    /// into another's, or writing a coin's sum with ETH's places.
    #[test]
    fn executing_a_batch_says_what_it_pays_coin_by_coin() {
        // (ETH's token is 7 here; 9 is the coin of six places.)
        let coins = [ether(), tether()];
        let pays = |token: u32, units: u64| queries::Payment {
            token,
            receiver: "cd".repeat(20),
            units,
        };
        let batch = queries::Batch {
            nonce: 4,
            status: 0,
            gathered: 0b011,
            made: 1_700_000_000,
            settled: 0,
            block: String::new(),
            digest: "11".repeat(32),
            payments: vec![pays(7, 300_000), pays(7, 500_000)],
            signatures: vec!["51".repeat(65), "52".repeat(65)],
        };
        let detail = queries::BatchDetail {
            batch: batch.clone(),
            published: vec![true, true, false],
            call: vec![0, 0xff, 0x10],
        };
        let call = batch_call(&bridge(), &coins, &batch, &detail).unwrap();
        assert_eq!(
            (call.data, call.value_wei.as_str()),
            (vec![0, 0xff, 0x10], "0")
        );
        assert_eq!(call.text, "Execute batch 4: 0.00800000 eth to 2 recipients");
        let one = queries::Batch {
            payments: vec![pays(7, 800_000)],
            ..batch.clone()
        };
        assert_eq!(
            batch_call(&bridge(), &coins, &one, &detail).unwrap().text,
            "Execute batch 4: 0.00800000 eth to 1 recipient"
        );
        // Each coin's sum is its own, with its own places.
        let mixed = queries::Batch {
            payments: vec![pays(9, 5_000_000), pays(7, 800_000), pays(9, 1)],
            ..batch.clone()
        };
        assert_eq!(
            batch_call(&bridge(), &coins, &mixed, &detail).unwrap().text,
            "Execute batch 4: 0.00800000 eth to 1 recipient, 5.000001 eth.usdt to 2 recipients"
        );
        // A payment of a coin that is not held here is counted, and its
        // amount is in no coin's sum.
        let other = queries::Batch {
            payments: vec![pays(9, 5_000_000), pays(12, 77)],
            ..batch.clone()
        };
        assert_eq!(
            batch_call(&bridge(), &coins, &other, &detail).unwrap().text,
            "Execute batch 4: 5.000000 eth.usdt to 1 recipient, coins not listed here to 1 recipient"
        );
        // Not two signatures yet, and settled already: refused.
        let unsigned = queries::BatchDetail {
            call: Vec::new(),
            ..detail.clone()
        };
        assert!(batch_call(&bridge(), &coins, &batch, &unsigned).is_err());
        let settled = queries::Batch {
            status: 1,
            ..batch.clone()
        };
        assert!(batch_call(&bridge(), &coins, &settled, &detail).is_err());
    }
}
