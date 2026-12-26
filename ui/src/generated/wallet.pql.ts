// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type WalletVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface WalletData {
  /**
   * The account this answer is of: who is signed in where the plugin
   * runs; empty for nobody. FOR THIS APP'S OWN VIEW: asked by anybody
   * else, this field fails. A view that shows what is one account's
   * (`mine`) selects it with what it shows, and shows nothing of an
   * answer that names another.
   */
  user: string | null;
  /**
   * The signed-in account's own Ethereum wallet on this device, on the
   * network the bridge is bound to: the vault's state, the wallets in
   * it and the one shown, its addresses, the coins on the person's
   * list, what each address holds of each as an Ethereum node last
   * said, and what the wallet sent. Null for nobody signed in and where
   * the bridge is not set up. FOR THIS APP'S OWN VIEW: asked by anybody
   * else, this field fails. WHAT AN ADDRESS HOLDS IS AS OF `asOf`: it is
   * read only when a view calls `wallet_read`, never because time
   * passed, and it is the node's word, which nothing here proves.
   * Answered again when an intent of the wallet's changed what is held:
   * the vault was asked (`wallet_open`), a read began or ended, a coin
   * was added or taken off, something was sent.
   */
  wallet: {
    /** The Ethereum network it is on: the one the bridge is bound to. */
    chainId: bigint;
    /**
     * The vault that holds its keys: 0 the account has none on this
     * device; 1 locked; 2 ready; 3 it could not be asked; 4 no view has
     * asked yet (`wallet_open` asks); 5 this client has no vault at all,
     * as a terminal ([`vault`]). As the vault said WHEN A VIEW LAST ASKED:
     * nothing tells the plugin that a vault was locked since.
     */
    vault: number;
    /**
     * That state in words for a person, where there is something to say;
     * empty for 2 and 4.
     */
    vaultSaid: string;
    /**
     * The wallets in the vault, as it listed them when it was last ready:
     * `ethereum` (the app's own phrase) and each phrase the person
     * brought in on the vault's page (`imported/...`).
     */
    wallets: string[];
    /** The wallet that is shown: one of `wallets`. */
    shown: string;
    /**
     * Its addresses, from the first (m/44'/60'/0'/0/0): kept on the
     * device once the vault gave them, so they show while it is locked.
     * Empty until then.
     */
    addresses: {
      /** Its place in the wallet: the n of the path m/44'/60'/0'/0/n. */
      index: number;
      /** The address (40 hex digits, no `0x`). */
      address: string;
      /**
       * How many transactions it has sent, as the last read said; null: not
       * read since the plugin started.
       */
      nonce: bigint | null;
      /**
       * What it holds of each coin, as the last read said: ETH, and each
       * coin on the list whose contract answered. A coin that is not here
       * was not read, or its contract did not answer.
       */
      held: {
        /** The coin: its contract (40 hex digits, no `0x`); empty for ETH. */
        contract: string;
        /** How much, in the coin's smallest part: 32 bytes, the big end first. */
        amount: Uint8Array;
      }[];
    }[];
    /**
     * The coins shown: ETH first, then each ERC20 the person added on
     * this network, in the order added.
     */
    coins: {
      /**
       * Its contract on Ethereum (40 hex digits, no `0x`): what it IS.
       * Empty for ETH.
       */
      contract: string;
      /**
       * WHAT THE CONTRACT SAYS its symbol is (`symbol()`), read once when
       * the coin was added. A STRANGER'S WORD, to be shown in quotes beside
       * the contract's address: any contract may say "USDT". Empty: it said
       * none. For ETH: `ETH`, which is this app's word.
       */
      symbol: string;
      /**
       * What the contract says its name is (`name()`): a stranger's word,
       * as `symbol`. For ETH: `Ether`.
       */
      name: string;
      /**
       * How many decimal places the contract says an amount has
       * (`decimals()`); null: it answered none, and an amount of it is
       * shown as the whole number it is. For ETH: 18.
       */
      decimals: number | null;
    }[];
    /** What the wallet sent on this network, the newest first: at most 50. */
    sends: {
      /** The transaction's hash (64 hex digits). */
      hash: string;
      /** The address it was sent from (40 hex digits, no `0x`). */
      from: string;
      /** The coin sent: its contract; empty for ETH. */
      coin: string;
      /** Who it was sent to (40 hex digits, no `0x`). */
      to: string;
      /** How much, in the coin's smallest part: 32 bytes, the big end first. */
      amount: Uint8Array;
      /** When it was sent (milliseconds since 1970, by this device). */
      sent: bigint;
      /**
       * 0 sent, and not seen in a block yet; 1 in a block; 2 failed in its
       * block ([`send_state`]). It changes only when a read asks an
       * Ethereum node for its receipt.
       */
      state: number;
      /** The block it is in; 0 while `state` is 0. */
      block: bigint;
    }[];
    /** An Ethereum node is being asked now (`wallet_read`). */
    reading: boolean;
    /**
     * When what the addresses hold was last read (milliseconds since
     * 1970, by this device); 0: not since the plugin started. NOTHING IS
     * READ BECAUSE TIME PASSED: it is as of then until a view asks again.
     */
    asOf: bigint;
    /**
     * The Ethereum node that answered that read: its address as
     * `servers` lists it.
     */
    server: string;
    /**
     * What the last read has to say, in words for a person: why nothing
     * was read, or which node did not answer and which was used instead.
     * Empty: nothing.
     */
    said: string;
  } | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(walletArtifact, { scalars })`). */
export const walletArtifact =
  "cHFsYQFSAAAAcAEAACUAAAAAAAgQIgAAAAEAAgADAAQABRAHAAAAAQACAAMQAgAAAAEABhAEAAAAAQACAAMABxAIAAAAAQACAAMABAAJAAoACwAIAAkACgALAFZalND2ePkJagYAAHsiayI6WyJ1c2VyIiwid2FsbGV0IiwiY2hhaW5JZCIsInZhdWx0IiwidmF1bHRTYWlkIiwid2FsbGV0cyIsInNob3duIiwiYWRkcmVzc2VzIiwiaW5kZXgiLCJhZGRyZXNzIiwibm9uY2UiLCJoZWxkIiwiY29udHJhY3QiLCJhbW91bnQiLCJjb2lucyIsImNvbnRyYWN0Iiwic3ltYm9sIiwibmFtZSIsImRlY2ltYWxzIiwic2VuZHMiLCJoYXNoIiwiZnJvbSIsImNvaW4iLCJ0byIsImFtb3VudCIsInNlbnQiLCJzdGF0ZSIsImJsb2NrIiwicmVhZGluZyIsImFzT2YiLCJzZXJ2ZXIiLCJzYWlkIl0sInUiOlswLDEsMyw0LDUsNiw3LDgsMTAsMTEsMTIsMTMsMTUsMTYsMTcsMTksMjAsMjEsMjIsMjMsMjUsMjYsMjcsMjgsMjksMzAsMzEsMzIsMzMsMzQsMzUsMzZdLCJwIjpbOSw1LDEwLDUsMTEsOSwxMiw5LDEzLDksMTQsOSwxNSw5LDE2LDksMTcsMTMsMTgsMTMsMTksMTMsMjAsMTMsMjEsMTcsMjIsMTcsMjUsOSwyNiwxMywyNywxMywyOCwxMywyOSwxMywzMSw5LDMyLDEzLDMzLDEzLDM0LDEzLDM1LDEzLDM2LDEzLDM3LDEzLDM4LDEzLDM5LDEzLDQxLDksNDIsOSw0Myw5LDQ0LDldLCJ2IjpbXSwibiI6W3siayI6InIiLCJ3Ijo0LCJtIjpbWyJ1c2VyIiwxLC0xLDFdLFsid2FsbGV0IiwzLC0xLDFdXSwiaCI6MX0seyJrIjoibyIsInQiOjIsInoiOjF9LHsiayI6InMifSx7ImsiOiJvIiwidCI6NCwieiI6MX0seyJrIjoibyIsInQiOjV9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJjaGFpbklkIiw2LDgsMF0sWyJ2YXVsdCIsNywxLDBdLFsidmF1bHRTYWlkIiwyLC0xLDBdLFsid2FsbGV0cyIsOCwtMSwwXSxbInNob3duIiwyLC0xLDBdLFsiYWRkcmVzc2VzIiw5LC0xLDBdLFsiY29pbnMiLDE2LC0xLDBdLFsic2VuZHMiLDE5LC0xLDBdLFsicmVhZGluZyIsMjEsMSwwXSxbImFzT2YiLDYsOCwwXSxbInNlcnZlciIsMiwtMSwwXSxbInNhaWQiLDIsLTEsMF1dLCJoIjoxfSx7ImsiOiJpIiwicyI6OH0seyJrIjoiaSIsInMiOjF9LHsiayI6ImwiLCJ0IjoyLCJ3Ijo0LCJmIjotMX0seyJrIjoibCIsInQiOjEwLCJ3Ijo0LCJmIjotMX0seyJrIjoiciIsInciOjQsIm0iOltbImluZGV4IiwxMSw0LDBdLFsiYWRkcmVzcyIsMiwtMSwwXSxbIm5vbmNlIiwxMiwtMSwxXSxbImhlbGQiLDEzLC0xLDBdXSwiaCI6MX0seyJrIjoiaSIsInMiOjR9LHsiayI6Im8iLCJ0Ijo2fSx7ImsiOiJsIiwidCI6MTQsInciOjQsImYiOi0xfSx7ImsiOiJyIiwidyI6NCwibSI6W1siY29udHJhY3QiLDIsLTEsMF0sWyJhbW91bnQiLDE1LC0xLDBdXSwiaCI6MX0seyJrIjoieSJ9LHsiayI6ImwiLCJ0IjoxNywidyI6NCwiZiI6LTF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJjb250cmFjdCIsMiwtMSwwXSxbInN5bWJvbCIsMiwtMSwwXSxbIm5hbWUiLDIsLTEsMF0sWyJkZWNpbWFscyIsMTgsLTEsMV1dLCJoIjoxfSx7ImsiOiJvIiwidCI6N30seyJrIjoibCIsInQiOjIwLCJ3Ijo0LCJmIjotMX0seyJrIjoiciIsInciOjQsIm0iOltbImhhc2giLDIsLTEsMF0sWyJmcm9tIiwyLC0xLDBdLFsiY29pbiIsMiwtMSwwXSxbInRvIiwyLC0xLDBdLFsiYW1vdW50IiwxNSwtMSwwXSxbInNlbnQiLDYsOCwwXSxbInN0YXRlIiw3LDEsMF0sWyJibG9jayIsNiw4LDBdXSwiaCI6MX0seyJrIjoiYiJ9XSwiZCI6MCwiaCI6MTcyOTY3OTI1Nn0=";

/**
 * The query, prepared:
 *
 *     # The account's own Ethereum wallet on this device (the Wallet screen, and
 *     # the Keys of Settings): the vault that holds its keys, its addresses, the
 *     # coins on the person's list, what each address holds of each as an
 *     # Ethereum node last said, and what the wallet sent. What an address holds
 *     # is as of `asOf`: it is read when the screen asks (`wallet_read`), never
 *     # because time passed. `user` says whose the answer is: an answer that
 *     # names another account is shown to nobody.
 *     {
 *         user
 *         wallet {
 *             chainId
 *             vault
 *             vaultSaid
 *             wallets
 *             shown
 *             addresses {
 *                 index
 *                 address
 *                 nonce
 *                 held {
 *                     contract
 *                     amount
 *                 }
 *             }
 *             coins {
 *                 contract
 *                 symbol
 *                 name
 *                 decimals
 *             }
 *             sends {
 *                 hash
 *                 from
 *                 coin
 *                 to
 *                 amount
 *                 sent
 *                 state
 *                 block
 *             }
 *             reading
 *             asOf
 *             server
 *             said
 *         }
 *     }
 */
export const walletQuery: PqlTypedQuery<WalletVariables, WalletData> = /* @__PURE__ */ pqlQuery(walletArtifact);
