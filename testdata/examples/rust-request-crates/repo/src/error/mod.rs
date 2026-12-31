use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

mod words;

pub struct Error(pub &'static str);

impl From<lapin::Error> for Error {
    fn from(_: lapin::Error) -> Self {
        Error(words::QUEUE)
    }
}

impl From<sqlx::Error> for Error {
    fn from(_: sqlx::Error) -> Self {
        Error(words::DATABASE)
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, self.0).into_response()
    }
}
