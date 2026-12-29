//! Bounded canonical RLP and Merkle-Patricia membership proofs.
use super::*;
#[derive(Clone, Copy)]
struct Item<'a> {
    raw: &'a [u8],
    data: &'a [u8],
    list: bool,
}
fn length(b: &[u8]) -> Result<usize> {
    ensure(
        !b.is_empty() && b.len() <= 8 && b[0] != 0,
        "Noncanonical RLP length",
    )?;
    b.iter().try_fold(0usize, |n, b| {
        n.checked_mul(256)
            .and_then(|n| n.checked_add(*b as usize))
            .ok_or_else(|| "RLP length overflow".into())
    })
}
fn item(b: &[u8]) -> Result<Item<'_>> {
    ensure(!b.is_empty(), "Truncated RLP")?;
    let tag = b[0];
    let (offset, size, list) = match tag {
        0..=0x7f => (0, 1, false),
        0x80..=0xb7 => (1, (tag - 0x80) as usize, false),
        0xb8..=0xbf => {
            let n = (tag - 0xb7) as usize;
            ensure(b.len() > n, "Truncated RLP length")?;
            let size = length(&b[1..=n])?;
            ensure(size >= 56, "Noncanonical long RLP")?;
            (n + 1, size, false)
        }
        0xc0..=0xf7 => (1, (tag - 0xc0) as usize, true),
        _ => {
            let n = (tag - 0xf7) as usize;
            ensure(b.len() > n, "Truncated RLP length")?;
            let size = length(&b[1..=n])?;
            ensure(size >= 56, "Noncanonical long RLP list")?;
            (n + 1, size, true)
        }
    };
    let end = offset.checked_add(size).ok_or("RLP overflow")?;
    ensure(end <= b.len(), "Truncated RLP payload")?;
    ensure(
        !(offset == 1 && !list && size == 1 && b[offset] < 0x80),
        "Noncanonical RLP byte",
    )?;
    Ok(Item {
        raw: &b[..end],
        data: &b[offset..end],
        list,
    })
}
fn exact(b: &[u8]) -> Result<Item<'_>> {
    let v = item(b)?;
    ensure(v.raw.len() == b.len(), "Trailing RLP bytes")?;
    Ok(v)
}
// All lists we index have a small protocol maximum. Keep their borrowed
// spans on the stack. The potentially long list of logs uses selected().
struct Fields<'a, const N: usize> {
    items: [Item<'a>; N],
    used: usize,
}
impl<'a, const N: usize> std::ops::Deref for Fields<'a, N> {
    type Target = [Item<'a>];
    fn deref(&self) -> &Self::Target {
        &self.items[..self.used]
    }
}
fn list<const N: usize>(v: Item<'_>) -> Result<Fields<'_, N>> {
    ensure(v.list, "Expected RLP list")?;
    let mut data = v.data;
    let mut result = Fields {
        items: [v; N],
        used: 0,
    };
    while !data.is_empty() {
        ensure(result.used < N, "RLP list limit")?;
        let c = item(data)?;
        data = &data[c.raw.len()..];
        result.items[result.used] = c;
        result.used += 1;
    }
    Ok(result)
}
fn selected(v: Item<'_>, index: usize, max: usize) -> Result<Item<'_>> {
    ensure(v.list, "Expected RLP list")?;
    let mut data = v.data;
    let mut result = None;
    let mut count = 0;
    while !data.is_empty() {
        ensure(count < max, "RLP list limit")?;
        let c = item(data)?;
        if count == index {
            result = Some(c);
        }
        data = &data[c.raw.len()..];
        count += 1;
    }
    result.ok_or_else(|| "Missing receipt log".into())
}
fn raw(v: Item<'_>) -> Result<&[u8]> {
    ensure(!v.list, "Expected RLP bytes")?;
    Ok(v.data)
}
fn number(v: Item<'_>) -> Result<u64> {
    let b = raw(v)?;
    ensure(
        b.len() <= 8 && (b.is_empty() || b[0] != 0),
        "RLP integer overflow or leading zero",
    )?;
    Ok(b.iter().fold(0, |n, b| (n << 8) | u64::from(*b)))
}
fn fixed<const N: usize>(v: Item<'_>) -> Result<[u8; N]> {
    raw(v)?
        .try_into()
        .map_err(|_| format!("RLP field must be {N} bytes"))
}
fn nibble(bytes: &[u8], index: usize) -> u8 {
    let byte = bytes[index / 2];
    if index % 2 == 0 {
        byte >> 4
    } else {
        byte & 15
    }
}
fn key_rlp(n: u64, buffer: &mut [u8; 9]) -> &[u8] {
    if n < 128 {
        buffer[0] = if n == 0 { 0x80 } else { n as u8 };
        return &buffer[..1];
    }
    let first = (n.leading_zeros() / 8) as usize;
    buffer[1..].copy_from_slice(&n.to_be_bytes());
    buffer[first] = 0x80 + (8 - first) as u8;
    &buffer[first..]
}
pub fn trie_value(root: Hash, key: &[u8], proof: &[String]) -> Result<Vec<u8>> {
    ensure(
        !proof.is_empty() && proof.len() <= 64,
        "Trie proof node limit",
    )?;
    let nodes = proof
        .iter()
        .map(|p| {
            ensure(p.len() <= 65536, "Trie node size limit")?;
            hex::decode(p.strip_prefix("0x").unwrap_or(p)).map_err(|e| e.to_string())
        })
        .collect::<Result<Vec<_>>>()?;
    ensure(
        nodes.iter().map(Vec::len).sum::<usize>() <= 131072,
        "Trie proof byte limit",
    )?;
    Ok(trie_bytes(root, key, nodes.iter().map(Vec::as_slice))?.to_vec())
}
fn trie_bytes<'a>(
    root: Hash,
    key: &[u8],
    mut nodes: impl ExactSizeIterator<Item = &'a [u8]>,
) -> Result<&'a [u8]> {
    ensure(
        nodes.len() > 0 && nodes.len() <= 64,
        "Trie proof node limit",
    )?;
    let mut total = 0;
    let path_len = key.len().checked_mul(2).ok_or("Trie key length")?;
    let mut position = 0;
    let mut expected: Option<&[u8]> = None;
    for _ in 0..128 {
        // Embedded children are slices of a borrowed node. Following a
        // hashed reference consumes exactly one supplied node.
        let data = if expected.is_none_or(|s| s.len() == 32) {
            let n = nodes.next().ok_or("Missing trie node")?;
            ensure(n.len() <= 32768, "Trie node size limit")?;
            total += n.len();
            ensure(total <= 131072, "Trie proof byte limit")?;
            ensure(
                keccak(n).as_slice() == expected.unwrap_or(&root),
                "Trie node hash mismatch",
            )?;
            n
        } else {
            let expected = expected.expect("embedded child");
            ensure(
                !expected.is_empty() && expected.len() < 32,
                "Invalid trie child reference",
            )?;
            expected
        };
        let fields = list::<17>(exact(data)?)?;
        let next = if fields.len() == 17 {
            if position == path_len {
                ensure(nodes.len() == 0, "Unused trie proof nodes")?;
                let v = raw(fields[16])?;
                ensure(!v.is_empty(), "Trie value absent")?;
                return Ok(v);
            }
            let child = fields[nibble(key, position) as usize];
            position += 1;
            child
        } else {
            ensure(fields.len() == 2, "Invalid trie node arity")?;
            let encoded = raw(fields[0])?;
            ensure(!encoded.is_empty(), "Empty compact trie path")?;
            let flags = nibble(encoded, 0);
            ensure(
                flags <= 3 && (flags & 1 == 1 || nibble(encoded, 1) == 0),
                "Invalid compact trie path",
            )?;
            let start = if flags & 1 == 1 { 1 } else { 2 };
            let suffix_len = encoded.len() * 2 - start;
            ensure(
                suffix_len <= path_len - position
                    && (0..suffix_len)
                        .all(|i| nibble(key, position + i) == nibble(encoded, start + i)),
                "Trie path mismatch",
            )?;
            position += suffix_len;
            if flags & 2 != 0 {
                ensure(
                    position == path_len && nodes.len() == 0,
                    "Trie leaf does not consume key/proof",
                )?;
                return raw(fields[1]);
            }
            ensure(suffix_len != 0, "Empty trie extension")?;
            fields[1]
        };
        expected = Some(if next.list {
            ensure(next.raw.len() < 32, "Oversized embedded trie node")?;
            next.raw
        } else {
            let r = raw(next)?;
            ensure(r.len() == 32, "Missing or noncanonical hashed trie child")?;
            r
        });
    }
    Err("Trie traversal limit".into())
}
pub fn execution_header(encoded: &str) -> Result<ExecutionFact> {
    ensure(encoded.len() <= 4096, "Execution header size limit")?;
    let data =
        hex::decode(encoded.strip_prefix("0x").unwrap_or(encoded)).map_err(|e| e.to_string())?;
    header_bytes(&data)
}
pub fn header_bytes(data: &[u8]) -> Result<ExecutionFact> {
    ensure(data.len() <= 2048, "Execution header size limit")?;
    let f = list::<32>(exact(data)?)?;
    // 15 members before London, then 16 (London), 17 (Shanghai), 20
    // (Cancun), 21 (Prague) and 23 (Amsterdam, which comes with Gloas: the
    // block access list's hash, then the slot number, as Sepolia's headers
    // have them). No fork made a header of 18, 19 or 22. The members read
    // below kept their places through all of them.
    ensure(
        matches!(f.len(), 15 | 16 | 17 | 20 | 21 | 23),
        "Unsupported execution header layout",
    )?;
    Ok(ExecutionFact {
        block_hash: keccak(data),
        parent_hash: fixed::<32>(f[0])?,
        state_root: fixed::<32>(f[3])?,
        receipts_root: fixed::<32>(f[5])?,
        block_number: number(f[8])?,
    })
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReceiptProof {
    pub receipts_root: String,
    pub transaction_index: u64,
    pub log_index: u32,
    pub nodes: Vec<String>,
}
#[derive(
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    Clone,
    Debug,
    PartialEq,
    Eq,
)]
pub struct ReceiptFact {
    pub receipts_root: Hash,
    pub transaction_index: u64,
    pub log_index: u32,
    pub address: [u8; 20],
    pub topics: Vec<Hash>,
    pub data: Vec<u8>,
}
impl ReceiptProof {
    pub fn check(&self) -> Result<ReceiptFact> {
        match Witness::Receipt(self.clone()).check()? {
            Fact::Receipt(f) => Ok(f),
            _ => unreachable!(),
        }
    }
}
pub fn receipt_bytes<'a>(
    root: Hash,
    transaction_index: u64,
    log_index: u32,
    nodes: impl ExactSizeIterator<Item = &'a [u8]>,
) -> Result<ReceiptFact> {
    ensure(
        transaction_index <= 1_000_000 && log_index < 1024,
        "Receipt position limit",
    )?;
    let receipt = trie_bytes(root, key_rlp(transaction_index, &mut [0; 9]), nodes)?;
    ensure(!receipt.is_empty(), "Empty receipt")?;
    let payload = if receipt[0] < 0x80 {
        ensure((1..=4).contains(&receipt[0]), "Unsupported typed receipt")?;
        &receipt[1..]
    } else {
        receipt
    };
    let f = list::<4>(exact(payload)?)?;
    ensure(
        f.len() == 4 && number(f[0])? == 1,
        "Failed or malformed receipt",
    )?;
    let _ = number(f[1])?;
    ensure(raw(f[2])?.len() == 256, "RLP field must be 256 bytes")?;
    // Keep one borrowed log, validating the whole list and its bound even
    // when the requested log is the first of a thousand.
    let log = list::<3>(selected(f[3], log_index as usize, 1024)?)?;
    ensure(log.len() == 3, "Invalid receipt log")?;
    let address = fixed::<20>(log[0])?;
    let topics = list::<4>(log[1])?
        .iter()
        .copied()
        .map(fixed::<32>)
        .collect::<Result<Vec<_>>>()?;
    let data = raw(log[2])?;
    ensure(data.len() <= 8192, "Receipt log data limit")?;
    Ok(ReceiptFact {
        receipts_root: root,
        transaction_index,
        log_index,
        address,
        topics,
        data: data.to_vec(),
    })
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountProof {
    pub state_root: String,
    pub address: String,
    pub nodes: Vec<String>,
}
#[derive(
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    Clone,
    Debug,
    PartialEq,
    Eq,
)]
pub struct AccountFact {
    pub state_root: Hash,
    pub address: [u8; 20],
    pub nonce: u64,
    pub balance: Hash,
    pub storage_root: Hash,
    pub code_hash: Hash,
}
impl AccountProof {
    pub fn check(&self) -> Result<AccountFact> {
        match Witness::Account(self.clone()).check()? {
            Fact::Account(f) => Ok(f),
            _ => unreachable!(),
        }
    }
}
pub(super) fn account<'a>(
    root: Hash,
    address: [u8; 20],
    nodes: impl ExactSizeIterator<Item = &'a [u8]>,
) -> Result<AccountFact> {
    let data = trie_bytes(root, &keccak(&address), nodes)?;
    let f = list::<4>(exact(data)?)?;
    ensure(f.len() == 4, "Invalid account RLP")?;
    let balance = raw(f[1])?;
    ensure(
        balance.len() <= 32 && (balance.is_empty() || balance[0] != 0),
        "Invalid account balance",
    )?;
    let mut padded = [0; 32];
    padded[32 - balance.len()..].copy_from_slice(balance);
    Ok(AccountFact {
        state_root: root,
        address,
        nonce: number(f[0])?,
        balance: padded,
        storage_root: fixed::<32>(f[2])?,
        code_hash: fixed::<32>(f[3])?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_receipt_indices() {
        let mut buf = [0; 9];
        assert_eq!(key_rlp(0, &mut buf), [0x80]);
        assert_eq!(key_rlp(127, &mut buf), [127]);
        assert_eq!(key_rlp(128, &mut buf), [0x81, 128]);
        assert_eq!(key_rlp(256, &mut buf), [0x82, 1, 0]);
        assert_eq!(
            key_rlp(u64::MAX, &mut buf),
            [0x88, 255, 255, 255, 255, 255, 255, 255, 255]
        );
    }
    #[test]
    fn selected_log_borrows_and_checks_the_tail() {
        let source = [0xc3, 0x01, 0x02, 0x03];
        let logs = exact(&source).unwrap();
        assert_eq!(
            selected(logs, 0, 3).unwrap().raw.as_ptr(),
            source[1..].as_ptr()
        );
        assert!(selected(logs, 0, 2).is_err());
        assert!(selected(logs, 3, 3).is_err());
        let malformed = exact(&[0xc2, 0x01, 0xb8]).unwrap();
        assert!(selected(malformed, 0, 3).is_err());
    }
}
