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
) -> Option<Link> {
    match made(run, repository, service, points) {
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
    let sent = send(run, &now, &address, DAYS, record)?;
    Ok(Link {
        url: sent.link,
        expires: sent.made.expires,
    })
}

/// The command that opens the map of the change: with the revision that the
/// person gave, or the branch that gets the pull request. A name that a shell
/// could read as something else is not in it: then it has the commit.
pub fn command(env: &[(OsString, OsString)], since: Option<&str>, base: &str) -> String {
    let branch = env.iter().rev().find(|(name, _)| name == BASE_BRANCH);
    let branch = branch.and_then(|(_, value)| value.to_str());
    let name = since.or(branch).filter(|name| is_plain(name));
    let name = name.unwrap_or(base.get(..7).unwrap_or(base));
    format!("{NAME} open --since {name}")
}

fn is_plain(name: &str) -> bool {
    let plain = |sign: u8| sign.is_ascii_alphanumeric() || b"._-/".contains(&sign);
    !name.is_empty() && !name.starts_with('-') && name.bytes().all(plain)
}

#[cfg(test)]
mod tests {
    use super::command;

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
}
