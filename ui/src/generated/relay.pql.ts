// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type RelayVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface RelayData {
  /**
   * The Ethereum relay the bridge's proofs are checked against, as the
   * relay's own app says it: the network it follows, the beacon block
   * it holds as final, when it goes stale, whether it is stopped, and
   * the execution headers it took last (at most 100, the newest taken
   * first). `current`: the relay's app is told each change as it
   * happens. Anybody's to see. Null until the relay's app has
   * answered, and where the relay is not set up; this field's failure
   * when the relay's app stopped answering. Answered again as the
   * relay's finality moves on and as it takes each header (the relay's
   * app's live answer; no read).
   */
  relay: {
    /**
     * The relay's app is told each change as the relay makes it. False:
     * this is as of when the relay's app last read it.
     */
    current: boolean;
    /** The slot of the finalized beacon block. */
    slot: bigint;
    /** That slot's time (seconds since 1970). */
    time: bigint;
    /** How many execution headers the relay holds. */
    kept: number;
    /** The most execution headers it holds. */
    capacity: number;
    /**
     * From this time on (seconds since 1970) the relay is stale, until
     * finality moves on: no proof counts.
     */
    staleAt: bigint;
    /** The relay is stopped: no proof counts until it runs again. */
    paused: boolean;
    /** Why it is stopped (empty while it runs). */
    reason: string;
    /**
     * The execution headers the relay took last, the newest taken first:
     * a deposit's or a batch's proof names one of the blocks the relay
     * holds.
     */
    headers: {
      /** The block's number. */
      number: bigint;
      /** The block's hash (64 hex digits). */
      hash: string;
    }[];
  } | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(relayArtifact, { scalars })`). */
export const relayArtifact =
  "cHFsYQEkAAAAcAEAAA4AAAAHEAwAAAACAAQABgAHAAgACgALAAwQAgAAAAEA/C+jDVOrIUmHAgAAeyJrIjpbInJlbGF5IiwiY3VycmVudCIsInNsb3QiLCJ0aW1lIiwia2VwdCIsImNhcGFjaXR5Iiwic3RhbGVBdCIsInBhdXNlZCIsInJlYXNvbiIsImhlYWRlcnMiLCJudW1iZXIiLCJoYXNoIl0sInUiOlswLDIsMyw0LDUsNiw3LDgsOSwxMCwxMiwxM10sInAiOls0LDUsNSw5LDYsOSw3LDksOCw5LDksOSwxMCw5LDExLDksMTIsOSwxMyw5LDE0LDEzLDE1LDEzXSwidiI6W10sIm4iOlt7ImsiOiJyIiwidyI6NCwibSI6W1sicmVsYXkiLDEsLTEsMV1dLCJoIjoxfSx7ImsiOiJvIiwidCI6MiwieiI6MX0seyJrIjoibyIsInQiOjN9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJjdXJyZW50Iiw0LDEsMF0sWyJzbG90Iiw1LDgsMF0sWyJ0aW1lIiw1LDgsMF0sWyJrZXB0Iiw2LDQsMF0sWyJjYXBhY2l0eSIsNiw0LDBdLFsic3RhbGVBdCIsNSw4LDBdLFsicGF1c2VkIiw0LDEsMF0sWyJyZWFzb24iLDcsLTEsMF0sWyJoZWFkZXJzIiw4LC0xLDBdXSwiaCI6MX0seyJrIjoiYiJ9LHsiayI6ImkiLCJzIjo4fSx7ImsiOiJpIiwicyI6NH0seyJrIjoicyJ9LHsiayI6ImwiLCJ0Ijo5LCJ3Ijo0LCJmIjotMX0seyJrIjoiciIsInciOjQsIm0iOltbIm51bWJlciIsNSw4LDBdLFsiaGFzaCIsNywtMSwwXV0sImgiOjF9XSwiZCI6MCwiaCI6MTcyOTY3OTI1Nn0=";

/**
 * The query, prepared:
 *
 *     # Ethereum as this network knows it: the relay's final block and the
 *     # execution headers it took last (the Relay screen).
 *     {
 *         relay {
 *             current
 *             slot
 *             time
 *             kept
 *             capacity
 *             staleAt
 *             paused
 *             reason
 *             headers {
 *                 number
 *                 hash
 *             }
 *         }
 *     }
 */
export const relayQuery: PqlTypedQuery<RelayVariables, RelayData> = /* @__PURE__ */ pqlQuery(relayArtifact);
