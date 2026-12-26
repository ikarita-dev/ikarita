//! The commands of this version of the tool, in one place (10a, "Help and
//! version"): the help of the tool lists them, the message of an unknown
//! command names them, and the parse of the arguments knows them. Each
//! build step that adds a command adds it here (16c). The texts of the
//! setup came with the command `hook` (step 14).

use ikarita_model::NAME;

use super::args::Topic;

/// One command of the binary, as the help of the tool shows it. In each
/// text, `{name}` stands for the name of the tool.
pub struct Listed {
    pub name: &'static str,
    pub topic: Topic,
    /// The words after the name in its line of `Commands:`, for example
    /// `[position]`; empty for none.
    pub usage: &'static str,
    pub summary: &'static str,
    /// Its lines of `Examples:`: the arguments after the name of the tool,
    /// and what the example does.
    pub examples: &'static [(&'static str, &'static str)],
}

/// The commands of this version, in the order of the help (10a).
pub const COMMANDS: &[Listed] = &[
    Listed {
        name: "map",
        topic: Topic::Map,
        usage: "",
        summary: "Write the map of the code to docs/{name}/",
        examples: &[
            ("map", "write the map; commit docs/{name}/"),
            ("map --json --dry-run", "print the map data; write nothing"),
        ],
    },
    Listed {
        name: "check",
        topic: Topic::Check,
        usage: "",
        summary: "Fail when docs/{name}/ is not the map of the code",
        examples: &[("check", "in CI: fail when the map is old")],
    },
    Listed {
        name: "open",
        topic: Topic::Open,
        usage: "[position]",
        summary: "Open the interactive map in the browser",
        examples: &[(
            "open 'view=change'",
            "see what changed since your last look",
        )],
    },
    Listed {
        name: "describe",
        topic: Topic::Describe,
        usage: "<part>",
        summary: "Write the description of a part in the description file",
        examples: &[("describe --stale", "list the texts older than their code")],
    },
    Listed {
        name: "comment",
        topic: Topic::Comment,
        usage: "",
        summary: "Print the text of a pull request comment; send nothing",
        examples: &[(
            "comment --since main",
            "what your branch changes, and the URLs to check",
        )],
    },
    Listed {
        name: "share",
        topic: Topic::Share,
        usage: "[position]",
        summary: "Send a locked snapshot to a share service; print a link",
        examples: &[("share --days 7", "make a link that stops after 7 days")],
    },
    Listed {
        name: "unshare",
        topic: Topic::Unshare,
        usage: "<link>",
        summary: "Delete a shared link now",
        examples: &[],
    },
    Listed {
        name: "skill",
        topic: Topic::Skill,
        usage: "",
        summary: "Install the skill that tells an agent how to use {name}",
        examples: &[],
    },
    Listed {
        name: "hooks",
        topic: Topic::Hooks,
        usage: "",
        summary: "Add the git hooks of {name} where git looks for hooks",
        examples: &[],
    },
    Listed {
        name: "hook",
        topic: Topic::Hook,
        usage: "<event>",
        summary: "Only for the git hooks that {name} installs",
        examples: &[],
    },
];

/// The text with the name of the tool in place of `{name}`.
fn named(text: &str) -> String {
    text.replace("{name}", NAME)
}

/// The topic of the help of a command of this version.
#[must_use]
pub fn topic_of(word: &str) -> Option<Topic> {
    COMMANDS
        .iter()
        .find(|command| command.name == word)
        .map(|command| command.topic)
}

/// True when this version has the setup of the first map: the git hooks
/// and the CI job file. They come with the command `hook` (16c, step 14).
#[must_use]
pub fn has_setup() -> bool {
    COMMANDS.iter().any(|command| command.name == "hook")
}

/// The lines under `Commands:` of the help of the tool.
#[must_use]
pub fn command_lines() -> String {
    COMMANDS
        .iter()
        .map(|command| {
            let call = format!("{} {}", command.name, command.usage);
            format!("  {:<19}{}\n", call.trim_end(), named(command.summary))
        })
        .collect()
}

/// The lines under `Examples:` of the help of the tool.
#[must_use]
pub fn example_lines() -> String {
    COMMANDS
        .iter()
        .flat_map(|command| command.examples)
        .map(|(args, what)| {
            let call = format!("{NAME} {args}");
            format!("  {call:<33}{}\n", named(what))
        })
        .collect()
}

/// The commands that the message of an unknown command names: each
/// command except `hook`, joined with `, ` and a last ` and ` (10d).
#[must_use]
pub fn names_in_words() -> String {
    let names: Vec<&str> = COMMANDS
        .iter()
        .map(|command| command.name)
        .filter(|name| *name != "hook")
        .collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => (*last).to_owned(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_of_the_help() {
        assert_eq!(
            command_lines(),
            format!(
                "  map                Write the map of the code to docs/{NAME}/\n  check              Fail when docs/{NAME}/ is not the map of the code\n  open [position]    Open the interactive map in the browser\n  describe <part>    Write the description of a part in the description file\n  comment            Print the text of a pull request comment; send nothing\n  share [position]   Send a locked snapshot to a share service; print a link\n  unshare <link>     Delete a shared link now\n  skill              Install the skill that tells an agent how to use {NAME}\n  hooks              Add the git hooks of {NAME} where git looks for hooks\n  hook <event>       Only for the git hooks that {NAME} installs\n"
            )
        );
        assert!(example_lines().starts_with(&format!(
            "  {NAME} map                      write the map; commit docs/{NAME}/\n"
        )));
    }

    #[test]
    fn the_names_in_words() {
        assert_eq!(
            names_in_words(),
            "map, check, open, describe, comment, share, unshare, skill and hooks"
        );
        assert_eq!(topic_of("hooks"), Some(Topic::Hooks));
        assert!(has_setup());
        assert_eq!(topic_of("hook"), Some(Topic::Hook));
        assert_eq!(topic_of("check"), Some(Topic::Check));
        assert_eq!(topic_of("open"), Some(Topic::Open));
        assert_eq!(topic_of("share"), Some(Topic::Share));
        assert_eq!(topic_of("unshare"), Some(Topic::Unshare));
    }
}
