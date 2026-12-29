//! `<name> comment --on` (37b): writes the CI job file that posts the comment
//! on GitHub, with or without the link to the map (D1047, D1121).

use super::Options;
use super::link::DAYS;
use crate::code_tree::CodeTree;
use crate::commands::{Run, code_map_of_tree};
use crate::errors::ErrorMessage;
use crate::messages::{bad_service, comment_job_exists, comment_job_not_release, write_failed};
use crate::output::json_document;
use crate::repository::Repository;
use crate::setup::ci_job::JobFile;
use crate::setup::comment_job::{Links, comment_job_path, write_comment_job};
use crate::sharing::address::{Address, given_service};
use ikarita_model::NAME;

/// Runs `comment --on`. It never writes over a file that a person changed.
/// With the link, it first says who can open the map (D1121).
///
/// # Errors
///
/// `comment-job-not-release`, `bad-service`, `comment-job-exists`,
/// `write-failed`, and the error of a reader.
pub fn turn_on(run: &mut Run, options: &Options) -> Result<i32, ErrorMessage> {
    let path = comment_job_path();
    if !run.release {
        return Err(comment_job_not_release(&path));
    }
    let links = if options.link {
        let given = given_service(options.service, run.env);
        Links::To(Address::parse(&given).ok_or_else(|| bad_service(&given))?)
    } else {
        Links::Off
    };
    let repository = Repository::open(run.folder, run.env)?;
    let code = CodeTree::working(&repository);
    let map = code_map_of_tree(&code, run.search_path())?.map;
    if let (Links::To(address), false) = (&links, options.json) {
        run.output.result(&who_can_open(address));
    }
    let done = write_comment_job(&repository.root, run.version, &map, &links);
    let is_new = match done.map_err(|error| write_failed(&path, &error))? {
        JobFile::Written => true,
        JobFile::Same => false,
        JobFile::NotWritten => return Err(comment_job_exists(&path)),
    };
    let service = links.service();
    run.output.result(&if options.json {
        let value = serde_json::json!({
            "path": path,
            "written": is_new,
            "link": service.is_some(),
            "service": service,
        });
        json_document("commentJob", &value)
    } else {
        words(&path, is_new, options.link)
    });
    Ok(0)
}

/// Who gets the map and who can open it: the text that the owner accepted.
fn who_can_open(address: &Address) -> String {
    let host = match address.port {
        Some(port) => format!("{}:{port}", address.host),
        None => address.host.clone(),
    };
    format!(
        "\
GitHub sends a locked map to {host} at each push. {host} cannot read it, because the key is only in the link.
Each person who can read the pull request can open the map. In a public repository, this is everybody. In a private one, it is only your team.
Each map stops after {DAYS} days.

"
    )
}

fn words(path: &str, is_new: bool, has_link: bool) -> String {
    let form = if has_link {
        ", with the link to the map"
    } else {
        ""
    };
    let what = if is_new {
        format!("Wrote {path}. Commit it to turn the comment on{form}.")
    } else {
        format!("The comment is on already{form}: {path} has this text.")
    };
    let link = if has_link {
        format!("To turn only the link off, run \"{NAME} comment --on\".")
    } else {
        format!(
            "The comment has no link to the map. To turn it on, run \"{NAME} comment --on --link\"."
        )
    };
    format!(
        "{what}
On GitHub, each pull request gets one comment: what changed, and the URLs to check.
The comment is updated at each push. For a fork, the text is in the summary of the job, with no link.
The job that can write sees no code; the job that reads the code cannot write.
{link}
To turn the comment off, delete the file.
"
    )
}
