import f0 from "./fixtures/batch.mixed.answer.bin?bytes";
import f1 from "./fixtures/batch.none.answer.bin?bytes";
import f2 from "./fixtures/batch.request.bin?bytes";
import f3 from "./fixtures/batch.signed.answer.bin?bytes";
import f4 from "./fixtures/batch.unsigned.answer.bin?bytes";
import f5 from "./fixtures/beacons.answering.answer.bin?bytes";
import f6 from "./fixtures/beacons.mainnet.answer.bin?bytes";
import f7 from "./fixtures/beacons.none.answer.bin?bytes";
import f8 from "./fixtures/beacons.not-allowed.answer.bin?bytes";
import f9 from "./fixtures/beacons.not-answering.answer.bin?bytes";
import f10 from "./fixtures/beacons.own.answer.bin?bytes";
import f11 from "./fixtures/beacons.request.bin?bytes";
import f12 from "./fixtures/mine.cancelled.answer.bin?bytes";
import f13 from "./fixtures/mine.cancelling.answer.bin?bytes";
import f14 from "./fixtures/mine.coin-in-batch.answer.bin?bytes";
import f15 from "./fixtures/mine.coin-paid.answer.bin?bytes";
import f16 from "./fixtures/mine.coin-pending.answer.bin?bytes";
import f17 from "./fixtures/mine.coin-waiting.answer.bin?bytes";
import f18 from "./fixtures/mine.coins.answer.bin?bytes";
import f19 from "./fixtures/mine.credited.answer.bin?bytes";
import f20 from "./fixtures/mine.empty.answer.bin?bytes";
import f21 from "./fixtures/mine.in-batch.answer.bin?bytes";
import f22 from "./fixtures/mine.kept.answer.bin?bytes";
import f23 from "./fixtures/mine.paid.answer.bin?bytes";
import f24 from "./fixtures/mine.pending.answer.bin?bytes";
import f25 from "./fixtures/mine.request.bin?bytes";
import f26 from "./fixtures/mine.two-of-a-batch.answer.bin?bytes";
import f27 from "./fixtures/mine.waiting.answer.bin?bytes";
import f28 from "./fixtures/moves.beacon-not-allowed.answer.bin?bytes";
import f29 from "./fixtures/moves.bringing.answer.bin?bytes";
import f30 from "./fixtures/moves.credited.answer.bin?bytes";
import f31 from "./fixtures/moves.in-block.answer.bin?bytes";
import f32 from "./fixtures/moves.no-node.answer.bin?bytes";
import f33 from "./fixtures/moves.none.answer.bin?bytes";
import f34 from "./fixtures/moves.nothing.answer.bin?bytes";
import f35 from "./fixtures/moves.reading.answer.bin?bytes";
import f36 from "./fixtures/moves.ready.answer.bin?bytes";
import f37 from "./fixtures/moves.request.bin?bytes";
import f38 from "./fixtures/moves.sent.answer.bin?bytes";
import f39 from "./fixtures/public.answer.bin?bytes";
import f40 from "./fixtures/public.batch.answer.bin?bytes";
import f41 from "./fixtures/public.coins.answer.bin?bytes";
import f42 from "./fixtures/public.empty.answer.bin?bytes";
import f43 from "./fixtures/public.failed.answer.bin?bytes";
import f44 from "./fixtures/public.mixed.answer.bin?bytes";
import f45 from "./fixtures/public.not-set-up.answer.bin?bytes";
import f46 from "./fixtures/public.paid.answer.bin?bytes";
import f47 from "./fixtures/public.request.bin?bytes";
import f48 from "./fixtures/public.said.answer.bin?bytes";
import f49 from "./fixtures/public.settled.answer.bin?bytes";
import f50 from "./fixtures/public.signed.answer.bin?bytes";
import f51 from "./fixtures/public.stopped.answer.bin?bytes";
import f52 from "./fixtures/public.waiting.answer.bin?bytes";
import f53 from "./fixtures/relay.answer.bin?bytes";
import f54 from "./fixtures/relay.failed.answer.bin?bytes";
import f55 from "./fixtures/relay.not-current.answer.bin?bytes";
import f56 from "./fixtures/relay.request.bin?bytes";
import f57 from "./fixtures/relay.stopped.answer.bin?bytes";
import f58 from "./fixtures/relay.waiting.answer.bin?bytes";
import f59 from "./fixtures/servers.answering.answer.bin?bytes";
import f60 from "./fixtures/servers.mainnet.answer.bin?bytes";
import f61 from "./fixtures/servers.no-bridge.answer.bin?bytes";
import f62 from "./fixtures/servers.none.answer.bin?bytes";
import f63 from "./fixtures/servers.not-allowed.answer.bin?bytes";
import f64 from "./fixtures/servers.not-answering.answer.bin?bytes";
import f65 from "./fixtures/servers.own.answer.bin?bytes";
import f66 from "./fixtures/servers.request.bin?bytes";
import f67 from "./fixtures/wallet.coins.answer.bin?bytes";
import f68 from "./fixtures/wallet.fallback.answer.bin?bytes";
import f69 from "./fixtures/wallet.imported.answer.bin?bytes";
import f70 from "./fixtures/wallet.in-block.answer.bin?bytes";
import f71 from "./fixtures/wallet.locked.answer.bin?bytes";
import f72 from "./fixtures/wallet.no-bridge.answer.bin?bytes";
import f73 from "./fixtures/wallet.no-node.answer.bin?bytes";
import f74 from "./fixtures/wallet.no-vault.answer.bin?bytes";
import f75 from "./fixtures/wallet.nobody.answer.bin?bytes";
import f76 from "./fixtures/wallet.not-allowed.answer.bin?bytes";
import f77 from "./fixtures/wallet.not-answering.answer.bin?bytes";
import f78 from "./fixtures/wallet.not-asked.answer.bin?bytes";
import f79 from "./fixtures/wallet.read.answer.bin?bytes";
import f80 from "./fixtures/wallet.reading.answer.bin?bytes";
import f81 from "./fixtures/wallet.ready.answer.bin?bytes";
import f82 from "./fixtures/wallet.request.bin?bytes";
import f83 from "./fixtures/wallet.sent.answer.bin?bytes";

