//! One file of kept replies: a list of entries, compressed. The newest ones
//! come first, so the old ones go first.

use std::collections::HashMap;
use std::io::{Read as _, Write as _};

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use ikarita_exec::Source;

/// The most bytes of the replies of one file, before the compression.
const MOST: usize = 16 << 20;

/// The most bytes of one file.
const MOST_ON_DISK: usize = 4 << 20;

/// The bytes of replies that this run did not use and that can stay in a
/// small repository. In a larger one, they can be as many as the used ones.
const OLD: usize = 512 << 10;

/// The replies to one request for different contents of its file: the working
/// folder, the index and some commits.
const CONTENTS: usize = 4;

/// The bytes of an entry before its reply.
const HEAD: usize = 32 + 32 + 4;

#[derive(Default)]
pub(super) struct Shard {
    /// None: nothing is read from the disk yet.
    entries: Option<Vec<Entry>>,
    /// The entries of each request, by its hash.
    slots: HashMap<Source, Vec<usize>>,
    changed: bool,
    /// The bytes of the file, still compressed, and the number of its entries:
    /// they are the first ones.
    file: Vec<u8>,
    of_file: usize,
}

struct Entry {
    slot: Source,
    source: Source,
    /// None: the text is only in the bytes of the file (`free`).
    reply: Option<Vec<u8>>,
    used: bool,
}

impl Shard {
    /// The entries of a file; none for one that is not whole.
    pub(super) fn from_bytes(file: Vec<u8>) -> Shard {
        let found = decode(&file).unwrap_or_default();
        let mut shard = Shard {
            entries: Some(Vec::new()),
            of_file: found.len(),
            file,
            ..Shard::default()
        };
        for (slot, source, reply) in found {
            shard.add(Entry {
                slot,
                source,
                reply: Some(reply),
                used: false,
            });
        }
        shard
    }

    /// Frees the texts that are in the file: a reader takes each one time.
    pub(super) fn free(&mut self) {
        for entry in self.entries.iter_mut().flatten().take(self.of_file) {
            entry.reply = None;
        }
    }

    /// Reads the freed texts again, from the same bytes.
    fn fill(&mut self) {
        let entries = self.entries.as_deref_mut().unwrap_or_default();
        if entries.iter().all(|entry| entry.reply.is_some()) {
            return;
        }
        let found = decode(&self.file).unwrap_or_default();
        for (entry, (_, _, reply)) in entries.iter_mut().zip(found) {
            entry.reply.get_or_insert(reply);
        }
    }

    pub(super) fn is_read(&self) -> bool {
        self.entries.is_some()
    }

    pub(super) fn is_changed(&self) -> bool {
        self.changed
    }

    /// True when a reply to the request is kept, for some content.
    pub(super) fn has(&self, slot: &Source) -> bool {
        self.slots.contains_key(slot)
    }

    /// The reply to the request for this content.
    pub(super) fn reply(&mut self, slot: &Source, source: &Source) -> Option<Vec<u8>> {
        let at = self.find(slot, source)?;
        self.fill();
        let entry = self.entries.as_mut()?.get_mut(at)?;
        entry.used = true;
        entry.reply.clone()
    }

    fn find(&self, slot: &Source, source: &Source) -> Option<usize> {
        let entries = self.entries.as_ref()?;
        let mut same = self.slots.get(slot)?.iter();
        same.find(|at| entries[**at].source == *source).copied()
    }

    /// Keeps a new reply.
    pub(super) fn keep(&mut self, slot: Source, source: Source, reply: &[u8]) {
        if self.find(&slot, &source).is_some() {
            return;
        }
        self.changed = true;
        self.add(Entry {
            slot,
            source,
            reply: Some(reply.to_owned()),
            used: true,
        });
    }

    fn add(&mut self, entry: Entry) {
        let entries = self.entries.get_or_insert_default();
        self.slots
            .entry(entry.slot)
            .or_default()
            .push(entries.len());
        entries.push(entry);
    }

    /// The bytes of the file, when it changes: the entries of this run, then
    /// the older ones that have room.
    pub(super) fn packed(&mut self) -> Option<Vec<u8>> {
        if !self.changed {
            return None;
        }
        self.fill();
        let entries = self.entries.as_ref()?;
        let mut most = MOST;
        loop {
            let bytes = pack(entries, most)?;
            if bytes.len() <= MOST_ON_DISK {
                return Some(bytes);
            }
            most /= 2;
        }
    }
}

/// The compressed entries that have room in `most` bytes.
fn pack(entries: &[Entry], most: usize) -> Option<Vec<u8>> {
    let size = |entry: &Entry| HEAD + entry.reply.as_ref().map_or(0, Vec::len);
    let (used, old): (Vec<_>, Vec<_>) = entries.iter().partition(|entry| entry.used);
    let used_bytes: usize = used.iter().map(|entry| size(entry)).sum();
    let mut room = most.min(used_bytes + used_bytes.max(OLD));
    let mut contents: HashMap<Source, usize> = HashMap::new();
    let mut out = ZlibEncoder::new(Vec::new(), Compression::fast());
    for entry in used.into_iter().chain(old) {
        let same = contents.entry(entry.slot).or_default();
        *same += 1;
        if *same > CONTENTS || size(entry) > room {
            continue;
        }
        room -= size(entry);
        let reply = entry.reply.as_deref()?;
        let length = u32::try_from(reply.len()).ok()?.to_le_bytes();
        for part in [&entry.slot[..], &entry.source, &length, reply] {
            out.write_all(part).ok()?;
        }
    }
    out.finish().ok()
}

fn decode(bytes: &[u8]) -> Option<Vec<(Source, Source, Vec<u8>)>> {
    let mut raw = Vec::new();
    let most = MOST as u64 + 1;
    ZlibDecoder::new(bytes)
        .take(most)
        .read_to_end(&mut raw)
        .ok()?;
    if raw.len() > MOST {
        return None;
    }
    let mut entries = Vec::new();
    let mut rest = raw.as_slice();
    while !rest.is_empty() {
        let (slot, after) = rest.split_first_chunk::<32>()?;
        let (source, after) = after.split_first_chunk::<32>()?;
        let (length, after) = after.split_first_chunk::<4>()?;
        let length = usize::try_from(u32::from_le_bytes(*length)).ok()?;
        let (reply, after) = after.split_at_checked(length)?;
        entries.push((*slot, *source, reply.to_owned()));
        rest = after;
    }
    Some(entries)
}

#[cfg(test)]
mod tests;
