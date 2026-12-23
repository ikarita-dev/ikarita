//! The block of `AGENTS.md` in the hook (D340, 11a): `pre-commit` writes
//! the block as `map` does, and puts the file into the index of the
//! commit only when the file of the working folder was equal to the file
//! of that index before the write. So the hook never stages an edit of
//! the person that is not staged; then it says what to commit. After
//! `git commit <paths>`, `post-commit` gives the real index the file of
//! `HEAD` when the two differ only by the block.

use ikarita_git::IndexBlob;

use crate::agents::{AGENTS, CLAUDE, Merged, Written, merged, turned_off, write_blocks};
use crate::commands::Run;
use crate::messages::{agents_block_committed, agents_block_unstaged};
use crate::repository::Repository;
use crate::settings::{Settings, Template};

/// True when the bytes of the working folder before the write are the
/// bytes of the index (both absent counts).
fn was_staged(written: &Written, index: Option<&IndexBlob>) -> bool {
    match (&written.before, index) {
        (None, None) => true,
        (Some(before), Some(index)) => *before == index.bytes,
        _ => false,
    }
}

/// `pre-commit`: writes the block, and stages each file that had no
/// change outside the index.
pub fn blocks_in_hook(run: &mut Run, repository: &Repository, template: Option<Template>) {
    if turned_off(run.env) {
        return;
    }
    let git = repository.git();
    let root = &repository.root;
    for written in write_blocks(root, (run.version, template), run.output) {
        let staged = git
            .index_blob(root, None, written.name)
            .ok()
            .filter(|index| was_staged(&written, index.as_ref()))
            .is_some_and(|index| {
                let mode = index.as_ref().map_or("100644", |blob| blob.mode.as_str());
                git.set_index_blob(root, None, written.name, mode, &written.after)
                    .is_ok()
            });
        if staged {
            run.output.note(agents_block_committed(written.name));
        } else {
            run.output.note(agents_block_unstaged(written.name));
        }
    }
}

/// `post-commit`: after `git commit <paths>`, the real index can hold the
/// file before the block while `HEAD` holds it with the block. When the
/// file of the real index with the block is the file of `HEAD`, the real
/// index gets the file of `HEAD`. Each other change stays. A failure
/// changes nothing.
pub fn repair_blocks(run: &Run, repository: &Repository) {
    if turned_off(run.env) {
        return;
    }
    let git = repository.git();
    let root = &repository.root;
    // A bad settings file was named by pre-commit: here it counts as none.
    let template = Settings::load(root)
        .ok()
        .and_then(|(settings, _)| settings.template);
    for name in [AGENTS, CLAUDE] {
        let Ok(Some(head)) = git.blob_hash(root, "HEAD", name) else {
            continue;
        };
        let Ok(index) = git.index_blob(root, None, name) else {
            continue;
        };
        if index.as_ref().is_some_and(|blob| blob.hash == head) {
            continue;
        }
        let text = match &index {
            Some(blob) => match std::str::from_utf8(&blob.bytes) {
                Ok(text) => Some(text),
                Err(_) => continue,
            },
            None => None,
        };
        let Merged::Changed(with_block) = merged(text, run.version, template) else {
            continue;
        };
        let Ok(committed) = git.blob(root, &head) else {
            continue;
        };
        if with_block.as_bytes() == committed {
            let mode = index.as_ref().map_or("100644", |blob| blob.mode.as_str());
            let _ = git.set_index_entry(root, None, name, mode, &head);
        }
    }
}
