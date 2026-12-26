//! What a class says for each name (33h): its methods, its attributes and
//! the methods that another object does.

use std::collections::{HashMap, HashSet};

use super::Role;
use crate::parse::{Member, RbFile};

/// What a class says for a name, for a fast search.
pub(in super::super) struct Names<'f> {
    pub members: HashMap<&'f str, &'f Member>,
    /// `attribute :user` of `Current`, and `attr_reader :user`.
    pub attributes: HashSet<&'f str>,
    /// `has_rich_text :body`.
    pub rich_texts: HashSet<&'f str>,
    /// `delegate :customer, to: :bike`: the object of each method.
    pub delegates: HashMap<&'f str, &'f str>,
}

impl<'f> Names<'f> {
    pub fn of(file: &'f RbFile, role: Role) -> Self {
        let mut names = Names {
            members: HashMap::new(),
            attributes: HashSet::new(),
            rich_texts: HashSet::new(),
            delegates: HashMap::new(),
        };
        for member in &file.inside.members {
            names.members.entry(&member.name).or_insert(member);
        }
        let macros = file.inside.macros.iter();
        for own in macros.filter(|own| own.within.is_none()) {
            let all = own.args.iter().map(String::as_str);
            match own.name.as_str() {
                "attr_reader" | "attr_accessor" => names.attributes.extend(all),
                // The one of another model is a value, not an object.
                "attribute" if role == Role::Current => names.attributes.extend(all),
                "has_rich_text" => names.rich_texts.extend(all),
                "delegate" => {
                    let to = own.option("to").and_then(<[String]>::first);
                    for name in all {
                        if let Some(to) = to.filter(|to| *to != name) {
                            names.delegates.entry(name).or_insert(to);
                        }
                    }
                }
                _ => {}
            }
        }
        names
    }
}
