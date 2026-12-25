//! The methods and the functions of the code, with their lines and with the name that a person knows (35a).

use std::collections::BTreeMap;

use ikarita_model::{FunctionLines, Stop};

use crate::parse::PhpFile;

/// The methods and the functions of a file, with the name of their class.
pub(super) fn lines(path: &str, file: &PhpFile) -> Vec<FunctionLines> {
    let methods = file.decls.iter().flat_map(|decl| {
        let class = decl.name.rsplit('\\').next().unwrap_or(&decl.name);
        let methods = decl.methods.iter();
        methods.map(move |method| (method.line, format!("{class}::{}", method.name)))
    });
    let names: BTreeMap<u32, String> = methods.collect();
    let members = file.inside.members.iter().skip(1);
    let found = members.filter_map(|member| {
        let mut own = names.range(member.first..=member.last);
        let name = match member.name.strip_suffix("()") {
            Some(name) => format!("{}()", name.rsplit('\\').next().unwrap_or(name)),
            None => own.next()?.1.clone(),
        };
        Some(FunctionLines {
            at: Stop::member(path, &member.name),
            name,
            first: member.first,
            last: member.last,
        })
    });
    found.collect()
}
