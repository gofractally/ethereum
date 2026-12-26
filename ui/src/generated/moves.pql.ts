// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type MovesVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface MovesData {
  /**
   * The account this answer is of: who is signed in where the plugin
   * runs; empty for nobody. FOR THIS APP'S OWN VIEW: asked by anybody
   * else, this field fails. A view that shows what is one account's
   * (`mine`) selects it with what it shows, and shows nothing of an
   * answer that names another.
   */
  user: string | null;
  /**
   * THE DEPOSITS THE SIGNED-IN ACCOUNT BRINGS OVER ITSELF, on the
   * network the bridge is bound to: each one this wallet sent
   * (`movein_send`) or the person named by its Ethereum transaction's
   * hash (`deposit_add`), with how far it has come (sent, in a block,
   * final on Ethereum, its proof ready, credited, or nothing to bring
   * over), how many steps the press would publish, and what there is
   * to say of it in words: when to come back, what is sent. KEPT ON
   * THIS DEVICE ONLY (`kept` says so in words). Null for nobody signed
   * in and where the bridge is not set up. FOR THIS APP'S OWN VIEW:
   * asked by anybody else, this field fails. A DEPOSIT'S STATE IS AS
   * OF THE LAST READ THE PERSON CAUSED (`deposit_read`,
   * `deposit_add`): nothing reads because time passed. ONE THING IS
   * SAID WITH NO READ: a deposit the bridge says it credited (its own
   * event to the account it credited, whoever brought the deposit
   * over) says credited at once, where its receipt was read here
   * before. Answered again when one of those intents, `movein_send`,
   * `deposit_bring` or `deposit_forget` changed what is held, and when
   * the bridge says so.
   */
  moves: {
    /** The Ethereum network: the one the bridge is bound to. */
    chainId: bigint;
    /**
     * WHERE THIS LIST IS KEPT, in words for a person: on this device,
     * and on no other.
     */
    kept: string;
    /** The newest first: at most 20. */
    deposits: {
      /** The deposit's Ethereum transaction: its hash (64 hex digits). */
      hash: string;
      /**
       * This wallet sent it (`movein_send`). False: the person named it by
       * its hash (`deposit_add`).
       */
      started: boolean;
      /**
       * The coin's token here; 0: not known yet (a deposit named by its
       * hash, before its receipt was read).
       */
      token: number;
      /** How much, in the coin's units here; 0: not known yet. */
      units: bigint;
      /**
       * The account it is for, as the deposit itself says; empty: not
       * known yet. THE BRIDGE CREDITS THAT ACCOUNT, whoever brings it over.
       */
      account: string;
      /**
       * When it was sent, or named (milliseconds since 1970, by this
       * device).
       */
      added: bigint;
      /** One of [`move_state`]. */
      state: number;
      /** The Ethereum block it is in; 0 while it is in none. */
      block: bigint;
      /**
       * With the proof ready: how many proof steps the press publishes.
       * 0 otherwise.
       */
      steps: number;
      /**
       * With the proof ready: in how many transactions of this network
       * the press publishes them. 0 otherwise.
       */
      transactions: number;
      /**
       * With the proof ready: how many Ethereum blocks the relay is still
       * short of the deposit's AFTER those steps (it is too far back for
       * one press: press again then). 0: the steps end with the deposit.
       */
      short: bigint;
      /**
       * What there is to say of it, in words for a person: when to come
       * back, what the press sends, why there is nothing to bring over.
       */
      said: string;
      /** It is being brought over now (`deposit_bring` is under way). */
      bringing: boolean;
    }[];
    /** Ethereum is being asked about them now (`deposit_read`). */
    reading: boolean;
    /**
     * What the last read has to say that is of no one deposit (no node
     * answered, a node is not allowed); empty: nothing.
     */
    said: string;
  } | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(movesArtifact, { scalars })`). */
export const movesArtifact =
  "cHFsYQE0AAAAcAEAABYAAAAAAAsQEwAAAAEAAhANAAAAAQACAAMABAAFAAYABwAIAAkACgALAAwAAwAEADBOjjby48A51wMAAHsiayI6WyJ1c2VyIiwibW92ZXMiLCJjaGFpbklkIiwia2VwdCIsImRlcG9zaXRzIiwiaGFzaCIsInN0YXJ0ZWQiLCJ0b2tlbiIsInVuaXRzIiwiYWNjb3VudCIsImFkZGVkIiwic3RhdGUiLCJibG9jayIsInN0ZXBzIiwidHJhbnNhY3Rpb25zIiwic2hvcnQiLCJzYWlkIiwiYnJpbmdpbmciLCJyZWFkaW5nIiwic2FpZCJdLCJ1IjpbMCwxLDMsNCw1LDcsOCw5LDEwLDExLDEyLDEzLDE0LDE1LDE2LDE3LDE4LDE5LDIwLDIxXSwicCI6WzEwLDUsMTEsNSwxMiw5LDEzLDksMTQsOSwxNSwxMywxNiwxMywxNywxMywxOCwxMywxOSwxMywyMCwxMywyMSwxMywyMiwxMywyMywxMywyNCwxMywyNSwxMywyNiwxMywyNywxMywyOSw5LDMwLDldLCJ2IjpbXSwibiI6W3siayI6InIiLCJ3Ijo0LCJtIjpbWyJ1c2VyIiwxLC0xLDFdLFsibW92ZXMiLDMsLTEsMV1dLCJoIjoxfSx7ImsiOiJvIiwidCI6MiwieiI6MX0seyJrIjoicyJ9LHsiayI6Im8iLCJ0Ijo0LCJ6IjoxfSx7ImsiOiJvIiwidCI6NX0seyJrIjoiciIsInciOjQsIm0iOltbImNoYWluSWQiLDYsOCwwXSxbImtlcHQiLDIsLTEsMF0sWyJkZXBvc2l0cyIsNywtMSwwXSxbInJlYWRpbmciLDksMSwwXSxbInNhaWQiLDIsLTEsMF1dLCJoIjoxfSx7ImsiOiJpIiwicyI6OH0seyJrIjoibCIsInQiOjgsInciOjQsImYiOi0xfSx7ImsiOiJyIiwidyI6NCwibSI6W1siaGFzaCIsMiwtMSwwXSxbInN0YXJ0ZWQiLDksMSwwXSxbInRva2VuIiwxMCw0LDBdLFsidW5pdHMiLDYsOCwwXSxbImFjY291bnQiLDIsLTEsMF0sWyJhZGRlZCIsNiw4LDBdLFsic3RhdGUiLDExLDEsMF0sWyJibG9jayIsNiw4LDBdLFsic3RlcHMiLDEwLDQsMF0sWyJ0cmFuc2FjdGlvbnMiLDEwLDQsMF0sWyJzaG9ydCIsNiw4LDBdLFsic2FpZCIsMiwtMSwwXSxbImJyaW5naW5nIiw5LDEsMF1dLCJoIjoxfSx7ImsiOiJiIn0seyJrIjoiaSIsInMiOjR9LHsiayI6ImkiLCJzIjoxfV0sImQiOjAsImgiOjE3Mjk2NzkyNTZ9";

/**
 * The query, prepared:
 *
 *     # The deposits the account brings over itself (the Wallet screen and the
 *     # Bridge screen): each one this wallet sent, or the person named by its
 *     # Ethereum transaction's hash, with how far it has come, what the press
 *     # would publish, and what there is to say of it in the plugin's words.
 *     # Kept on this device only (`kept` says so). A deposit's state is as of the
 *     # last read the person caused (`deposit_read`, `deposit_add`): nothing reads
 *     # because time passed. `user` says whose the answer is: an answer that
 *     # names another account is shown to nobody.
 *     {
 *         user
 *         moves {
 *             chainId
 *             kept
 *             deposits {
 *                 hash
 *                 started
 *                 token
 *                 units
 *                 account
 *                 added
 *                 state
 *                 block
 *                 steps
 *                 transactions
 *                 short
 *                 said
 *                 bringing
 *             }
 *             reading
 *             said
 *         }
 *     }
 */
export const movesQuery: PqlTypedQuery<MovesVariables, MovesData> = /* @__PURE__ */ pqlQuery(movesArtifact);
