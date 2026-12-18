//! The pages of a service and a database (21d, "The pages").

use std::collections::HashMap;

use ikarita_model::{Part, PartKind, Place, Role, StableName};

use super::PagePaths;
use crate::tests::kinds::map_part;

/// 21d, "The pages": a service and a database take the id of the catalog.
#[test]
fn a_service_and_a_database_take_the_id_of_the_catalog() {
    let service = PartKind::new("service", Role::Outside, "object storage");
    let database = PartKind::new("database", Role::Data, "PostgreSQL database");
    let parts = [
        map_part(
            "service:google-cloud-storage",
            &service,
            "Google Cloud Storage",
            None,
            Place::line("package.json", 3),
        ),
        map_part(
            "database:postgresql",
            &database,
            "PostgreSQL",
            None,
            Place::line("Cargo.toml", 8),
        ),
    ];
    let index: HashMap<&StableName, &Part> = parts.iter().map(|part| (&part.name, part)).collect();
    let paths = PagePaths::new(&index);
    let found: Vec<(String, String)> = parts
        .iter()
        .map(|part| (part.name.to_string(), paths.page(&part.name)))
        .collect();
    assert_eq!(
        found,
        [
            (
                "service:google-cloud-storage".to_owned(),
                "outside-service/service-google-cloud-storage.md".to_owned()
            ),
            (
                "database:postgresql".to_owned(),
                "data-store/database-postgresql.md".to_owned()
            ),
        ]
    );
}
