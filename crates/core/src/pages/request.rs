//! The path of a request on the README page (33b, "The committed map and a
//! share"): for each App with stations, where a request comes in, which code
//! answers it, where the data is and which folders give the pages and the
//! files for the browser.

use std::collections::BTreeMap;

use ikarita_model::{FactName, Part, StableName, Station};

use super::readme::README;
use super::{Blocks, Pages};
use crate::request::app_of;

/// The words of a station, in the order of the path.
fn words(station: Station) -> &'static str {
    match station {
        Station::WayIn => "The way in",
        Station::Answer => "The code that answers",
        Station::Data => "The data",
        Station::Page => "The pages",
        Station::Browser => "The files for the browser",
    }
}

/// `## The path of a request`, when an App has a station.
pub(super) fn path_of_a_request(pages: &Pages, blocks: &mut Blocks) {
    let mut apps: BTreeMap<&StableName, Vec<(Station, &Part)>> = BTreeMap::new();
    for part in pages.map.parts.iter().filter(|p| !p.stations.is_empty()) {
        if let Some(app) = app_of(pages.map, &part.name) {
            let own = apps.entry(&app.name).or_default();
            own.extend(part.stations.iter().map(|station| (*station, part)));
        }
    }
    if apps.is_empty() {
        return;
    }
    blocks.push("## The path of a request");
    for (app, mut stations) in apps {
        stations.sort_by_key(|(station, part)| (*station, &part.name));
        if let Some(app) = app_of(pages.map, app) {
            blocks.push(format!("In {}:", pages.part_link(README, app)));
        }
        let lines: Vec<String> = stations
            .into_iter()
            .map(|(station, part)| {
                let urls = part.facts.iter().find(|fact| fact.name == FactName::Urls);
                let urls = urls.filter(|_| station == Station::WayIn);
                let urls = urls.map_or(String::new(), |fact| format!(" · URLs: {}", fact.value));
                let link = pages.part_link(README, part);
                format!("- {}: {link}{urls}", words(station))
            })
            .collect();
        blocks.lines(&lines);
    }
}
