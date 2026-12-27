//! The lists of the facts with no spare room. The facts of all code files stay
//! in memory for the whole run, and most lists have one or two items: a list
//! that grows has room for four.

use serde::{Deserialize, Deserializer};

/// Reads a list of a reply and gives back the room that it does not use.
pub(crate) fn list<'de, D, T>(input: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let mut list = Vec::deserialize(input)?;
    list.shrink_to_fit();
    Ok(list)
}

#[cfg(test)]
mod tests {
    use crate::blocks::Block;
    use crate::parse::{Import, JsFile};

    #[test]
    fn a_list_of_a_reply_has_no_spare_room() {
        let import = Import {
            name: "./a".to_owned(),
            line: 1,
        };
        let block = Block {
            names: vec!["one".to_owned()],
            uses: vec!["two".to_owned()],
            members: vec!["two.of".to_owned()],
            ..Block::default()
        };
        let file = JsFile {
            imports: vec![import],
            blocks: vec![block],
            ..JsFile::default()
        };
        let reply = serde_json::to_vec(&file).expect("a reply");
        let read: JsFile = serde_json::from_slice(&reply).expect("the facts");
        assert_eq!(read, file);
        assert_eq!((read.imports.capacity(), read.blocks.capacity()), (1, 1));
        let own = &read.blocks[0];
        assert_eq!(own.names.capacity(), 1);
        assert_eq!((own.uses.capacity(), own.members.capacity()), (1, 1));
    }
}
