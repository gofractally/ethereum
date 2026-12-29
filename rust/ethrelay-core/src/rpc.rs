//! External relay file/RPC spelling. PSIO derives on the public service
//! types must not inherit serde tagging, conversion or object policies.
//! This adapter only uses serde traits; it never parses or stores JSON.
use super::*;
use serde::{Deserializer, Serializer};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ForkJson {
    epoch: u64,
    version: String,
    electra: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    gloas: bool,
}
impl TryFrom<ForkJson> for Fork {
    type Error = String;
    fn try_from(f: ForkJson) -> Result<Self> {
        Ok(Self {
            epoch: f.epoch,
            version: plain(&f.version)?,
            layout: match (f.electra, f.gloas) {
                (false, false) => Layout::Deneb,
                (true, false) => Layout::Electra,
                (true, true) => Layout::Gloas,
                (false, true) => return Err("A Gloas fork is after Electra".into()),
            },
        })
    }
}
impl From<Fork> for ForkJson {
    fn from(f: Fork) -> Self {
        Self {
            epoch: f.epoch,
            version: hex(f.version),
            electra: f.layout >= Layout::Electra,
            gloas: f.layout == Layout::Gloas,
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ExecutionJson {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fields: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    header: Option<String>,
    branch: Vec<String>,
}
impl TryFrom<ExecutionJson> for ExecutionProof {
    type Error = String;
    fn try_from(e: ExecutionJson) -> Result<Self> {
        let branch = e.branch;
        match (e.fields, e.header) {
            (Some(fields), None) => Ok(Self::Payload(Execution { fields, branch })),
            (None, Some(header)) => Ok(Self::BuiltOn(BuiltOn { header, branch })),
            _ => Err("An execution proof is either `fields` or `header`, with `branch`".into()),
        }
    }
}
impl From<ExecutionProof> for ExecutionJson {
    fn from(e: ExecutionProof) -> Self {
        match e {
            ExecutionProof::Payload(e) => Self {
                fields: Some(e.fields),
                header: None,
                branch: e.branch,
            },
            ExecutionProof::BuiltOn(e) => Self {
                fields: None,
                header: Some(e.header),
                branch: e.branch,
            },
        }
    }
}

impl Serialize for NetworkFork {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        ForkJson::from(self.clone()).serialize(s)
    }
}
impl<'de> Deserialize<'de> for NetworkFork {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        ForkJson::deserialize(d)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Fact", tag = "kind", content = "fact", deny_unknown_fields)]
enum ExternalFact {
    Bootstrap(BootstrapFact),
    Update(UpdateFact),
    Header(ExecutionFact),
    Receipt(ReceiptFact),
    Account(AccountFact),
}
impl Serialize for Fact {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        ExternalFact::serialize(self, s)
    }
}
impl<'de> Deserialize<'de> for Fact {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        ExternalFact::deserialize(d)
    }
}
