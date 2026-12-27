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

/// The most bytes of one file: 128 MB for all the files of a reader.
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
}

struct Entry {
    slot: Source,
    source: Source,
    reply: Vec<u8>,
    used: bool,
}

impl Shard {
    /// The entries of a file; none for one that is not whole.
    pub(super) fn from_bytes(bytes: &[u8]) -> Shard {
        let mut shard = Shard {
            entries: Some(Vec::new()),
            ..Shard::default()
        };
        for (slot, source, reply) in decode(bytes).unwrap_or_default() {
            shard.add(Entry {
                slot,
                source,
                reply,
                used: false,
            });
        }
        shard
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
        let entries = self.entries.as_mut()?;
        let at = self.slots.get(slot)?;
        let at = at.iter().find(|at| entries[**at].source == *source)?;
        let entry = &mut entries[*at];
        entry.used = true;
        Some(entry.reply.clone())
    }

    /// Keeps a new reply.
    pub(super) fn keep(&mut self, slot: Source, source: Source, reply: &[u8]) {
        if self.reply(&slot, &source).is_some() {
            return;
        }
        self.changed = true;
        self.add(Entry {
            slot,
            source,
            reply: reply.to_owned(),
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
    pub(super) fn to_bytes(&self) -> Option<Vec<u8>> {
        let entries = self.entries.as_ref().filter(|_| self.changed)?;
        let mut most = MOST;
        loop {
            let bytes = packed(entries, most)?;
            if bytes.len() <= MOST_ON_DISK {
                return Some(bytes);
            }
            most /= 2;
        }
    }
}

/// The compressed entries that have room in `most` bytes.
fn packed(entries: &[Entry], most: usize) -> Option<Vec<u8>> {
    let size = |entry: &Entry| HEAD + entry.reply.len();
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
        let length = u32::try_from(entry.reply.len()).ok()?.to_le_bytes();
        for part in [&entry.slot[..], &entry.source, &length, &entry.reply] {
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
