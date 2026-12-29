//! Independent native proof tests. Run as the proofs integration test.
use ethrelay_core::*;
#[path = "support/fixtures.rs"]
mod fixtures;
use fixtures::{fixture, load, witness};
mod tests {
    use super::*;
    #[test]
    fn authenticated_evm_and_beacon_facts() {
        let f = fixture();
        for (_, proof) in f["proofs"].as_object().unwrap() {
            let w: Witness = witness(&proof["witness"]);
            let fact = w.check().unwrap();
            assert_eq!(fact, fixtures::fact(&proof["fact"]));
            assert_eq!(hex(fact.commitment()), proof["claim"]);
        }
    }
    /// Each block of the test chain is the keccak-256 of its header; the
    /// test beacon chain's finality is of that very header; each block
    /// names the one before; and each proof is under its block's root.
    #[test]
    fn each_test_block_is_its_headers_hash_and_each_proof_is_under_its_roots() {
        let f = fixture();
        let mut parent = None;
        for (name, finality) in [
            ("config", "bootstrap"),
            ("deposit", "deposit_update"),
            ("completed", "completed_update"),
        ] {
            let block = &f["evm"][name]["block"];
            let header = Witness::Header(block["header"].as_str().unwrap().into());
            let Fact::Header(header) = header.check().unwrap() else {
                panic!()
            };
            let header = serde_json::to_value(&header).unwrap();
            assert_eq!(
                header,
                serde_json::json!({
                    "block_hash": block["hash"],
                    "parent_hash": block["parent_hash"],
                    "state_root": block["state_root"],
                    "receipts_root": block["receipts_root"],
                    "block_number": block["number"],
                })
            );
            assert_eq!(f["proofs"][finality]["fact"]["fact"]["execution"], header);
            assert_eq!(
                f["proofs"][name]["fact"]["fact"]["receipts_root"],
                header["receipts_root"]
            );
            if let Some(parent) = parent {
                assert_eq!(header["parent_hash"], parent);
            }
            parent = Some(header["block_hash"].clone());
        }
        assert_eq!(
            f["proofs"]["account"]["fact"]["fact"]["state_root"],
            f["evm"]["config"]["block"]["state_root"]
        );
    }
    /// THE SECOND TEST NETWORK, whose schedule has a Gloas fork at slot
    /// 9024: each of its proofs is checked in the form of the forks of its
    /// slots, and says what was recorded.
    #[test]
    fn the_gloas_test_chain_is_checked_before_across_and_after_its_fork() {
        let f = fixture();
        let g = &f["gloas"];
        let network: Network = serde_json::from_value(g["network"].clone()).unwrap();
        assert_eq!(
            (network.forks[1].layout, network.forks[1].epoch * 32),
            (Layout::Gloas, 9024)
        );
        for (name, proof) in g["proofs"].as_object().unwrap() {
            let w: Witness = witness(&proof["witness"]);
            let fact = w.check().unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(fact, fixtures::fact(&proof["fact"]), "{name}");
            assert_eq!(hex(fact.commitment()), proof["claim"], "{name}");
        }
        // The form each one's execution proof has, and the lengths of its
        // branches (finality, next committee or the checkpoint's
        // committee, execution).
        let shape = |name: &str| {
            let w = &g["proofs"][name]["witness"]["witness"];
            let length = |member: &str| w[member].as_array().map_or(0, Vec::len);
            (
                w["execution"].get("header").is_some(),
                length("finality_branch"),
                length("next_branch") + length("committee_branch"),
                w["execution"]["branch"].as_array().unwrap().len(),
            )
        };
        assert_eq!(shape("bootstrap"), (false, 0, 6, 4));
        assert_eq!(shape("signed_across"), (false, 7, 0, 4));
        assert_eq!(shape("finalized_before"), (false, 9, 11, 4));
        assert_eq!(shape("bootstrap_after"), (true, 0, 11, 11));
        assert_eq!(shape("after"), (true, 9, 0, 11));
        // `signed_across` is attested before the fork and signed after it.
        let across = &g["proofs"]["signed_across"]["fact"]["fact"];
        assert!(across["attested_slot"].as_u64().unwrap() < 9024);
        assert!(across["signature_slot"].as_u64().unwrap() > 9024);
        // What each says of the execution chain: the blocks of the first
        // network's proofs, then the two made-up ones, each naming the one
        // before.
        let execution = |name: &str| g["proofs"][name]["fact"]["fact"]["execution"].clone();
        let block = |b: &serde_json::Value| {
            serde_json::json!({
                "block_hash": b["hash"],
                "parent_hash": b["parent_hash"],
                "state_root": b["state_root"],
                "receipts_root": b["receipts_root"],
                "block_number": b["number"],
            })
        };
        assert_eq!(execution("bootstrap"), block(&f["evm"]["config"]["block"]));
        assert_eq!(
            execution("signed_across"),
            block(&f["evm"]["deposit"]["block"])
        );
        assert_eq!(
            execution("finalized_before"),
            block(&f["evm"]["completed"]["block"])
        );
        assert_eq!(
            execution("bootstrap_after"),
            block(&f["evm"]["completed"]["block"])
        );
        assert_eq!(execution("after"), block(&g["blocks"]["five"]));
        assert_eq!(
            g["proofs"]["four"]["fact"]["fact"],
            block(&g["blocks"]["four"])
        );
        assert_eq!(
            g["blocks"]["five"]["parent_hash"],
            g["blocks"]["four"]["hash"]
        );
        assert_eq!(
            g["blocks"]["four"]["parent_hash"],
            f["evm"]["completed"]["block"]["hash"]
        );
        // The first network's proofs are of another network: the schedule
        // is part of what a fact names.
        assert_ne!(
            g["proofs"]["bootstrap"]["fact"]["fact"]["network"],
            f["proofs"]["bootstrap"]["fact"]["fact"]["network"]
        );
    }
    /// A header of `members` members: empty ones, but for the four that
    /// are read (parent, state root, receipts root, number).
    fn header_of(members: usize) -> String {
        let mut body = vec![];
        for index in 0..members {
            match index {
                0 | 3 | 5 => {
                    body.push(0xa0);
                    body.extend_from_slice(&[index as u8 + 1; 32]);
                }
                8 => body.push(7),
                _ => body.push(0x80),
            }
        }
        let mut encoded = if body.len() < 56 {
            vec![0xc0 + body.len() as u8]
        } else {
            vec![0xf8, body.len() as u8]
        };
        encoded.extend_from_slice(&body);
        hex(encoded)
    }
    /// AN EXECUTION HEADER HAS THE MEMBERS OF A FORK: 23 from the fork that
    /// comes with Gloas, and never 18, 19 or 22. Whatever their number,
    /// the four that are read are where they were.
    ///
    /// The fault this catches: a count let through that no fork has (a
    /// header cut short or grown still hashes to SOME hash, and `backfill`
    /// would take a header that is no block's), and a member read from
    /// another place once the header grew.
    #[test]
    fn an_execution_header_has_the_members_of_a_fork() {
        for members in 0..=32 {
            let read = execution_header(&header_of(members));
            if [15, 16, 17, 20, 21, 23].contains(&members) {
                let read = read.unwrap_or_else(|e| panic!("{members}: {e}"));
                assert_eq!(
                    (read.parent_hash, read.state_root, read.receipts_root),
                    (hex([1; 32]), hex([4; 32]), hex([6; 32])),
                    "{members}"
                );
                assert_eq!(read.block_number, 7);
            } else {
                assert_eq!(
                    read.unwrap_err(),
                    "Unsupported execution header layout",
                    "{members}"
                );
            }
        }
    }
    #[test]
    fn fork_layouts_and_network_fingerprint_are_bound_to_schedule_bytes() {
        let w = witness(&load("mainnet-bootstrap.json"));
        let Witness::Bootstrap(b) = w else { panic!() };
        let n = b.network.clone();
        assert_eq!(
            n.forks.iter().map(|f| f.layout).collect::<Vec<_>>(),
            [Layout::Deneb, Layout::Electra, Layout::Electra]
        );
        let f = b.check().unwrap();
        assert_eq!(n.root(), f.network);
        let mut changed = n.clone();
        changed.forks[2].layout = Layout::Gloas;
        assert_ne!(changed.root(), f.network);
        assert_eq!(
            psio::from_pssz::<Network>(&psio::to_pssz(&changed)).unwrap(),
            changed
        );
    }
    /// ONLY THE FORKS STILL AHEAD ARE SET (`with_forks_ahead`). A fork has
    /// begun at its first slot, where `fork` begins to answer it; from that
    /// slot on it cannot be set, changed or taken back, and one slot before
    /// it can.
    ///
    /// The faults this catches: the boundary one slot (or one epoch) off
    /// either way; a fork that has begun dropped or rewritten by the list
    /// given; the genesis root or time taken from anywhere but the schedule
    /// itself; a result `validate` refuses being returned.
    #[test]
    fn only_the_forks_ahead_of_a_slot_are_set() {
        let electra = Fork::new(0, [5, 0, 0, 0], Layout::Electra);
        let fulu = Fork::new(100, [6, 0, 0, 0], Layout::Electra);
        let gloas = Fork::new(282, [7, 0, 0, 0], Layout::Gloas);
        assert_eq!(
            psio::from_pssz::<Fork>(&psio::to_pssz(&gloas)).unwrap(),
            gloas
        );
        let network = Network {
            genesis_root: hex([1; 32]),
            genesis_time: 1_700_000_000,
            forks: vec![electra.clone(), fulu.clone(), gloas.clone()],
        };
        let begins = 282 * 32;
        // The count of forks begun, said true: two before the Gloas fork's
        // first slot, three from it on.
        let begun = |slot: u64| if slot < begins { 2 } else { 3 };
        let forks = |slot: u64, ahead: &[&Fork]| {
            network
                .with_forks_ahead(
                    slot,
                    begun(slot),
                    ahead.iter().map(|f| (*f).clone()).collect(),
                )
                .map(|n| {
                    assert_eq!(
                        (&n.genesis_root, n.genesis_time),
                        (&network.genesis_root, network.genesis_time)
                    );
                    n.validate().unwrap();
                    n.forks
                })
        };

        // ONE SLOT BEFORE IT BEGINS the Gloas fork is ahead: it is changed
        // (another epoch, another version), taken back, or said again; the
        // two that have begun stay as they are.
        let later = Fork::new(300, [7, 0, 0, 1], Layout::Gloas);
        assert_eq!(
            forks(begins - 1, &[&later]).unwrap(),
            [electra.clone(), fulu.clone(), later.clone()]
        );
        assert_eq!(
            forks(begins - 1, &[]).unwrap(),
            [electra.clone(), fulu.clone()]
        );
        assert_eq!(forks(begins - 1, &[&gloas]).unwrap(), network.forks);
        // A fork of the very next epoch is ahead. One of this epoch is not:
        // it has begun, at the epoch's first slot as at its last.
        let next = Fork::new(282, [9, 0, 0, 0], Layout::Electra);
        assert_eq!(
            forks(begins - 1, &[&next, &later]).unwrap(),
            [electra.clone(), fulu.clone(), next.clone(), later.clone()]
        );
        let this = Fork::new(281, [9, 0, 0, 0], Layout::Electra);
        for slot in [281 * 32, begins - 1] {
            assert_eq!(
                forks(slot, &[&this]).unwrap_err(),
                "A fork that has begun cannot be set"
            );
        }

        // AT ITS FIRST SLOT, AND AFTER, it has begun: it stays, whatever the
        // list says, and the list may not name it or an earlier epoch.
        for slot in [begins, begins + 1, begins + 31, begins + 32] {
            assert_eq!(forks(slot, &[]).unwrap(), network.forks, "{slot}");
            for named in [&gloas, &later, &fulu] {
                let refused = named.epoch <= slot / 32;
                assert_eq!(
                    forks(slot, &[named]).is_err(),
                    refused,
                    "{slot} {}",
                    named.epoch
                );
            }
        }
        assert_eq!(
            forks(begins, &[&gloas]).unwrap_err(),
            "A fork that has begun cannot be set"
        );
        // (`later`, of epoch 300, is ahead of all four slots: it follows
        // the three that have begun.)
        assert_eq!(
            forks(begins, &[&later]).unwrap(),
            [electra.clone(), fulu.clone(), gloas.clone(), later.clone()]
        );

        // THE CALLER SAYS HOW MANY HAVE BEGUN, and is refused when the
        // schedule counts otherwise: whoever is one slot late (it holds two
        // to have begun, and the Gloas fork began at this slot) is not
        // answered as if its list had taken the fork back or put it later,
        // and whoever is one slot early is not either. Whatever the list.
        for ahead in [vec![], vec![later.clone()], vec![gloas.clone()]] {
            assert_eq!(
                network
                    .with_forks_ahead(begins, 2, ahead.clone())
                    .unwrap_err(),
                "Forks that have begun: 3, not 2"
            );
            assert_eq!(
                network
                    .with_forks_ahead(begins - 1, 3, ahead.clone())
                    .unwrap_err(),
                "Forks that have begun: 2, not 3"
            );
            assert_eq!(
                network.with_forks_ahead(begins - 1, 0, ahead).unwrap_err(),
                "Forks that have begun: 2, not 0"
            );
        }

        // The whole schedule is held to `validate`: the list in its order,
        // a layout that does not go back from the last fork that has begun,
        // and sixteen forks at most.
        let back = Fork::new(400, [8, 0, 0, 0], Layout::Electra);
        assert_eq!(
            forks(begins, &[&back]).unwrap_err(),
            "Fork schedule order",
            "Electra's layout after Gloas has begun"
        );
        forks(begins - 1, &[&back]).unwrap();
        assert_eq!(
            forks(begins - 1, &[&later, &gloas]).unwrap_err(),
            "Fork schedule order"
        );
        assert_eq!(
            forks(begins - 1, &[&later, &later]).unwrap_err(),
            "Fork schedule order"
        );
        let many = |count: u64| -> Vec<Fork> {
            (0..count)
                .map(|i| Fork::new(1000 + i, [10, 0, 0, 0], Layout::Gloas))
                .collect()
        };
        // (Two have begun at slot 9000: fourteen more make sixteen.)
        assert_eq!(
            network
                .with_forks_ahead(9000, 2, many(14))
                .unwrap()
                .forks
                .len(),
            16
        );
        assert_eq!(
            network.with_forks_ahead(9000, 2, many(15)).unwrap_err(),
            "Fork schedule limit"
        );
        // A SCHEDULE OF NO FORK is none. (Before the first fork's epoch
        // nothing has begun, and a list that names nothing leaves nothing.)
        let unborn = Network {
            genesis_root: hex([1; 32]),
            genesis_time: 1_700_000_000,
            forks: vec![fulu.clone()],
        };
        assert_eq!(
            unborn.with_forks_ahead(31, 0, vec![]).unwrap_err(),
            "Fork schedule limit"
        );
        assert_eq!(
            unborn
                .with_forks_ahead(31, 0, vec![gloas.clone()])
                .unwrap()
                .forks,
            [gloas.clone()]
        );
    }
    /// A SCHEDULE WRITES A VALUE ONE WAY. Its hash is over its text, so a
    /// genesis root or a version written another way (a prefix, a capital
    /// letter, a byte short) is no schedule: `init`, the result of
    /// `setForks` and a relayer reading its file all refuse it, in place of
    /// keeping the same network under another hash.
    #[test]
    fn a_schedule_writes_its_hex_one_way() {
        let network = |root: String, version: &str| Network {
            genesis_root: root,
            genesis_time: 1_700_000_000,
            forks: vec![Fork {
                epoch: 0,
                version: version.into(),
                layout: Layout::Electra,
            }],
        };
        let root = hex([0xab; 32]);
        network(root.clone(), "0700000a").validate().unwrap();
        assert_eq!(
            network(root.clone(), "0700000a").forks[0],
            Fork::new(0, [7, 0, 0, 10], Layout::Electra)
        );
        for version in [
            "0x0700000a",
            "0700000A",
            "0700000",
            "0700000a0",
            " 700000a",
            "",
        ] {
            assert_eq!(
                network(root.clone(), version).validate().unwrap_err(),
                "Fork schedule hex form",
                "{version}"
            );
        }
        for other in [
            format!("0x{root}"),
            root.to_uppercase(),
            root[2..].to_string(),
            format!("{root}00"),
        ] {
            assert_eq!(
                network(other.clone(), "0700000a").validate().unwrap_err(),
                "Fork schedule hex form",
                "{other}"
            );
        }
        // (The forms that are refused are bytes all the same: it is the
        // text that is held to one form.)
        assert_eq!(bytes::<4>("0x0700000A").unwrap(), [7, 0, 0, 10]);
    }
    #[test]
    fn the_wire_reader_requires_the_right_kind_bounded_and_complete() {
        let f = fixture();
        let w = witness(&f["proofs"]["bootstrap"]["witness"]);
        let bytes = w.proof().unwrap();
        let wrong = fixtures::fact(&f["proofs"]["deposit"]["fact"]);
        assert!(!wire::matches_fact(&wrong, &bytes).unwrap());
        assert!(wire::verify(&[]).is_err());
        assert!(wire::verify(&[255]).is_err());
        assert!(wire::verify(&bytes[..bytes.len() - 1]).is_err());
        let mut changed = bytes.clone();
        changed[1..5].fill(0xff);
        assert!(wire::verify(&changed).is_err());
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(wire::verify(&longer).is_err());
        longer.resize(MAX_WITNESS + 1, 0);
        assert!(wire::verify(&longer).is_err());
    }
    #[test]
    fn altered_roots_paths_receipts_and_domains_are_rejected() {
        let f = fixture();
        let original: Witness = witness(&f["proofs"]["deposit_update"]["witness"]);
        let Witness::Update(mut u) = original else {
            panic!()
        };
        u.finality_branch[0] = "ff".repeat(32);
        assert!(u.check().is_err());
        let Witness::Update(mut u) = witness(&f["proofs"]["deposit_update"]["witness"]) else {
            panic!()
        };
        u.bits = "01".repeat(64);
        assert!(u.check().is_err());
        let Witness::Update(mut u) = witness(&f["proofs"]["deposit_update"]["witness"]) else {
            panic!()
        };
        u.network.genesis_root = "aa".repeat(32);
        assert!(u.check().is_err());
        let Witness::Update(mut u) = witness(&f["proofs"]["deposit_update"]["witness"]) else {
            panic!()
        };
        let ExecutionProof::Payload(payload) = &mut u.execution else {
            panic!()
        };
        payload.fields[3] = "aa".repeat(32);
        assert!(u.check().is_err());
        let Witness::Receipt(mut r) = witness(&f["proofs"]["deposit"]["witness"]) else {
            panic!()
        };
        r.receipts_root = "ff".repeat(32);
        assert!(r.check().is_err());
        let Witness::Account(mut a) = witness(&f["proofs"]["account"]["witness"]) else {
            panic!()
        };
        a.nodes.push(a.nodes[0].clone());
        assert!(a.check().is_err());
    }
}
mod mainnet_tests {
    use super::*;
    #[test]
    fn saved_mainnet_fulu_bls_and_execution_roots() {
        let bootstrap: Witness = witness(&load("mainnet-bootstrap.json"));
        let update: Witness = witness(&load("mainnet-finality.json"));
        let Fact::Bootstrap(b) = bootstrap.check().unwrap() else {
            panic!()
        };
        let Fact::Update(u) = update.check().unwrap() else {
            panic!()
        };
        assert_eq!(b.network, u.network);
        assert_eq!(b.committee, u.committee);
        assert_eq!(b.beacon, u.finalized_root);
        assert_eq!(b.execution, u.execution);
    }
}
/// SEPOLIA, ON BOTH SIDES OF ITS GLOAS FORK (epoch 353,024, slot
/// 11,296,768, the first slot of sync-committee period 1379), as its
/// public nodes answered on 2026-12-21 and as the relayer made witnesses
/// of the answers (`eth-relayer bootstrap`, `update`):
///
/// - `sepolia-before.json`: the update of period 1378, the last before
///   the fork. Fulu's form, and Fulu's version in the domain.
/// - `sepolia-after.json`: the update of period 1379, the first after
///   it. Gloas's form, and Gloas's version in the domain. It is signed by
///   the committee the one before names as next.
/// - `sepolia-bootstrap.json`: the checkpoint of slot 11,843,168.
///
/// The signatures are those of Sepolia's sync committees and are checked.
mod sepolia_tests {
    use super::*;
    fn update(saved: &str) -> Update {
        let Witness::Update(u) = witness(&load(saved)) else {
            panic!()
        };
        u
    }
    fn before() -> Update {
        update("sepolia-before.json")
    }
    fn after() -> Update {
        update("sepolia-after.json")
    }
    fn bootstrap() -> Bootstrap {
        let saved = "sepolia-bootstrap.json";
        let Witness::Bootstrap(b) = witness(&load(saved)) else {
            panic!()
        };
        b
    }
    const FORK: u64 = 353_024 * 32;

