//! The words of a page (09b, "The words of a page"), the name and the
//! title of a part, and its summary (09a, "The description in the
//! header").

use ikarita_model::{FactKind, FactName, Interface, LeftOut, LeftOutReason, Output, Part, Role};

use super::text::{code_span, one_line};

/// The text of a code part with no description (D52).
pub(crate) const NO_DESCRIPTION: &str = "No description yet.";

/// The word of an output (D36).
const fn output_word(output: Output) -> &'static str {
    match output {
        Output::Library => "library",
        Output::Binary => "binary",
        Output::Worker => "Worker",
        Output::DesktopApp => "desktop app",
        Output::Website => "website",
    }
}

/// The quiet line of an App (19b, D203): `Not on the map: 50 tests, 4
/// helpers, 4 configuration files.`; `None` with no left-out file.
pub(crate) fn left_out_line(items: &[&LeftOut]) -> Option<String> {
    if items.is_empty() {
        return None;
    }
    let words: Vec<String> = items
        .iter()
        .map(|item| {
            let (one, more) = match item.reason {
                LeftOutReason::Tests => ("test", "tests"),
                LeftOutReason::Benchmarks => ("benchmark", "benchmarks"),
                LeftOutReason::Examples => ("example", "examples"),
                LeftOutReason::Stories => ("story", "stories"),
                LeftOutReason::Scripts => ("script", "scripts"),
                LeftOutReason::Helpers => ("helper", "helpers"),
                LeftOutReason::Configuration => ("configuration file", "configuration files"),
                LeftOutReason::Generated => ("generated file", "generated files"),
                LeftOutReason::Built => ("built file", "built files"),
                LeftOutReason::Types => ("file of types", "files of types"),
                LeftOutReason::Minified => ("minified file", "minified files"),
                LeftOutReason::Packaging => ("packaging file", "packaging files"),
                LeftOutReason::ThirdParty => ("third-party file", "third-party files"),
            };
            let word = if item.files == 1 { one } else { more };
            format!("{} {word}", item.files)
        })
        .collect();
    Some(format!("Not on the map: {}.", words.join(", ")))
}

/// The words of the outputs of a part that its own word does not already
/// say (D242, as on a box of the page): a `Vite website` is a website, and
/// a program is a binary. Joined with `, `, in the order of the model;
/// empty with no such output.
pub(crate) fn outputs(part: &Part) -> String {
    let said = part.word.to_lowercase();
    let words: Vec<&str> = part
        .outputs
        .iter()
        .filter(|output| **output != Output::Binary || !said.contains("program"))
        .map(|output| output_word(*output))
        .filter(|word| !said.contains(&word.to_lowercase()))
        .collect();
    words.join(", ")
}

/// The word of an interface type (D111).
pub(crate) const fn interface_word(interface: Interface) -> &'static str {
    match interface {
        Interface::Rest => "REST",
        Interface::Mcp => "MCP",
        Interface::Utcp => "UTCP",
        Interface::Cli => "CLI",
        Interface::Worker => "Worker",
        Interface::Desktop => "Desktop",
    }
}

