//! The link of `comment --link` to the map (37a, D1121 to D1124): the shared
//! map of the change for 7 days, or none; and the command that opens the map
//! on the computer of the reader.

use std::ffi::OsString;

use ikarita_model::NAME;

use crate::commands::Run;
use crate::commands::now::Now;
use crate::commands::share::{check_record, send};
use crate::comment::Link;
use crate::errors::ErrorMessage;
use crate::history::{is_commit, point_words};
use crate::messages::{bad_service, no_link};
use crate::position::Position;
use crate::repository::Repository;
use crate::sharing::address::{Address, given_service};
use crate::sharing::record;

/// The life of a map of a comment (D1123).
pub const DAYS: u32 = 7;

/// The variable of GitHub with the name of the branch that gets the change.
const BASE_BRANCH: &str = "GITHUB_BASE_REF";

/// Shares the map of the change from the first commit to the second one,
/// which a person knows. An error is a warning: the comment comes also with
/// no link.
pub fn link(
    run: &mut Run,
    repository: &Repository,
    service: Option<&str>,
    points: (&str, &str),
    since: Option<&str>,
) -> Option<Link> {
    match made(run, repository, service, points, since) {
        Ok(link) => Some(link),
        Err(error) => {
            run.output.warning(no_link(&error.reason));
            None
        }
    }
}

fn made(
    run: &mut Run,
    repository: &Repository,
    service: Option<&str>,
    (base, commit): (&str, &str),
    since: Option<&str>,
) -> Result<Link, ErrorMessage> {
    let given = given_service(service, run.env);
    let address = Address::parse(&given).ok_or_else(|| bad_service(&given))?;
    let record = record::record_path(run.env, run.folder);
    if let Ok(path) = &record {
        check_record(path)?;
    }
    let position = Position::parse("view=change")?;
    let mut now = Now::make(run, repository, &position, Some(base), true, false)?;
    // No person knows the merge that a CI job has: the page names the same
    // commit as the comment.
    if let Some(own) = &mut now.commit {
        commit.clone_into(&mut own.id);
    }
    // The page names the branch that gets the change, not only its commit.
    if let Some(name) = name_of_base(run.env, since, base) {
        now.compared.since = Some(point_words(name, base));
    }
    let sent = send(run, &now, &address, DAYS, record)?;
    Ok(Link {
        url: sent.link,
        expires: sent.made.expires,
    })
}

/// The name of the point that the change is compared with: the one that a
/// person gave, else the branch that gets the pull request. None when only
/// the number of the commit is known.
fn name_of_base<'a>(
    env: &'a [(OsString, OsString)],
    since: Option<&'a str>,
    base: &str,
) -> Option<&'a str> {
    let given = since.filter(|name| !is_commit(name, base));
    given.or_else(|| base_branch(env))
}

fn base_branch(env: &[(OsString, OsString)]) -> Option<&str> {
    let (_, branch) = env.iter().rev().find(|(name, _)| name == BASE_BRANCH)?;
    branch.to_str().filter(|name| !name.is_empty())
}

/// The command that opens the map of the change: with the revision that the
/// person gave, or the branch that gets the pull request. A name that a shell
/// could read as something else is not in it: then it has the commit.
pub fn command(env: &[(OsString, OsString)], since: Option<&str>, base: &str) -> String {
    let name = since.or(base_branch(env)).filter(|name| is_plain(name));
    let name = name.unwrap_or(base.get(..7).unwrap_or(base));
    format!("{NAME} open --since {name}")
}

fn is_plain(name: &str) -> bool {
    let plain = |sign: u8| sign.is_ascii_alphanumeric() || b"._-/".contains(&sign);
    !name.is_empty() && !name.starts_with('-') && name.bytes().all(plain)
}

#[cfg(test)]
mod tests {
    use super::{command, name_of_base};

    #[test]
    fn the_command_has_only_a_name_that_no_shell_reads() {
        let of = |branch: &str, since| {
            let env = [("GITHUB_BASE_REF".into(), branch.into())];
            let text = command(&env, since, "0123456789abcdef");
            text.strip_prefix(super::NAME).map(str::to_owned)
        };
        let open = |name: &str| Some(format!(" open --since {name}"));
        assert_eq!(of("main", None), open("main"));
        assert_eq!(of("rel/1.x", None), open("rel/1.x"));
        assert_eq!(of("main", Some("dev")), open("dev"));
        for odd in [
            "", "-x", "a;b", "$(id)", "a`b`", "a b", "a|b", "a\nb", "\u{e9}",
        ] {
            assert_eq!(of(odd, None), open("0123456"), "{odd}");
        }
    }

    #[test]
    fn the_map_names_the_branch_and_not_only_its_commit() {
        const BASE: &str = "0123456789abcdef";
        let env = [("GITHUB_BASE_REF".into(), "main".into())];
        assert_eq!(name_of_base(&env, None, BASE), Some("main"));
        // A job that gives the commit of the base knows the branch too.
        assert_eq!(name_of_base(&env, Some(BASE), BASE), Some("main"));
        assert_eq!(name_of_base(&env, Some("dev"), BASE), Some("dev"));
        assert_eq!(name_of_base(&[], Some(BASE), BASE), None);
        assert_eq!(name_of_base(&[], None, BASE), None);
        let empty = [("GITHUB_BASE_REF".into(), "".into())];
        assert_eq!(name_of_base(&empty, None, BASE), None);
    }
}
