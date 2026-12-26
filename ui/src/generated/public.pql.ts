// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type PublicVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface PublicData {
  /**
   * The bridge: its token, the Ethereum network and the vault it is
   * bound to, whether it is stopped, its fees, its batch size, its
   * treasury and the vault's three signers (its terms); and what is in
   * the vault, what of it is locked for withdrawals, and the one batch
   * outstanding (its totals). Null where the bridge is not set up on
   * this network. Anybody's to see. Answered again when the bridge is
   * set up and each time a deposit, a withdrawal, a cancellation or a
   * batch moves a total (the service says its terms and its totals to
   * everybody, whole; no read).
   */
  bridge: {
    /** The Ethereum network the vault is on. */
    chainId: bigint;
    /** The vault's address there (40 hex digits, no `0x`). */
    vault: string;
    /** The bridge is stopped: it takes no deposit proof and no withdrawal. */
    paused: boolean;
    /** The share of a deposit kept as its fee, in hundredths of a percent. */
    feeBps: number;
    /**
     * The share of that fee paid to whoever published the deposit's
     * proof, in hundredths of a percent; the rest is the treasury's.
     */
    publisherBps: number;
    /**
     * What a withdrawal of ETH costs, in units of ETH. A withdrawal of
     * another coin costs nothing here.
     */
    withdrawalFee: bigint;
    /**
     * How many queued withdrawals make a batch at once (fewer wait five
     * minutes).
     */
    batchSize: number;
    /** The account the bridge's fees are held for. */
    treasury: string;
    /** The vault's three signers, two of whom must sign a batch. */
    signers: {
      /** 0, 1 or 2. */
      index: number;
      /** The signing provider whose key it is. */
      provider: string;
      /** The key's Ethereum address (40 hex digits, no `0x`). */
      address: string;
    }[];
    /** The one batch outstanding; null: none is. */
    batch: bigint | null;
  } | null;
  /**
   * The bridge's coins, by their tokens (ETH, the first made, is
   * first; at most 50): each with its token, what the token is CALLED
   * (`name`, the token service's word, null until its token is named;
   * `label`, what a view shows), its contract on Ethereum, the
   * decimals the contract said and the places an amount has here, what
   * is in the vault of it and what of that is locked. `said` (what the
   * contract calls itself, a stranger's word) is answered to this
   * app's own view alone, from the account's own wallet's list here;
   * everything else is anybody's to see. Null until the bridge is
   * read; empty where it is not set up. Answered again when the vault's
   * registration of a coin is proven and each time a deposit, a
   * withdrawal, a cancellation or a batch moves a coin's count (the
   * service says the coin to everybody, whole; no read); when the
   * wallet's app says what a token is called (as a token is named);
   * and when the person changes their wallet's list of coins.
   */
  coins: {
    /**
     * The coin's token on this network: what is held, sent and withdrawn
     * here, and what an intent names the coin by.
     */
    token: number;
    /**
     * THE TOKEN'S NAME AS THE TOKEN SERVICE SAYS IT (`eth`, `usdt`),
     * asked of the wallet's app for every coin in one request. Null: the
     * token has no name yet (anyone may bring a coin over, and only the
     * bridge's account names its token), or the wallet's app has not said
     * (nobody is signed in). NEVER what the coin's contract calls itself.
     */
    name: string | null;
    /**
     * What the coin is called here, for a view to show as it is: the
     * wallet's app's word for the token (`eth`, `eth.usdt`), and
     * `eth.#7`, by the token's number, until the token is named.
     */
    label: string;
    /**
     * The coin's contract on Ethereum: its 20 bytes. WHAT THE COIN IS,
     * whatever it is called. Empty for ETH, which has none.
     */
    contract: Uint8Array;
    /**
     * How many decimal places an amount of its token has HERE (at most
     * 8): a unit is 10^-places of a coin. What a view writes an amount of
     * this coin with.
     */
    places: number;
    /** The units of it in the vault. */
    reserve: bigint;
    /** Of them, locked for withdrawals asked for and not yet paid. */
    locked: bigint;
    /**
     * What the bridge charges for one withdrawal of this coin, in its own
     * units, taken with the amount: the bridge's withdrawal fee for ETH,
     * nothing for another coin. (What `withdraw` adds to the amount.)
     */
    withdrawalFee: bigint;
    /**
     * WHAT THE CONTRACT SAYS its symbol is (`symbol()`): A STRANGER'S
     * WORD, never the coin's name, to be shown in quotes as the
     * contract's own claim beside its address (any contract may say
     * "USDT"). As the account's own wallet here read it when the person
     * put the coin on their list; null: the plugin holds none, or the
     * contract said none. Always null for ETH.
     */
    said: string | null;
  }[] | null;
  /**
   * The batches of withdrawals, the newest first (at most 20): each
   * with its number, whether it is settled, which signers' signatures
   * are gathered, whether its call can be sent to the vault, how many
   * payments it makes and what it pays coin by coin (`sums`), and the
   * Ethereum block whose proof settled it. Anybody's to see: a batch
   * is what the vault is asked to pay, public on Ethereum. Answered
   * again when a batch is made, a signature gathered, and a batch's
   * execution proven (the service says the batch to everybody, whole;
   * no read).
   */
  batches: {
    /** The batch's number: the vault executes them in order. */
    nonce: bigint;
    /** 0 outstanding; 1 settled ([`batch_status`]). */
    status: number;
    /** Bit `i` is set when signer `i`'s signature is gathered. */
    gathered: number;
    /** What it pays coin by coin, by the coins' tokens (ETH is first). */
    sums: {
      /** The coin. */
      coin: {
        /**
         * What the coin is called here, for a view to show as it is: the
         * wallet's app's word for the token (`eth`, `eth.usdt`), and
         * `eth.#7`, by the token's number, until the token is named.
         */
        label: string;
        /**
         * How many decimal places an amount of its token has HERE (at most
         * 8): a unit is 10^-places of a coin. What a view writes an amount of
         * this coin with.
         */
        places: number;
      };
      /** Their sum, in the coin's units. */
      total: bigint;
    }[];
    /** The Ethereum block whose proof settled it; empty before. */
    block: string;
  }[] | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(publicArtifact, { scalars })`). */
export const publicArtifact =
  "cHFsYQFYAAAAcAEAACgAAAABEA4AAQACAAMABAAFAAYABwAIAAkQAwAAAAEAAgAMAAIQCQAAAAEAAgADAAUABgAHAAgACQAEEAsAAAABAAIABRAFAAAQAgACAAUAAgAGAH7Sy2Ik0Mv8MwcAAHsiayI6WyJicmlkZ2UiLCJjaGFpbklkIiwidmF1bHQiLCJwYXVzZWQiLCJmZWVCcHMiLCJwdWJsaXNoZXJCcHMiLCJ3aXRoZHJhd2FsRmVlIiwiYmF0Y2hTaXplIiwidHJlYXN1cnkiLCJzaWduZXJzIiwiaW5kZXgiLCJwcm92aWRlciIsImFkZHJlc3MiLCJiYXRjaCIsImNvaW5zIiwidG9rZW4iLCJuYW1lIiwibGFiZWwiLCJjb250cmFjdCIsInBsYWNlcyIsInJlc2VydmUiLCJsb2NrZWQiLCJ3aXRoZHJhd2FsRmVlIiwic2FpZCIsImJhdGNoZXMiLCJub25jZSIsInN0YXR1cyIsImdhdGhlcmVkIiwic3VtcyIsImNvaW4iLCJsYWJlbCIsInBsYWNlcyIsInRvdGFsIiwiYmxvY2siXSwidSI6WzAsMiwzLDQsNSw2LDcsOCw5LDEwLDEyLDEzLDE0LDE1LDE2LDE4LDE5LDIwLDIxLDIyLDIzLDI0LDI1LDI2LDI3LDI5LDMwLDMxLDMyLDM0LDM2LDM3LDM4LDM5XSwicCI6WzEwLDUsMTEsOSwxMiw5LDEzLDksMTQsOSwxNSw5LDE2LDksMTcsOSwxOCw5LDE5LDksMjAsMTMsMjEsMTMsMjIsMTMsMjQsOSwyNiw1LDI3LDksMjgsOSwyOSw5LDMwLDksMzEsOSwzMiw5LDMzLDksMzQsOSwzNSw5LDM3LDUsMzgsOSwzOSw5LDQwLDksNDEsOSw0MiwxMyw0MywxNyw0NCwxNyw0NiwxMyw0OCw5XSwidiI6W10sIm4iOlt7ImsiOiJyIiwidyI6NCwibSI6W1siYnJpZGdlIiwxLC0xLDFdLFsiY29pbnMiLDExLC0xLDFdLFsiYmF0Y2hlcyIsMTksLTEsMV1dLCJoIjoxfSx7ImsiOiJvIiwidCI6MiwieiI6MX0seyJrIjoibyIsInQiOjN9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJjaGFpbklkIiw0LDgsMF0sWyJ2YXVsdCIsNSwtMSwwXSxbInBhdXNlZCIsNiwxLDBdLFsiZmVlQnBzIiw3LDQsMF0sWyJwdWJsaXNoZXJCcHMiLDcsNCwwXSxbIndpdGhkcmF3YWxGZWUiLDQsOCwwXSxbImJhdGNoU2l6ZSIsNyw0LDBdLFsidHJlYXN1cnkiLDUsLTEsMF0sWyJzaWduZXJzIiw4LC0xLDBdLFsiYmF0Y2giLDEwLC0xLDFdXSwiaCI6MX0seyJrIjoiaSIsInMiOjh9LHsiayI6InMifSx7ImsiOiJiIn0seyJrIjoiaSIsInMiOjR9LHsiayI6ImwiLCJ0Ijo5LCJ3Ijo0LCJmIjotMX0seyJrIjoiciIsInciOjQsIm0iOltbImluZGV4Iiw3LDQsMF0sWyJwcm92aWRlciIsNSwtMSwwXSxbImFkZHJlc3MiLDUsLTEsMF1dLCJoIjoxfSx7ImsiOiJvIiwidCI6NH0seyJrIjoibyIsInQiOjEyfSx7ImsiOiJvIiwidCI6MTMsInoiOjF9LHsiayI6ImwiLCJ0IjoxNCwidyI6NCwiZiI6LTF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJ0b2tlbiIsNyw0LDBdLFsibmFtZSIsMTUsLTEsMV0sWyJsYWJlbCIsNSwtMSwwXSxbImNvbnRyYWN0IiwxNiwtMSwwXSxbInBsYWNlcyIsMTcsMSwwXSxbInJlc2VydmUiLDQsOCwwXSxbImxvY2tlZCIsNCw4LDBdLFsid2l0aGRyYXdhbEZlZSIsNCw4LDBdLFsic2FpZCIsMTgsLTEsMV1dLCJoIjoxfSx7ImsiOiJvIiwidCI6NSwieiI6MX0seyJrIjoieSJ9LHsiayI6ImkiLCJzIjoxfSx7ImsiOiJvIiwidCI6NSwieiI6MX0seyJrIjoibyIsInQiOjIwfSx7ImsiOiJvIiwidCI6MjEsInoiOjF9LHsiayI6ImwiLCJ0IjoyMiwidyI6NCwiZiI6LTF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJub25jZSIsNCw4LDBdLFsic3RhdHVzIiwxNywxLDBdLFsiZ2F0aGVyZWQiLDE3LDEsMF0sWyJzdW1zIiwyMywtMSwwXSxbImJsb2NrIiw1LC0xLDBdXSwiaCI6MX0seyJrIjoibCIsInQiOjI0LCJ3Ijo0LCJmIjotMX0seyJrIjoiciIsInciOjQsIm0iOltbImNvaW4iLDI1LC0xLDBdLFsidG90YWwiLDQsOCwwXV0sImgiOjF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJsYWJlbCIsNSwtMSwwXSxbInBsYWNlcyIsMTcsMSwwXV0sImgiOjF9XSwiZCI6MCwiaCI6MTcyOTY3OTI1Nn0=";

/**
 * The query, prepared:
 *
 *     # What is everybody's: the bridge's terms; its coins, each with what it is
 *     # called (`label`; `name` is the token service's word, null until its token
 *     # is named), its contract, and what is in the vault and locked of it
 *     # (`said`, what a coin's contract calls itself, is a stranger's word: shown
 *     # in quotes as the contract's own claim, never as the coin's name); and the
 *     # batches (which signatures each has, what it pays coin by coin, and the
 *     # Ethereum block that settled it). The Bridge and About screens, and the
 *     # sheets of the Bridge screen.
 *     {
 *         bridge {
 *             chainId
 *             vault
 *             paused
 *             feeBps
 *             publisherBps
 *             withdrawalFee
 *             batchSize
 *             treasury
 *             signers {
 *                 index
 *                 provider
 *                 address
 *             }
 *             batch
 *         }
 *         coins {
 *             token
 *             name
 *             label
 *             contract
 *             places
 *             reserve
 *             locked
 *             withdrawalFee
 *             said
 *         }
 *         batches {
 *             nonce
 *             status
 *             gathered
 *             sums {
 *                 coin {
 *                     label
 *                     places
 *                 }
 *                 total
 *             }
 *             block
 *         }
 *     }
 */
export const publicQuery: PqlTypedQuery<PublicVariables, PublicData> = /* @__PURE__ */ pqlQuery(publicArtifact);
