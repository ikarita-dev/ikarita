//! The check that no two parts of the facts have the same stable name.

use std::collections::HashMap;

use super::Facts;
use crate::map::Place;
use crate::runner::ReaderError;
use crate::stable_name::StableName;

impl Facts {
    /// Checks that each stable name is unique (02d).
    ///
    /// # Errors
    ///
    /// `SameStableName` for the first name in byte order that two parts
    /// have, with the places of the parts in the code, in order.
    pub fn check_unique_names(&self) -> Result<(), ReaderError> {
        let mut places: HashMap<&StableName, Vec<Place>> = HashMap::new();
        for part in &self.parts {
            places
                .entry(&part.name)
                .or_default()
                .push(part.code.clone());
        }
        let first = places
            .into_iter()
            .filter(|(_, places)| places.len() > 1)
            .min_by(|a, b| a.0.cmp(b.0));
        match first {
            None => Ok(()),
            Some((name, mut places)) => {
                places.sort();
                Err(ReaderError::SameStableName {
                    name: name.clone(),
                    places,
                })
            }
        }
    }
}
