// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type MineVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface MineData {
  /**
   * The account this answer is of: who is signed in where the plugin
   * runs; empty for nobody. FOR THIS APP'S OWN VIEW: asked by anybody
   * else, this field fails. A view that shows what is one account's
   * (`mine`) selects it with what it shows, and shows nothing of an
   * answer that names another.
   */
  user: string | null;
  /**
   * What is the signed-in account's own at the bridge: what the bridge
   * holds for it of each coin (`held`, one entry for each of the
   * bridge's coins), its credited deposits (the newest first, at most
   * 50) and its withdrawals, whatever became of them (the newest
   * first, at most 50), each with its coin, and what the vault keeps
   * for the addresses its paid withdrawals went to (`kept`, as an
   * Ethereum node last said). Nobody signed in: nothing held, no rows.
   * FOR THIS APP'S OWN VIEW: asked by anybody else, this field fails.
   * Answered again when a deposit of the account's is credited and as
   * a withdrawal of its own is asked for, cancelled, put into a batch
   * or paid, here or on another device (the service says each to the
   * account, whole; no read); at once, marked `pending`, when the user
   * asks for or cancels one here; `held` follows the wallet's word on
   * what this app holds for the account of each coin, as it changes;
   * `kept` changes only when a view calls `wallet_read`.
   */
  mine: {
    /**
     * What the bridge holds for the account of each of the bridge's
     * coins (the first 50, by their tokens: ETH is first), nothing held
     * included.
     */
    held: {
      /** The coin. */
      coin: {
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
        /**
         * WHAT THE CONTRACT SAYS its symbol is (`symbol()`): A STRANGER'S
         * WORD, never the coin's name, to be shown in quotes as the
         * contract's own claim beside its address (any contract may say
         * "USDT"). As the account's own wallet here read it when the person
         * put the coin on their list; null: the plugin holds none, or the
         * contract said none. Always null for ETH.
         */
        said: string | null;
      };
      /**
       * In the coin's units: what a withdrawal of the coin is taken from,
       * and the account's to take into its own balance.
       */
      amount: bigint;
    }[];
    /**
     * Its credited deposits, the newest (the vault's highest number)
     * first: at most 50.
     */
    deposits: {
      /** The vault's number of the deposit. */
      id: bigint;
      /** The coin deposited. */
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
      /** What was deposited, in the coin's units. */
      amount: bigint;
      /** What of it is held for the account. */
      credited: bigint;
    }[];
    /**
     * Its withdrawals, whatever became of them, the newest first: at
     * most 50.
     */
    withdrawals: {
      /**
       * The request's number; 0 for one asked here that the chain has not
       * said yet (`pending`).
       */
      id: bigint;
      /** The coin it pays. */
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
      /** The Ethereum address it pays (40 hex digits, no `0x`). */
      address: string;
      /** What is paid, in the coin's units. */
      amount: bigint;
      /**
       * What it costs, in the coin's units: the bridge's fee for ETH, and
       * nothing for another coin.
       */
      fee: bigint;
      /**
       * 0 waiting for a batch; 1 in a batch; 2 paid; 3 cancelled
       * ([`status`]).
       */
      status: number;
      /** The batch it is in; null: none. */
      batch: bigint | null;
      /** Its owner may still cancel it: it waits for a batch. */
      canCancel: boolean;
      /**
       * What the user did here and the chain has not yet said: asked for
       * (the row is new), or cancelled (its status is 3). Replaced by the
       * chain's word, or taken back if the transaction is refused.
       */
      pending: boolean;
    }[];
    /**
     * WHAT THE VAULT KEEPS for the addresses the account's paid
     * withdrawals went to, AS AN ETHEREUM NODE SAID when the account's
     * wallet here last read (`wallet_read`; `wallet.asOf` says when):
     * the node's word, which nothing here proves, and nothing is read
     * because time passed. Empty: nothing is kept for them, or no node
     * has been asked since the plugin started.
     */
    kept: {
      /** The coin kept. */
      coin: {
        /**
         * The coin's token on this network: what is held, sent and withdrawn
         * here, and what an intent names the coin by.
         */
        token: number;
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
      /** The Ethereum address it is kept for: its 20 bytes. */
      address: Uint8Array;
      /** How much, in the coin's units. */
      amount: bigint;
    }[];
  } | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(mineArtifact, { scalars })`). */
export const mineArtifact =
  "cHFsYQFkAAAAcAEAAC4AAAAAAAMQKwAAEAkAABAGAAAAAQACAAMABQAJAAEAARAHAAAAARACAAIABQACAAMAAhAMAAAAARACAAIABQACAAMABAAGAAcACAAJAAMQBwAAEAMAAAACAAUAAQACALFa+uXOdSmNjgcAAHsiayI6WyJ1c2VyIiwibWluZSIsImhlbGQiLCJjb2luIiwidG9rZW4iLCJuYW1lIiwibGFiZWwiLCJjb250cmFjdCIsInBsYWNlcyIsInNhaWQiLCJhbW91bnQiLCJkZXBvc2l0cyIsImlkIiwiY29pbiIsImxhYmVsIiwicGxhY2VzIiwiYW1vdW50IiwiY3JlZGl0ZWQiLCJ3aXRoZHJhd2FscyIsImlkIiwiY29pbiIsImxhYmVsIiwicGxhY2VzIiwiYWRkcmVzcyIsImFtb3VudCIsImZlZSIsInN0YXR1cyIsImJhdGNoIiwiY2FuQ2FuY2VsIiwicGVuZGluZyIsImtlcHQiLCJjb2luIiwidG9rZW4iLCJsYWJlbCIsInBsYWNlcyIsImFkZHJlc3MiLCJhbW91bnQiXSwidSI6WzAsMSwzLDUsNyw4LDksMTAsMTEsMTIsMTMsMTQsMTYsMTcsMTksMjAsMjEsMjIsMjMsMjUsMjYsMjgsMjksMzAsMzEsMzIsMzMsMzQsMzUsMzYsMzcsMzksNDEsNDIsNDMsNDQsNDVdLCJwIjpbNyw1LDgsNSw5LDksMTAsMTMsMTEsMTcsMTIsMTcsMTMsMTcsMTQsMTcsMTUsMTcsMTYsMTcsMTgsMTMsMjAsOSwyMSwxMywyMiwxMywyMywxNywyNCwxNywyNiwxMywyNywxMywyOSw5LDMwLDEzLDMxLDEzLDMyLDE3LDMzLDE3LDM1LDEzLDM2LDEzLDM3LDEzLDM4LDEzLDM5LDEzLDQwLDEzLDQxLDEzLDQzLDksNDQsMTMsNDUsMTcsNDYsMTcsNDcsMTcsNDksMTMsNTAsMTNdLCJ2IjpbXSwibiI6W3siayI6InIiLCJ3Ijo0LCJtIjpbWyJ1c2VyIiwxLC0xLDFdLFsibWluZSIsMywtMSwxXV0sImgiOjF9LHsiayI6Im8iLCJ0IjoyLCJ6IjoxfSx7ImsiOiJzIn0seyJrIjoibyIsInQiOjQsInoiOjF9LHsiayI6Im8iLCJ0Ijo1fSx7ImsiOiJyIiwidyI6NCwibSI6W1siaGVsZCIsNiwtMSwwXSxbImRlcG9zaXRzIiwxNSwtMSwwXSxbIndpdGhkcmF3YWxzIiwxOCwtMSwwXSxbImtlcHQiLDIzLC0xLDBdXSwiaCI6MX0seyJrIjoibCIsInQiOjcsInciOjQsImYiOi0xfSx7ImsiOiJyIiwidyI6NCwibSI6W1siY29pbiIsOCwtMSwwXSxbImFtb3VudCIsMTQsOCwwXV0sImgiOjF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJ0b2tlbiIsOSw0LDBdLFsibmFtZSIsMTAsLTEsMV0sWyJsYWJlbCIsMiwtMSwwXSxbImNvbnRyYWN0IiwxMSwtMSwwXSxbInBsYWNlcyIsMTIsMSwwXSxbInNhaWQiLDEzLC0xLDFdXSwiaCI6MX0seyJrIjoiaSIsInMiOjR9LHsiayI6Im8iLCJ0IjoyLCJ6IjoxfSx7ImsiOiJ5In0seyJrIjoiaSIsInMiOjF9LHsiayI6Im8iLCJ0IjoyLCJ6IjoxfSx7ImsiOiJpIiwicyI6OH0seyJrIjoibCIsInQiOjE2LCJ3Ijo0LCJmIjotMX0seyJrIjoiciIsInciOjQsIm0iOltbImlkIiwxNCw4LDBdLFsiY29pbiIsMTcsLTEsMF0sWyJhbW91bnQiLDE0LDgsMF0sWyJjcmVkaXRlZCIsMTQsOCwwXV0sImgiOjF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJsYWJlbCIsMiwtMSwwXSxbInBsYWNlcyIsMTIsMSwwXV0sImgiOjF9LHsiayI6ImwiLCJ0IjoxOSwidyI6NCwiZiI6LTF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJpZCIsMTQsOCwwXSxbImNvaW4iLDIwLC0xLDBdLFsiYWRkcmVzcyIsMiwtMSwwXSxbImFtb3VudCIsMTQsOCwwXSxbImZlZSIsMTQsOCwwXSxbInN0YXR1cyIsMTIsMSwwXSxbImJhdGNoIiwyMSwtMSwxXSxbImNhbkNhbmNlbCIsMjIsMSwwXSxbInBlbmRpbmciLDIyLDEsMF1dLCJoIjoxfSx7ImsiOiJyIiwidyI6NCwibSI6W1sibGFiZWwiLDIsLTEsMF0sWyJwbGFjZXMiLDEyLDEsMF1dLCJoIjoxfSx7ImsiOiJvIiwidCI6MTR9LHsiayI6ImIifSx7ImsiOiJsIiwidCI6MjQsInciOjQsImYiOi0xfSx7ImsiOiJyIiwidyI6NCwibSI6W1siY29pbiIsMjUsLTEsMF0sWyJhZGRyZXNzIiwxMSwtMSwwXSxbImFtb3VudCIsMTQsOCwwXV0sImgiOjF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJ0b2tlbiIsOSw0LDBdLFsibGFiZWwiLDIsLTEsMF0sWyJwbGFjZXMiLDEyLDEsMF1dLCJoIjoxfV0sImQiOjAsImgiOjE3Mjk2NzkyNTZ9";

/**
 * The query, prepared:
 *
 *     # What is the signed-in account's own: what the bridge holds for it of each
 *     # coin, its deposits and its withdrawals, each with its coin, and what the
 *     # vault keeps for the addresses its paid withdrawals went to, as an
 *     # Ethereum node last said (the Bridge screen). `user` says whose the answer
 *     # is: an answer that names another account is shown to nobody.
 *     {
 *         user
 *         mine {
 *             held {
 *                 coin {
 *                     token
 *                     name
 *                     label
 *                     contract
 *                     places
 *                     said
 *                 }
 *                 amount
 *             }
 *             deposits {
 *                 id
 *                 coin {
 *                     label
 *                     places
 *                 }
 *                 amount
 *                 credited
 *             }
 *             withdrawals {
 *                 id
 *                 coin {
 *                     label
 *                     places
 *                 }
 *                 address
 *                 amount
 *                 fee
 *                 status
 *                 batch
 *                 canCancel
 *                 pending
 *             }
 *             kept {
 *                 coin {
 *                     token
 *                     label
 *                     places
 *                 }
 *                 address
 *                 amount
 *             }
 *         }
 *     }
 */
export const mineQuery: PqlTypedQuery<MineVariables, MineData> = /* @__PURE__ */ pqlQuery(mineArtifact);
