//! The error of the desk.

pub struct Error;

pub type Reply<T> = Result<T, Error>;

impl From<sqlx::Error> for Error {
    fn from(_: sqlx::Error) -> Self {
        Error
    }
}