/// The word of the fact of a relation; for `binding`, with the name of
/// the item of `found` as a code span.
pub(crate) fn relation_fact_word(fact: FactKind, name: Option<&str>) -> String {
    match fact {
        FactKind::CargoDependency => "Cargo dependency".to_owned(),
        FactKind::GoImport => "Go import".to_owned(),
        FactKind::PackageDependency => "package dependency".to_owned(),
        FactKind::Import => "import".to_owned(),
        FactKind::UseLine => "`use` line".to_owned(),
        FactKind::Path => "path in the code".to_owned(),
        FactKind::Binding => match name {
            Some(name) => format!("binding {}", code_span(name)),
            None => "binding".to_owned(),
        },
        // A Worker serves a website (19d): "serves `web/dist`".
        FactKind::ServedFolder | FactKind::ServedFolderAbove => match name {
            Some(name) => format!("serves {}", code_span(name)),
            None => "serves".to_owned(),
        },
        // 33b: "runs `GET /orders`", "shows `Orders/index.php`".
        FactKind::RunsRoute
        | FactKind::ShowsPage
        | FactKind::IncludesTemplate
        | FactKind::LoadsScript
        | FactKind::UsesSetting
        | FactKind::SendsMail => {
            let word = match fact {
                FactKind::RunsRoute => "runs",
                FactKind::ShowsPage => "shows",
                FactKind::IncludesTemplate => "includes",
                FactKind::LoadsScript => "loads",
                FactKind::UsesSetting => "uses",
                _ => "sends",
            };
            name.map_or_else(
                || word.to_owned(),
                |name| format!("{word} {}", code_span(name)),
            )
        }
        // 28a: "reads `public`".
        FactKind::ReadsFolder => match name {
            Some(name) => format!("reads {}", code_span(name)),
            None => "reads".to_owned(),
        },
        // 21d, "Uses, Used by": "package `stripe`".
        FactKind::Package
        | FactKind::Consumes
        | FactKind::Runs
        | FactKind::Address
        | FactKind::Calls
        | FactKind::CallsRoute
        | FactKind::CallsAction
        | FactKind::Constant
        | FactKind::ClassName => {
            let word = match fact {
                FactKind::Package => "package",
                FactKind::Consumes => "takes messages from",
                // 22d, "The words": "address `api.nasa.gov`".
                FactKind::Address => "address",
                // 22d, "The words": "calls `/api/forecast`".
                FactKind::Calls | FactKind::CallsRoute | FactKind::CallsAction => "calls",
                // 27c: "constant `Billing::Refund`".
                FactKind::Constant => "constant",
                // 31c: "class `App\Models\Order`".
                FactKind::ClassName => "class",
                _ => "runs",
            };
            match name {
                // 27e, D444: an association says only its call
                // (`has_many :line_items`); a constant name has no space.
                Some(name) if fact == FactKind::Constant && name.contains(' ') => code_span(name),
                Some(name) => format!("{word} {}", code_span(name)),
                None => word.to_owned(),
            }
        }
    }
}

/// The word of a fact of a part (21d, "Facts"; D424, D426).
pub(crate) const fn store_fact_word(name: FactName) -> &'static str {
    match name {
        FactName::Binding => "Binding",
        FactName::DatabaseName => "Database name",
        FactName::BucketName => "Bucket name",
        FactName::QueueName => "Queue name",
        FactName::ClassName => "Class name",
        FactName::DefinedIn => "Defined in",
        FactName::ScriptName => "Script name",
        FactName::Schedule => "Schedule (UTC)",
        FactName::LocalSchedule => "Schedule",
        FactName::Queue => "Queue",
        FactName::Route => "Route",
        FactName::Class => "Class",
        FactName::Command => "Command",
        FactName::ScheduleFile => "Schedule file",
        FactName::VercelFile => "vercel.json",
        FactName::Package => "Package",
        FactName::Schema => "engine set in",
        FactName::DefaultOf => "engine by default (the environment can change it)",
        FactName::Variable => "Variable that these files read",
        FactName::VariableByName => "Variable with its name",
        FactName::Host => "Host",
        FactName::Environment => "Environment",
        FactName::Producer => "Producer",
        FactName::Consumer => "Consumer",
        FactName::Worker => "Worker",
        FactName::WranglerFile => "Wrangler file",
        FactName::BaseClass => "Base class",
        FactName::Module => "Module",
        FactName::Files => "Files",
        FactName::Folders => "Folders",
        FactName::ShownAt => "Shown at (approximate)",
        FactName::ServedAt => "Served at",
        FactName::Urls => "URLs",
        FactName::RunsIn => "Runs in",
    }
}

