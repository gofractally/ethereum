//! Historical RPC/test-fixture JSON adapter, used only by offline tests.
use ethrelay_core::{Fact, Witness};
use serde_json::{from_value, json, Value};
pub fn witness(raw: &Value) -> Witness {
    from_value(raw.clone()).unwrap()
}
pub fn fact(raw: &Value) -> Fact {
    from_value(raw.clone()).unwrap()
}
pub fn load(name: &str) -> Value {
    let text = match name {
        "relay-fixture.json" => include_str!("../../fixtures/relay-fixture.json"),
        "mainnet-bootstrap.json" => include_str!("../../fixtures/mainnet-bootstrap.json"),
        "mainnet-finality.json" => include_str!("../../fixtures/mainnet-finality.json"),
        "sepolia-before.json" => include_str!("../../fixtures/sepolia-before.json"),
        "sepolia-after.json" => include_str!("../../fixtures/sepolia-after.json"),
        "sepolia-bootstrap.json" => include_str!("../../fixtures/sepolia-bootstrap.json"),
        _ => panic!("Unknown fixture"),
    };
    serde_json::from_str(text).unwrap()
}
pub fn fixture() -> Value {
    load("relay-fixture.json")
}
/// The original test generator's additional signature of block 2 at
/// slot 9020. Its committee, block and all other paths are identical to
/// deposit_update. The canonical commitment guards the changed fields.
pub fn conflicting(f: &Value) -> Value {
    let mut p = f["proofs"]["deposit_update"].clone();
    let w = &mut p["witness"]["witness"];
    w["attested"]["slot"] = json!(9022);
    w["attested"]["state_root"] =
        json!("dc135c076970b6982d2b41ddb953bfffd638498d24d908f5134080af55957ea0");
    w["finalized"]["slot"] = json!(9020);
    w["next_branch"][1] = json!("35bb8c824b09f248a3772eba041d415b9d494ef0ecc00f7081aa8c50d2890bed");
    w["signature"]=json!("812281ca549424ed51601f342d91c8635cef28d3cb8b350f502b57b21dc965151ae67fa474dcd13ebee72881291282a11523e662df33205988369ce1c5bbaba9640e8baf2e9a2d1125557d421ba874959ed0c6ca088c719cd3cc92761ff0b9f7");
    w["signature_slot"] = json!(9023);
    let Fact::Update(fact) = witness(&p["witness"]).check().unwrap() else {
        panic!()
    };
    p["fact"]["fact"] = json!(fact);
    p["claim"] = json!("3dc9e1c8cbf3dbd3e1e1f430e3e386588df42774c210404f39fc0b2f724467c2");
    assert_eq!(
        ethrelay_core::hex(Fact::Update(fact).commitment()),
        p["claim"]
    );
    p
}