    /// ONE SCHEDULE READS BOTH SIDES OF THE FORK, each in its own form and
    /// with its own version in the signature's domain, and the committee
    /// that signs after the fork is the one named before it.
    ///
    /// The faults this catches: Gloas's places in the beacon state and the
    /// block body (735, 2946, 2856) being any others; the header built on
    /// not being read where a header of 23 members has its facts; the
    /// domain taking the version of the wrong side of the fork.
    #[test]
    fn saved_sepolia_updates_before_and_after_the_gloas_fork() {
        let (before, after) = (before(), after());
        assert_eq!(before.network, after.network);
        assert_eq!(
            before
                .network
                .forks
                .iter()
                .map(|f| (f.version.as_str(), f.layout))
                .collect::<Vec<_>>(),
            [
                ("90000073", Layout::Deneb),
                ("90000074", Layout::Electra),
                ("90000075", Layout::Electra),
                ("90000076", Layout::Gloas),
            ]
        );
        assert_eq!(before.network.forks[3].epoch * 32, FORK);
        assert!(before.signature_slot < FORK && FORK < after.finalized.slot);
        assert_eq!(FORK / PERIOD, after.signature_slot / PERIOD);
        assert!(matches!(before.execution, ExecutionProof::Payload(_)));
        assert!(matches!(after.execution, ExecutionProof::BuiltOn(_)));
        assert_eq!(
            (before.finality_branch.len(), before.next_branch.len()),
            (7, 6)
        );
        assert_eq!(
            (after.finality_branch.len(), after.next_branch.len()),
            (9, 11)
        );
        for witness in [&before, &after] {
            let size = Witness::Update(witness.clone()).proof().unwrap().len();
            assert!(size <= MAX_WITNESS, "{size}");
        }
        let b = before.check().unwrap();
        let a = after.check().unwrap();
        assert_eq!(a.network, b.network);
        assert_eq!(Some(&a.committee), b.next_committee.as_ref());
        assert!(a.next_committee.is_some() && a.next_committee != b.next_committee);
        assert_eq!(
            (b.finalized_slot, a.finalized_slot),
            (11_290_112, 11_297_184)
        );
        // The execution blocks: the finalized block's own payload before
        // the fork; after it, the block the finalized block builds on,
        // read from its header of 23 members.
        assert_eq!(b.execution.block_number, 11_849_735);
        assert_eq!(a.execution.block_number, 11_856_686);
        assert_eq!(
            a.execution.block_hash,
            "9a8acc058dffdb10c5a143b937608aff8eb8d61ae94771a95b319529dbe7543d"
        );
        let ExecutionProof::BuiltOn(built_on) = &after.execution else {
            panic!()
        };
        assert_eq!(execution_header(&built_on.header).unwrap(), a.execution);
    }
    /// THE CHECKPOINT AFTER THE FORK: the committee is under the state at
    /// Gloas's place (2945), and the block is the one the checkpoint's
    /// beacon block builds on.
    #[test]
    fn saved_sepolia_gloas_checkpoint() {
        let b = bootstrap();
        assert!(b.header.slot > FORK);
        assert_eq!(b.committee_branch.len(), 11);
        let fact = b.check().unwrap();
        assert_eq!(fact.slot, 11_843_168);
        assert_eq!(fact.network, after().check().unwrap().network);
        assert_eq!(fact.execution.block_number, 12_382_586);
        assert_eq!(
            fact.execution.block_hash,
            "f0ec65113bd755dd9b78d37406a78ab7cf0af0b4db26045e6a62d1046e1eb012"
        );
    }
    fn refused<T: std::fmt::Debug>(checked: Result<T>, why: &str) {
        assert_eq!(checked.unwrap_err(), why);
    }
    /// GLOAS'S PROOFS ARE NOT READ AT THE OLD PLACES, NOR THE OLD ONES AT
    /// GLOAS'S: with a schedule that gives a slot the layout of the other
    /// side of the fork, every real proof is refused, and for its length
    /// (no branch of one layout is as long as the other's).
    #[test]
    fn a_proof_is_not_read_at_the_places_of_another_fork() {
        // Sepolia's schedule with its Gloas fork read as one more fork of
        // Electra's layout: the same versions, so the signature is right.
        let mut u = after();
        u.network.forks[3].layout = Layout::Electra;
        refused(u.check(), "Merkle branch length");
        let mut b = bootstrap();
        b.network.forks[3].layout = Layout::Electra;
        refused(b.check(), "Merkle branch length");
        // And the reverse: Fulu's fork read as Gloas's.
        let mut u = before();
        u.network.forks[2].layout = Layout::Gloas;
        refused(u.check(), "Merkle branch length");
    }
    /// THE DOMAIN HAS THE VERSION OF THE SIGNATURE'S SIDE OF THE FORK, and
    /// of no other fork of the schedule.
    #[test]
    fn the_signature_is_under_the_version_of_its_side_of_the_fork() {
        // The version of the wrong side, on each side.
        let mut u = after();
        u.network.forks[3].version = "90000075".into();
        refused(u.check(), "Invalid Ethereum BLS signature");
        let mut u = before();
        u.network.forks[2].version = "90000076".into();
        refused(u.check(), "Invalid Ethereum BLS signature");
        // The versions of the forks a signature is NOT of are not read.
        let mut u = after();
        for fork in &mut u.network.forks[..3] {
            fork.version = "00000000".into();
        }
        u.check().unwrap();
        let mut u = before();
        u.network.forks[3].version = "00000000".into();
        u.check().unwrap();
    }
    /// THE FACTS ARE THOSE OF THE HEADER THAT HASHES TO THE PROVEN HASH,
    /// and of no other: another block's header (here the checkpoint's, a
    /// real header of the same form) under this update's branch, or this
    /// header with one byte of its state root changed, is refused.
    #[test]
    fn a_header_that_does_not_hash_to_the_proven_hash_is_refused() {
        let other = bootstrap();
        let ExecutionProof::BuiltOn(other) = other.execution else {
            panic!()
        };
        let mut u = after();
        let ExecutionProof::BuiltOn(proof) = &mut u.execution else {
            panic!()
        };
        let own = std::mem::replace(&mut proof.header, other.header.clone());
        execution_header(&other.header).unwrap();
        refused(u.check(), "Merkle branch mismatch");

        let ExecutionProof::BuiltOn(proof) = &mut u.execution else {
            panic!()
        };
        let state_root = execution_header(&own).unwrap().state_root;
        let mut changed = state_root.clone().into_bytes();
        changed[0] = if changed[0] == b'0' { b'1' } else { b'0' };
        proof.header = own.replace(&state_root, std::str::from_utf8(&changed).unwrap());
        assert_ne!(proof.header, own);
        assert_ne!(
            execution_header(&proof.header).unwrap().state_root,
            state_root
        );
        refused(u.check(), "Merkle branch mismatch");

        // (Put back, it is taken.)
        let ExecutionProof::BuiltOn(proof) = &mut u.execution else {
            panic!()
        };
        proof.header = own;
        u.check().unwrap();
    }
    /// EACH FORM ONLY ON ITS SIDE OF THE FORK, with real proofs: a real
    /// header built on, given for a slot before the fork, and a real
    /// payload header given for a slot after it, are refused for their
    /// form, before any branch is looked at.
    #[test]
    fn the_form_of_the_other_side_of_the_fork_is_refused() {
        let (mut b, mut a) = (before(), after());
        std::mem::swap(&mut b.execution, &mut a.execution);
        refused(
            b.check(),
            "Before Gloas the execution proof is the payload header",
        );
        refused(
            a.check(),
            "A Gloas slot has no execution payload header: prove the header it builds on",
        );
    }
}