/// The word of a role that the word of a kind does not make clear: an
/// outside service and a job (D204). The other roles have none.
pub(crate) const fn role_word(role: Role) -> Option<&'static str> {
    match role {
        Role::App | Role::Inside | Role::Data => None,
        Role::Outside => Some("outside service"),
        Role::Job => Some("job"),
    }
}

/// The name of a part: the text after the word in its title (09b). It is
/// the key of its stable name; the label for the root folder, for a
/// service and a database, whose key is the id of the catalog (21d), and
/// for a web address, whose key is the site (22d).
pub(crate) fn name(part: &Part) -> &str {
    let kind = part.kind.as_str();
    if crate::services::KINDS.contains(&kind) || kind == crate::addresses::KIND {
        return &part.label;
    }
    match part.name.key() {
        "." => &part.label,
        key => key,
    }
}

/// The title of a part as plain text: `crate shop-api`.
pub(crate) fn title(part: &Part) -> String {
    format!("{} {}", part.word, name(part))
}

/// The title of a part in a page, with its name as a code span:
/// ``crate `shop-api` ``.
pub(crate) fn title_span(part: &Part) -> String {
    format!("{} {}", part.word, code_span(name(part)))
}

/// The summary of a part (09a, "The description in the header"): the
/// summary of its description on one line, the fixed text of no
/// description, or the sentence of a part that is not code.
pub(crate) fn summary(part: &Part) -> String {
    match &part.description {
        Some(description) => one_line(&description.summary),
        None if !part.needs_description() => facts_summary(part),
        None => NO_DESCRIPTION.to_owned(),
    }
}

/// The sentence of a part that is not code: its word with an upper case first
/// letter, then its facts `binding` and of its resource name, or its files.
fn facts_summary(part: &Part) -> String {
    let mut text = String::with_capacity(64);
    let mut chars = part.word.chars();
    if let Some(first) = chars.next() {
        text.extend(first.to_uppercase());
        text.push_str(chars.as_str());
    }
    let facts: Vec<String> = part
        .facts
        .iter()
        .filter(|fact| {
            matches!(
                fact.name,
                FactName::Binding
                    | FactName::DatabaseName
                    | FactName::BucketName
                    | FactName::QueueName
                    | FactName::ClassName
                    | FactName::Files
            )
        })
        .map(|fact| {
            format!(
                "{} {}",
                store_fact_word(fact.name).to_lowercase(),
                code_span(&fact.value)
            )
        })
        .collect();
    if !facts.is_empty() {
        text.push_str(": ");
        text.push_str(&facts.join(", "));
    }
    text.push('.');
    text
}

/// The line of `## Not known from the code` of a part with a fact `host`
/// (22d, D308), after the lines of its role.
pub(crate) const NOT_KNOWN_HOST: &str = "Whether the code calls this address in production. The map found the address as a text in the code.";

/// The lines of `## Not known from the code` of a part that is not code
/// (21d, D283): fixed texts for each role; the map data does not hold
/// them. A code part has none. `Used for` shows what the code says of the
/// purpose, so the line of the purpose names only the rest (D324).
pub(crate) const fn not_known(role: Role) -> &'static [&'static str] {
    match role {
        Role::App | Role::Inside => &[],
        Role::Outside => &[
            "Whether a key of this service is set in production. The map reads the names of variables, never their values.",
            "Why the app needs this service, beyond what the descriptions of its users say.",
            "What the app does when this service fails or has no key, and which other service can do the same job.",
            "How important this service is for the people who use the app.",
        ],
        Role::Data => &[
            "Where the data is kept in production, and whether these parts use one place or several.",
            "What data it keeps, beyond what the descriptions of its users say.",
            "What the app does when it is not available.",
            "How important it is for the people who use the app.",
        ],
        Role::Job => &[
            "Whether this schedule runs in production. A deploy can change it.",
            "Why the app needs this job, beyond what the description of the part that it runs says.",
            "What happens when the job fails.",
            "How important it is for the people who use the app.",
        ],
    }
}