const files: Record<string, Uint8Array> = {
    "batch.mixed.answer": f0,
    "batch.none.answer": f1,
    "batch.request": f2,
    "batch.signed.answer": f3,
    "batch.unsigned.answer": f4,
    "beacons.answering.answer": f5,
    "beacons.mainnet.answer": f6,
    "beacons.none.answer": f7,
    "beacons.not-allowed.answer": f8,
    "beacons.not-answering.answer": f9,
    "beacons.own.answer": f10,
    "beacons.request": f11,
    "mine.cancelled.answer": f12,
    "mine.cancelling.answer": f13,
    "mine.coin-in-batch.answer": f14,
    "mine.coin-paid.answer": f15,
    "mine.coin-pending.answer": f16,
    "mine.coin-waiting.answer": f17,
    "mine.coins.answer": f18,
    "mine.credited.answer": f19,
    "mine.empty.answer": f20,
    "mine.in-batch.answer": f21,
    "mine.kept.answer": f22,
    "mine.paid.answer": f23,
    "mine.pending.answer": f24,
    "mine.request": f25,
    "mine.two-of-a-batch.answer": f26,
    "mine.waiting.answer": f27,
    "moves.beacon-not-allowed.answer": f28,
    "moves.bringing.answer": f29,
    "moves.credited.answer": f30,
    "moves.in-block.answer": f31,
    "moves.no-node.answer": f32,
    "moves.none.answer": f33,
    "moves.nothing.answer": f34,
    "moves.reading.answer": f35,
    "moves.ready.answer": f36,
    "moves.request": f37,
    "moves.sent.answer": f38,
    "public.answer": f39,
    "public.batch.answer": f40,
    "public.coins.answer": f41,
    "public.empty.answer": f42,
    "public.failed.answer": f43,
    "public.mixed.answer": f44,
    "public.not-set-up.answer": f45,
    "public.paid.answer": f46,
    "public.request": f47,
    "public.said.answer": f48,
    "public.settled.answer": f49,
    "public.signed.answer": f50,
    "public.stopped.answer": f51,
    "public.waiting.answer": f52,
    "relay.answer": f53,
    "relay.failed.answer": f54,
    "relay.not-current.answer": f55,
    "relay.request": f56,
    "relay.stopped.answer": f57,
    "relay.waiting.answer": f58,
    "servers.answering.answer": f59,
    "servers.mainnet.answer": f60,
    "servers.no-bridge.answer": f61,
    "servers.none.answer": f62,
    "servers.not-allowed.answer": f63,
    "servers.not-answering.answer": f64,
    "servers.own.answer": f65,
    "servers.request": f66,
    "wallet.coins.answer": f67,
    "wallet.fallback.answer": f68,
    "wallet.imported.answer": f69,
    "wallet.in-block.answer": f70,
    "wallet.locked.answer": f71,
    "wallet.no-bridge.answer": f72,
    "wallet.no-node.answer": f73,
    "wallet.no-vault.answer": f74,
    "wallet.nobody.answer": f75,
    "wallet.not-allowed.answer": f76,
    "wallet.not-answering.answer": f77,
    "wallet.not-asked.answer": f78,
    "wallet.read.answer": f79,
    "wallet.reading.answer": f80,
    "wallet.ready.answer": f81,
    "wallet.request": f82,
    "wallet.sent.answer": f83,
};

export function fixture(name: string) {
    if (!Object.hasOwn(files, name)) throw Error("Missing fixture " + name);
    return new Uint8Array(files[name]);
}
export const hex = (bytes: Uint8Array) => Array.from(bytes, x => x.toString(16).padStart(2, "0")).join("");