#[test]
fn the_second_finality_for_one_slot_is_valid_but_conflicting() {
    let f = fixture();
    let other = fixtures::conflicting(&f);
    let recorded = &f["proofs"]["completed_update"]["fact"]["fact"];
    assert_eq!(
        other["fact"]["fact"]["finalized_slot"],
        recorded["finalized_slot"]
    );
    assert_ne!(
        other["fact"]["fact"]["finalized_root"],
        recorded["finalized_root"]
    );
}

#[test]
fn checked_proofs_borrow_both_committees_and_every_trie_node() {
    use ethrelay_core::wire::{
        FinalityPsszAccessors, LogPsszAccessors, MembersPsszAccessors, Proof, ProofPsszAccessors,
    };
    use psio::pssz_view::PsszView;
    let f = fixture();
    let pack = |name: &str| witness(&f["proofs"][name]["witness"]).proof().unwrap();
    let borrowed = |proof: &[u8], field: &[u8]| {
        let outer = proof.as_ptr_range();
        let inner = field.as_ptr_range();
        assert!(!field.is_empty());
        assert!(outer.start <= inner.start && inner.end <= outer.end);
    };

    let finality = pack("completed_update");
    let update = PsszView::<Proof>::new_strict(&finality)
        .unwrap()
        .as_Update()
        .unwrap();
    for members in [update.committee(), update.next().get().unwrap()] {
        let keys = members.keys();
        assert_eq!(keys.len(), 512);
        borrowed(&finality, keys.bytes());
        for key in keys.iter() {
            assert_eq!(key.bytes().len(), 48);
            borrowed(&finality, key.bytes());
        }
    }

    let receipt = pack("deposit");
    let log = PsszView::<Proof>::new_strict(&receipt)
        .unwrap()
        .as_Receipt()
        .unwrap();
    assert!(!log.nodes().is_empty());
    for node in log.nodes().iter() {
        borrowed(&receipt, node.bytes());
    }
}
