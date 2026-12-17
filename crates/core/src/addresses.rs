//! The address join (22a, D304 to D308): each `AddressFact` of a reader
//! goes to the Worker of an own host, to a service of the catalog, or to a
//! web address, by the steps of 22a; the core makes the web address parts.
//! Each relation of an address has the fact `address` and is approximate.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use ikarita_model::{
    AddressFact, Fact, FactKind, FactName, PartFact, PartKind, Place, Role, StableName, Target,
    VariableFact, catalog, is_reserved,
};

use crate::merge::Use;
use crate::run::ReaderFacts;
use crate::served::{Parts, folder_of};

/// The kind of a web address part. The core declares it; no reader may
/// give a part of this kind (22a, "The web address part").
pub(crate) const KIND: &str = "web-address";

/// The last two labels of a host that are a shared suffix: the site is
/// then the last three labels (22a, D306).
const SHARED: [&str; 31] = [
    "co.uk",
    "org.uk",
    "ac.uk",
    "co.jp",
    "ne.jp",
    "or.jp",
    "com.au",
    "net.au",
    "org.au",
    "co.nz",
    "com.br",
    "com.cn",
    "co.in",
    "co.kr",
    "co.za",
    "com.mx",
    "com.tr",
    "workers.dev",
    "pages.dev",
    "vercel.app",
    "netlify.app",
    "github.io",
    "herokuapp.com",
    "fly.dev",
    "onrender.com",
    "web.app",
    "firebaseapp.com",
    "appspot.com",
    "azurewebsites.net",
    "cloudfront.net",
    "amazonaws.com",
];

/// The site of a host: its last two labels, or three under a shared
/// suffix.
pub(crate) fn site_of(host: &str) -> &str {
    let dots: Vec<usize> = host.match_indices('.').map(|(at, _)| at).collect();
    let from_end = |count: usize| {
        dots.len()
            .checked_sub(count)
            .map_or(host, |index| &host[dots[index] + 1..])
    };
    // The text after the second last dot is the last two labels.
    let two = from_end(2);
    if SHARED.contains(&two) {
        from_end(3)
    } else {
        two
    }
}

/// What the join gives: the relations to the Workers of the own hosts,
/// the facts for the services of the catalog, and the web address parts
/// with their relations.
pub(crate) struct Addresses<'a> {
    pub own: Vec<Use>,
    pub services: Vec<(&'static Target, &'a AddressFact)>,
    pub web_parts: Vec<PartFact>,
    pub web_uses: Vec<Use>,
}

/// The relation `address` of a fact to a part.
pub(crate) fn address_use(fact: &AddressFact, to: StableName) -> Use {
    Use {
        from: fact.from.clone(),
        to,
        fact: FactKind::Address,
        place: fact.place.clone(),
        name: Some(fact.host.clone()),
    }
}

/// The parts of the facts of all readers, and the exact relations
/// between them, for the guard of the own hosts.
struct Guard<'a> {
    parts: Parts<'a>,
    exact: HashMap<&'a StableName, Vec<&'a StableName>>,
    reach: HashMap<&'a StableName, HashSet<&'a StableName>>,
}

