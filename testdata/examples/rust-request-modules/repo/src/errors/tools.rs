use axum::http::StatusCode;

pub struct AppError(pub StatusCode);

impl From<sqlx::Error> for AppError {
    fn from(_: sqlx::Error) -> Self {
        AppError(StatusCode::INTERNAL_SERVER_ERROR)
    }
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        self.0.into_response()
    }
}
