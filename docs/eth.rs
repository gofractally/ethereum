/// @action requestKeys
/// @brief Request the three custody keys through the signing service before setting up the Ethereum bridge.
/// @param providers Three distinct signing provider accounts in custody order.
/// @auth Only the eth service account may perform this action.
/// @return Key request identifiers in provider order.
fn requestKeys() {}

/// @action init
/// @brief Bind the bridge once to a verified Ethereum vault. The account evidence establishes its deployed code and the configuration evidence establishes its identity and signers.
/// @param chain_id Positive Ethereum chain identifier.
/// @param deployment Nonzero 32-byte deployment identifier.
/// @param vault Nonzero 20-byte Ethereum vault address.
/// @param block The 32 bytes of the retained Ethereum execution block hash.
/// @param account_fact Typed account fact proving the deployed vault code.
/// @param configured_fact Typed receipt fact proving the vault’s Configured event.
/// @param treasury Account receiving the treasury portion of bridge fees.
/// @param batch_size Maximum requests per batch, from 1 through 32.
/// @param withdrawal_fee Fixed withdrawal fee in bridge units for ETH.
/// @auth Only the eth service account may perform this action.
/// @return No value. A failed check aborts the transaction.
fn init() {}

/// @action register
/// @brief Prove a Registered event emitted by the vault to create a local representation of a new coin. Register each contract once.
/// @param block The 32 bytes of the retained Ethereum execution block hash.
/// @param fact Typed receipt fact for the vault’s Registered event.
/// @auth Any sender may publish a valid proof. The service verifies it before changing state.
/// @return The new local token number.
fn register() {}

/// @action deposit
/// @brief Prove a vault Deposit event and credit the designated account after fees. A previously credited deposit cannot be reused.
/// @param block The 32 bytes of the retained Ethereum execution block hash.
/// @param fact Typed receipt fact for the verified deposit.
/// @auth Any sender may publish a valid proof. The service verifies it before changing state.
/// @return No value. A failed check aborts the transaction.
fn deposit() {}

/// @action withdraw
/// @brief Reserve the sender’s available balance to request a payment from the vault. ETH withdrawals also reserve the bridge fee.
/// @param token Local token number assigned to the bridged coin.
/// @param receiver 20-byte Ethereum payout address. The zero address and the vault itself are refused.
/// @param amount Payment amount in units of the local token.
/// @auth The authenticated sender acts for their own account.
/// @return The withdrawal request number.
fn withdraw() {}

/// @action makeBatch
/// @brief Group queued requests in order, including requests for different coins. A partial batch can proceed after five minutes. The preceding batch must be settled.
/// @auth Any sender may advance the bridge subject to the current bridge and relay checks.
/// @return The new batch number.
fn makeBatch() {}

/// @action gather
/// @brief Collect a custody provider’s signature for an outstanding batch.
/// @param batch Identifier of the withdrawal batch.
/// @param signer Index of one signing provider, from 0 through 2.
/// @auth Any sender may advance the bridge subject to the current bridge and relay checks.
/// @return No value. A failed check aborts the transaction.
fn gather() {}

/// @action complete
/// @brief Settle a proven BatchExecuted event after checking the batch number and payment hash. Burn the corresponding local units.
/// @param batch Identifier of the withdrawal batch.
/// @param block The 32 bytes of the retained Ethereum execution block hash.
/// @param fact Typed receipt fact for the vault’s BatchExecuted event.
/// @auth Any sender may publish a valid proof. The service verifies it before changing state.
/// @return No value. A failed check aborts the transaction.
fn complete() {}

/// @action relay
/// @brief Forward an Ethereum finality update or an ancestor backfill under the bridge’s application namespace.
/// @param fact Typed Ethereum fact bound to the verified claim.
/// @param child The 32 bytes of the retained child block hash for a backfill. Omit for an update.
/// @auth Any sender may publish a valid proof. The service verifies it before changing state.
/// @return No value. A failed check aborts the transaction.
fn relay() {}

/// @action getCoin
/// @brief Look up the bridge’s registration for one local token.
/// @param token Local token number assigned to the bridged coin.
/// @auth Public read. No account-specific authority is required.
/// @return The Coin record if registered, otherwise no value.
fn getCoin() {}

/// @action coinOf
/// @brief Resolve an Ethereum contract to its registered local coin.
/// @param contract 20-byte contract address. Use the all-zero address for native ETH.
/// @auth Public read. No account-specific authority is required.
/// @return The matching Coin record, or no value for an unknown contract.
fn coinOf() {}

/// @action cancel
/// @brief Cancel a withdrawal that has not been committed to a batch and return the reserved balance.
/// @param request Number of the withdrawal request.
/// @auth Only the withdrawal owner may cancel it.
/// @return No value. A failed check aborts the transaction.
fn cancel() {}

/// @action clean
/// @brief Prune expired deposit history, finished withdrawals and settled batches after the 548-day retention period. Pending requests remain intact.
/// @param n Requested removal limit, capped at 64 per call.
/// @auth Any sender may request cleanup.
/// @return The number of records removed.
fn clean() {}

/// @action getState
/// @brief Read bridge configuration and status.
/// @auth Public read. No account-specific authority is required.
/// @return The Config record. Calling before initialization aborts.
fn getState() {}

/// @action heldFor
/// @brief Read the amount held by the bridge for one account.
/// @param token Local token number assigned to the bridged coin.
/// @param account Account whose available balance is requested.
/// @auth Only the bridge query service eth+1 may request this balance.
/// @return Amount held in local token units.
fn heldFor() {}