impl<'a> Guard<'a> {
    /// The parts that a server uses through exact relations at any depth:
    /// one walk for each server.
    fn reached(&mut self, server: &'a StableName) -> &HashSet<&'a StableName> {
        let exact = &self.exact;
        self.reach.entry(server).or_insert_with(|| {
            let mut seen = HashSet::from([server]);
            let mut queue = VecDeque::from([server]);
            while let Some(next) = queue.pop_front() {
                for to in exact.get(next).into_iter().flatten() {
                    if seen.insert(to) {
                        queue.push_back(to);
                    }
                }
            }
            seen
        })
    }

    /// True when `from` names the address of its own server: it is the
    /// server, inside it, or a part that the server uses (22a, step 1).
    fn guards(&mut self, server: &'a StableName, from: &'a StableName) -> bool {
        let mut chain = vec![from];
        let mut next = from;
        for _ in 0..=self.parts.by_name.len() {
            match self.parts.by_name.get(next).and_then(|p| p.parent.as_ref()) {
                Some(parent) => {
                    chain.push(parent);
                    next = parent;
                }
                None => break,
            }
        }
        let reached = self.reached(server);
        chain.iter().any(|part| reached.contains(part))
    }
}

/// The address join of all readers. `uses` are the relations before it;
/// `files` are the files of the tree.
pub(crate) fn address_join<'a>(
    all: &'a [ReaderFacts],
    uses: &[Use],
    files: &[String],
) -> Addresses<'a> {
    let listed: HashSet<&str> = files.iter().map(String::as_str).collect();
    let mut guard = Guard {
        parts: Parts::new(all),
        exact: HashMap::new(),
        reach: HashMap::new(),
    };
    for item in uses.iter().filter(|item| item.fact.is_exact()) {
        guard.exact.entry(&item.from).or_default().push(&item.to);
    }
    // The own hosts and their servers (22a, "The own hosts").
    let mut own: BTreeMap<&str, BTreeSet<&StableName>> = BTreeMap::new();
    for route in all.iter().flat_map(|facts| &facts.facts.routes) {
        let owner = listed
            .contains(route.main_path.as_str())
            .then(|| guard.parts.owners.get(route.main_path.as_str()).copied())
            .flatten();
        let server = owner.or_else(|| {
            guard
                .parts
                .app_above(folder_of(&route.main_path), false)
                .map(|app| &app.name)
        });
        if let Some(server) = server {
            own.entry(&route.host).or_default().insert(server);
        }
    }
    let mut facts: Vec<&AddressFact> = all
        .iter()
        .flat_map(|facts| &facts.facts.addresses)
        .filter(|fact| fact.variable.is_none())
        .collect();
    facts.sort();
    let mut found = Addresses {
        own: Vec::new(),
        services: Vec::new(),
        web_parts: Vec::new(),
        web_uses: Vec::new(),
    };
    let mut web: BTreeMap<&str, Vec<&AddressFact>> = BTreeMap::new();
    for fact in facts {
        let host = fact.host.as_str();
        if let Some(servers) = own.get(host) {
            for server in servers.clone() {
                if !guard.guards(server, &fact.from) {
                    found.own.push(address_use(fact, server.clone()));
                }
            }
            continue;
        }
        let above = own.keys().any(|own_host| {
            own_host
                .strip_suffix(host)
                .is_some_and(|rest| rest.ends_with('.'))
        });
        if above || is_reserved(host) {
            continue;
        }
        match catalog().host(host) {
            Some(row) => {
                if let Some(target) = row.target.and_then(|id| catalog().target(id)) {
                    found.services.push((target, fact));
                }
            }
            None if fact.request => web.entry(site_of(host)).or_default().push(fact),
            None => {}
        }
    }
    let variables = crate::services::variables(all);
    for (site, list) in web {
        let name = StableName::from_text(&format!("{KIND}:{site}"));
        found
            .web_parts
            .push(web_part(&name, site, &list, &variables));
        found
            .web_uses
            .extend(list.iter().map(|fact| address_use(fact, name.clone())));
    }
    found
}

/// The part of one web address: its hosts and the variables that its
/// files read (22a, "The facts of a part").
fn web_part(
    name: &StableName,
    site: &str,
    list: &[&AddressFact],
    variables: &[&VariableFact],
) -> PartFact {
    let hosts: BTreeSet<&str> = list.iter().map(|fact| fact.host.as_str()).collect();
    let files: BTreeSet<&str> = list.iter().map(|fact| fact.place.path.as_str()).collect();
    let label = match hosts.iter().collect::<Vec<_>>().as_slice() {
        [one] => **one,
        _ => site,
    };
    let kind = PartKind::new(KIND, Role::Outside, "web address");
    let code: &Place = &list[0].place;
    let mut part = PartFact::new(name.clone(), &kind, label, code.clone());
    let mut facts: BTreeSet<Fact> = hosts
        .iter()
        .map(|host| Fact {
            name: FactName::Host,
            value: (*host).to_owned(),
        })
        .collect();
    facts.extend(
        variables
            .iter()
            .filter(|variable| files.contains(variable.place.path.as_str()))
            .map(|variable| Fact {
                name: FactName::Variable,
                value: variable.name.clone(),
            }),
    );
    part.facts = facts.into_iter().collect();
    part
}

#[cfg(test)]
mod tests;
