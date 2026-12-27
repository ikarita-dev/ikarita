//! The replies of many units of a reader (03e; D1100): through its channel,
//! or with none from its server in this process, with the same code.

use std::sync::{Mutex, PoisonError};

use serde::de::DeserializeOwned;

use crate::parse::{ParseChannel, ParseServer, ParseStop, ParseUnit};
use crate::runner::ReaderError;

/// The value of each unit, in the order of the list; `None` for a unit whose
/// child stopped. A reply is the JSON of `Result<T, F>`. `language` is the
/// name of the reader in a message.
///
/// # Errors
///
/// The first failure in the order of the list: the one of the reader, or
/// `Internal` when a child fails or gives a reply of another form.
pub fn ask_units<T: DeserializeOwned + Send, F: DeserializeOwned + Into<ReaderError>>(
    channel: &mut Option<Box<dyn ParseChannel>>,
    here: &mut dyn ParseServer,
    language: &str,
    units: &[ParseUnit],
) -> Result<Vec<Option<T>>, ReaderError> {
    let read = |reply: Result<Vec<u8>, ParseStop>| match reply {
        Ok(reply) => match serde_json::from_slice::<Result<T, F>>(&reply) {
            Ok(value) => value.map(Some).map_err(Into::into),
            Err(error) => Err(ReaderError::Internal {
                message: format!(
                    "the parse child of the {language} reader gave a reply that is not valid: {error}"
                ),
            }),
        },
        Err(ParseStop::Stopped) => Ok(None),
        Err(ParseStop::Failed { message }) => Err(ReaderError::Internal { message }),
    };
    let Some(channel) = channel else {
        let served = units.iter().map(|unit| here.serve(&unit.request).reply);
        return served.map(|reply| read(Ok(reply))).collect();
    };
    let values: Vec<_> = units.iter().map(|_| Mutex::new(None)).collect();
    channel.ask_all(units, &|at, reply| {
        if let Some(value) = values.get(at) {
            *value.lock().unwrap_or_else(PoisonError::into_inner) = Some(read(reply));
        }
    });
    let missing = || ReaderError::Internal {
        message: format!("the parse child of the {language} reader gave no reply"),
    };
    values
        .into_iter()
        .map(|value| {
            let value = value.into_inner().unwrap_or_else(PoisonError::into_inner);
            value.unwrap_or_else(|| Err(missing()))
        })
        .collect()
}
