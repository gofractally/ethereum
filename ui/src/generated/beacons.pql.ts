// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type BeaconsVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface BeaconsData {
  /**
   * The account this answer is of: who is signed in where the plugin
   * runs; empty for nobody. FOR THIS APP'S OWN VIEW: asked by anybody
   * else, this field fails. A view that shows what is one account's
   * (`mine`) selects it with what it shows, and shows nothing of an
   * answer that names another.
   */
  user: string | null;
  /**
   * The BEACON nodes a person's own proof of finality is asked of on
   * the network the bridge is bound to, and the signed-in account's
   * choices about them on this device: as `servers`, of the other
   * kind of node (the two lists are apart: a beacon node answers
   * nothing a wallet asks, and an Ethereum node proves no finality).
   * Null for nobody signed in and where the bridge is not set up. FOR
   * THIS APP'S OWN VIEW: asked by anybody else, this field fails. A
   * node's state is as of when a read of the person's deposits last
   * asked it: nothing asks one to see whether it answers.
   */
  beacons: {
    /** The Ethereum network: the one the bridge is bound to. */
    chainId: bigint;
    /**
     * The nodes for it: the ones the app names (none for a network it
     * names none for), then the person's own if they gave one.
     */
    servers: {
      /**
       * Where it is: its host (with a port, if any) and its path where that
       * is more than `/`. Always `https`. What `servers_pick` takes.
       */
      address: string;
      /**
       * Its host alone (with a port, if any): the name the client's list of
       * hosts this app may reach has it under, and so what the person is
       * asked to allow.
       */
      host: string;
      /** It is the person's own (`servers_own`), not one the app names. */
      own: boolean;
      /** It is the one asked first. */
      picked: boolean;
      /**
       * Whether the person has allowed this app to reach it, AS THE CLIENT
       * LAST SAID when it was asked: false is the client's refusal (it is
       * not on the person's list), which is not the node failing. Null: not
       * asked since the plugin started.
       */
      allowed: boolean | null;
      /**
       * Whether it answered when it was last asked; null: not asked since
       * the plugin started, or not allowed.
       */
      answering: boolean | null;
      /**
       * Why it is not allowed or not answering, in words for a person;
       * empty otherwise.
       */
      said: string;
      /**
       * When it last answered (milliseconds since 1970, by this device); 0:
       * not since the plugin started.
       */
      answered: bigint;
    }[];
    /** The person's own node, as `servers` lists it; empty: none. */
    own: string;
    /**
     * When the node asked first does not answer, the next one is asked
     * in the same read.
     */
    next: boolean;
  } | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(beaconsArtifact, { scalars })`). */
export const beaconsArtifact =
  "cHFsYQEoAAAAcAEAABAAAAAAAAoQDQAAAAEQCAAAAAEAAgADAAQABQAGAAcAAgADALraKWvfGsPQAwMAAHsiayI6WyJ1c2VyIiwiYmVhY29ucyIsImNoYWluSWQiLCJzZXJ2ZXJzIiwiYWRkcmVzcyIsImhvc3QiLCJvd24iLCJwaWNrZWQiLCJhbGxvd2VkIiwiYW5zd2VyaW5nIiwic2FpZCIsImFuc3dlcmVkIiwib3duIiwibmV4dCJdLCJ1IjpbMCwxLDMsNCw2LDcsOCw5LDEwLDExLDEyLDEzLDE0LDE1XSwicCI6WzgsNSw5LDUsMTAsOSwxMSw5LDEyLDEzLDEzLDEzLDE0LDEzLDE1LDEzLDE2LDEzLDE3LDEzLDE4LDEzLDE5LDEzLDIxLDksMjIsOV0sInYiOltdLCJuIjpbeyJrIjoiciIsInciOjQsIm0iOltbInVzZXIiLDEsLTEsMV0sWyJiZWFjb25zIiwzLC0xLDFdXSwiaCI6MX0seyJrIjoibyIsInQiOjIsInoiOjF9LHsiayI6InMifSx7ImsiOiJvIiwidCI6NCwieiI6MX0seyJrIjoibyIsInQiOjV9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJjaGFpbklkIiw2LDgsMF0sWyJzZXJ2ZXJzIiw3LC0xLDBdLFsib3duIiwyLC0xLDBdLFsibmV4dCIsOSwxLDBdXSwiaCI6MX0seyJrIjoiaSIsInMiOjh9LHsiayI6ImwiLCJ0Ijo4LCJ3Ijo0LCJmIjotMX0seyJrIjoiciIsInciOjQsIm0iOltbImFkZHJlc3MiLDIsLTEsMF0sWyJob3N0IiwyLC0xLDBdLFsib3duIiw5LDEsMF0sWyJwaWNrZWQiLDksMSwwXSxbImFsbG93ZWQiLDEwLC0xLDFdLFsiYW5zd2VyaW5nIiwxMSwtMSwxXSxbInNhaWQiLDIsLTEsMF0sWyJhbnN3ZXJlZCIsNiw4LDBdXSwiaCI6MX0seyJrIjoiYiJ9LHsiayI6Im8iLCJ0Ijo5fSx7ImsiOiJvIiwidCI6OX1dLCJkIjowLCJoIjoxNzI5Njc5MjU2fQ==";

/**
 * The query, prepared:
 *
 *     # The beacon nodes a person's own proof of finality is asked of, and the
 *     # person's choices about them (Settings): the ones the app names, the
 *     # person's own, which is asked first, whether the next is asked when one
 *     # does not answer, and each node's state when a read of the person's
 *     # deposits last asked it. Nothing asks a node to see whether it answers.
 *     # `user` says whose the answer is.
 *     {
 *         user
 *         beacons {
 *             chainId
 *             servers {
 *                 address
 *                 host
 *                 own
 *                 picked
 *                 allowed
 *                 answering
 *                 said
 *                 answered
 *             }
 *             own
 *             next
 *         }
 *     }
 */
export const beaconsQuery: PqlTypedQuery<BeaconsVariables, BeaconsData> = /* @__PURE__ */ pqlQuery(beaconsArtifact);
