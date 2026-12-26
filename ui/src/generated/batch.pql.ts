// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export interface BatchVariables {
  /** `$nonce: UInt64!` */
  nonce: bigint | number;
}

/** The data of the answer: what `read` gives as `data`. */
export interface BatchData {
  /**
   * What the batch `nonce` pays and how it is signed: its payments as
   * Ethereum will see them (the coin, the address and the amount;
   * never whose), the digest the signers sign, for each of the three
   * signers whether its provider has published its signature, and the
   * call to the vault once two signatures are gathered. Null for no
   * batch. Anybody's to see. `published` is the SIGNING APP'S, AS OF
   * WHEN THE BATCH WAS READ: the bridge is not told when a signature
   * is published. Read each time a view opens a query that selects it,
   * and again when the bridge says the batch changed (a signature
   * gathered, its execution proven); between the two, nothing says a
   * signature was published.
   */
  batch: {
    /** Its payments, in the order the vault makes them. */
    payments: {
      /** The coin paid. */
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
      /** The Ethereum address paid (40 hex digits, no `0x`). */
      address: string;
      /** In the coin's units. */
      amount: bigint;
    }[];
    /**
     * For each of the three signers: its provider has published its
     * signature, so it can be gathered. THE SIGNING APP'S, AS OF WHEN
     * THE BATCH WAS READ: the bridge is not told when one is published.
     */
    published: boolean[];
    /**
     * The call to the vault that executes the batch (hex, no `0x`), once
     * two signatures are gathered; empty before.
     */
    call: string;
  } | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(batchArtifact, { scalars })`). */
export const batchArtifact =
  "cHFsYQEmAAAAcAEAAQ0AAAAFMAoAAIMBEAYAABACAAIABQABAAIAAwAEAAEAAACvlQjXT8jqfH0CAAB7ImsiOlsiYmF0Y2giLCJwYXltZW50cyIsImNvaW4iLCJsYWJlbCIsInBsYWNlcyIsImFkZHJlc3MiLCJhbW91bnQiLCJwdWJsaXNoZWQiLCJjYWxsIl0sInUiOlswLDMsNSw3LDgsOSwxMCwxMSwxMl0sInAiOls2LDUsNyw5LDgsMTMsOSwxNywxMCwxNywxMiwxMywxMywxMywxNSw5LDE2LDldLCJ2IjpbWyJub25jZSIsMSw5LDhdXSwibiI6W3siayI6InIiLCJ3Ijo0LCJtIjpbWyJiYXRjaCIsMSwtMSwxXV0sImgiOjF9LHsiayI6Im8iLCJ0IjoyLCJ6IjoxfSx7ImsiOiJvIiwidCI6M30seyJrIjoiciIsInciOjQsIm0iOltbInBheW1lbnRzIiw0LC0xLDBdLFsicHVibGlzaGVkIiwxMCwtMSwwXSxbImNhbGwiLDcsLTEsMF1dLCJoIjoxfSx7ImsiOiJsIiwidCI6NSwidyI6NCwiZiI6LTF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJjb2luIiw2LC0xLDBdLFsiYWRkcmVzcyIsNywtMSwwXSxbImFtb3VudCIsOSw4LDBdXSwiaCI6MX0seyJrIjoiciIsInciOjQsIm0iOltbImxhYmVsIiw3LC0xLDBdLFsicGxhY2VzIiw4LDEsMF1dLCJoIjoxfSx7ImsiOiJzIn0seyJrIjoiaSIsInMiOjF9LHsiayI6ImkiLCJzIjo4fSx7ImsiOiJsIiwidCI6MTEsInciOjQsImYiOjF9LHsiayI6ImIifV0sImQiOjAsImgiOjE3Mjk2NzkyNTZ9";

/**
 * The query, prepared:
 *
 *     # One batch, as its sheet shows it: what it pays, each payment with its
 *     # coin, whose signature is published, and whether its call to the vault can
 *     # be said yet (`call` is not empty: the sheet then asks the plugin for the
 *     # call, `batch_call`).
 *     query ($nonce: UInt64!) {
 *         batch(nonce: $nonce) {
 *             payments {
 *                 coin {
 *                     label
 *                     places
 *                 }
 *                 address
 *                 amount
 *             }
 *             published
 *             call
 *         }
 *     }
 */
export const batchQuery: PqlTypedQuery<BatchVariables, BatchData> = /* @__PURE__ */ pqlQuery(batchArtifact);
