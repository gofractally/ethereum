//! External JSON proof files end here. Only typed fields and binary
//! witness bytes cross the client-plugin boundary.
use ethereum_client_api::{ProofStep, MAX_PROOF_BYTES, MAX_STEPS};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileStep {
    fact: ethrelay_core::Fact,
    witness: ethrelay_core::Witness,
    block: Option<String>,
    batch: Option<u64>,
    child: Option<String>,
}

impl FileStep {
    fn into_step(self) -> Result<ProofStep, String> {
        Ok(ProofStep {
            fact: self.fact,
            proof: self.witness.proof()?,
            block: self.block.as_deref().map(ethrelay_core::bytes).transpose()?,
            batch: self.batch,
            child: self.child.as_deref().map(ethrelay_core::bytes).transpose()?,
        })
    }
}

pub fn read(bytes: &[u8]) -> Result<Vec<ProofStep>, String> {
    use serde_json::Value;
    if bytes.len() > MAX_PROOF_BYTES {
        return Err(format!("a proof file is at most {MAX_PROOF_BYTES} bytes"));
    }
    let invalid = |e| format!("this is not a proof step (a fact and its witness, as JSON): {e}");
    let value: Value = serde_json::from_slice(bytes).map_err(invalid)?;
    let steps = match value {
        Value::Array(steps) => steps,
        Value::Object(mut answer) if answer.contains_key("steps") || answer.contains_key("pending") => {
            if answer.get("pending").and_then(Value::as_bool) == Some(true) {
                let why = answer.get("message").and_then(Value::as_str).unwrap_or("nothing to publish yet");
                return Err(format!("the proof source says it is not ready: {}", why.chars().take(200).collect::<String>()));
            }
            match answer.remove("steps") {
                Some(Value::Array(steps)) => steps,
                _ => return Err("`steps` is a list".into()),
            }
        }
        one => vec![one],
    };
    if steps.is_empty() || steps.len() > MAX_STEPS {
        return Err(format!("provide between one and {MAX_STEPS} proof steps"));
    }
    steps.into_iter().enumerate().map(|(n, value)| {
        serde_json::from_value::<FileStep>(value)
            .map_err(invalid)
            .and_then(FileStep::into_step)
            .map_err(|e| format!("step {}: {e}", n + 1))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn imports_external_files_once_and_only_sends_binary_steps() {
        let source: Value = serde_json::from_slice(include_bytes!(
            "../../ethrelay-core/fixtures/relay-fixture.json"
        )).unwrap();
        let event = &source["proofs"]["deposit"];
        let step = json!({
            "fact": event["fact"],
            "witness": event["witness"],
            "block": source["evm"]["deposit"]["block"]["hash"]
        });
        for form in [step.clone(), json!([step]), json!({"steps":[step]})] {
            let steps = read(&serde_json::to_vec(&form).unwrap()).unwrap();
            let bytes = psio::to_pssz(&steps);
            let decoded: Vec<ProofStep> = psio::from_pssz(&bytes).unwrap();
            assert_eq!(decoded.len(), 1);
            let first = &decoded[0];
            assert_eq!(first.block, Some(ethrelay_core::bytes(step["block"].as_str().unwrap()).unwrap()));
            assert_eq!(ethrelay_core::wire::verify(&first.proof).unwrap(), first.fact);
            assert_eq!(ethrelay_core::hex(first.fact.commitment()), event["claim"]);
            assert!(!bytes.windows(7).any(|x| x == b"witness"));
        }
    }

    #[test]
    fn refuses_bad_files_before_any_plugin_call() {
        assert!(read(br#"{"pending":true,"message":"wait"}"#).unwrap_err().contains("wait"));
        assert!(read(b"[]").is_err());
        assert!(read(br#"{"steps":[{}]}"#).is_err());
        assert!(read(&vec![0; MAX_PROOF_BYTES + 1]).is_err());
    }
}
