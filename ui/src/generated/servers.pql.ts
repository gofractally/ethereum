// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type ServersVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface ServersData {
  /**
   * The account this answer is of: who is signed in where the plugin
   * runs; empty for nobody. FOR THIS APP'S OWN VIEW: asked by anybody
   * else, this field fails. A view that shows what is one account's
   * (`mine`) selects it with what it shows, and shows nothing of an
   * answer that names another.
   */
  user: string | null;
  /**
   * The Ethereum nodes the wallet asks on the network the bridge is
   * bound to, and the signed-in account's choices about them on this
   * device: the nodes the app names (none for a network it names none
   * for) and the person's own if they gave one, which of them is asked
   * first, whether the next is asked when one does not answer, and
   * each node's state when it was last asked (allowed or not by the
   * person, answering or not and why, when it last answered). Null for nobody signed in and where
   * the bridge is not set up. FOR THIS APP'S OWN VIEW: asked by anybody
   * else, this field fails. A node's state is as of when the wallet
   * last asked it: nothing asks one to see whether it answers.
   * Answered again when a choice is changed and when a read, a quote
   * or a send asked a node.
   */
  servers: {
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

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(serversArtifact, { scalars })`). */
export const serversArtifact =
  "cHFsYQEoAAAAcAEAABAAAAAAAAkQDQAAAAEQCAAAAAEAAgADAAQABQAGAAcAAgADAKQFEKr3D8QeAgMAAHsiayI6WyJ1c2VyIiwic2VydmVycyIsImNoYWluSWQiLCJzZXJ2ZXJzIiwiYWRkcmVzcyIsImhvc3QiLCJvd24iLCJwaWNrZWQiLCJhbGxvd2VkIiwiYW5zd2VyaW5nIiwic2FpZCIsImFuc3dlcmVkIiwib3duIiwibmV4dCJdLCJ1IjpbMCwxLDMsNCw2LDcsOCw5LDEwLDExLDEyLDEzLDE0LDE1XSwicCI6WzcsNSw4LDUsOSw5LDEwLDksMTEsMTMsMTIsMTMsMTMsMTMsMTQsMTMsMTUsMTMsMTYsMTMsMTcsMTMsMTgsMTMsMjAsOSwyMSw5XSwidiI6W10sIm4iOlt7ImsiOiJyIiwidyI6NCwibSI6W1sidXNlciIsMSwtMSwxXSxbInNlcnZlcnMiLDMsLTEsMV1dLCJoIjoxfSx7ImsiOiJvIiwidCI6MiwieiI6MX0seyJrIjoicyJ9LHsiayI6Im8iLCJ0Ijo0LCJ6IjoxfSx7ImsiOiJvIiwidCI6NX0seyJrIjoiciIsInciOjQsIm0iOltbImNoYWluSWQiLDYsOCwwXSxbInNlcnZlcnMiLDcsLTEsMF0sWyJvd24iLDIsLTEsMF0sWyJuZXh0Iiw5LDEsMF1dLCJoIjoxfSx7ImsiOiJpIiwicyI6OH0seyJrIjoibCIsInQiOjgsInciOjQsImYiOi0xfSx7ImsiOiJyIiwidyI6NCwibSI6W1siYWRkcmVzcyIsMiwtMSwwXSxbImhvc3QiLDIsLTEsMF0sWyJvd24iLDksMSwwXSxbInBpY2tlZCIsOSwxLDBdLFsiYWxsb3dlZCIsMTAsLTEsMV0sWyJhbnN3ZXJpbmciLDExLC0xLDFdLFsic2FpZCIsMiwtMSwwXSxbImFuc3dlcmVkIiw2LDgsMF1dLCJoIjoxfSx7ImsiOiJiIn0seyJrIjoibyIsInQiOjl9LHsiayI6Im8iLCJ0Ijo5fV0sImQiOjAsImgiOjE3Mjk2NzkyNTZ9";

/**
 * The query, prepared:
 *
 *     # The Ethereum nodes the wallet asks, and the person's choices about them
 *     # (Settings): the ones the app names, the person's own, which is asked
 *     # first, whether the next is asked when one does not answer, and each
 *     # node's state when it was last asked. Nothing asks a node to see whether
 *     # it answers. `user` says whose the answer is.
 *     {
 *         user
 *         servers {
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
export const serversQuery: PqlTypedQuery<ServersVariables, ServersData> = /* @__PURE__ */ pqlQuery(serversArtifact);
