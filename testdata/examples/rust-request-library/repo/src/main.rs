//! The server of the desk, and its report.

mod admin;
mod books;
mod clock;
mod error;
mod loans;
mod members;
mod notify;
mod paths;
mod report;
mod routes;
mod session;
mod shelf;
mod state;

#[tokio::main]
async fn main() {
    let state = state::AppState::open().await;
    if std::env::args().any(|arg| arg == "report") {
        report::print(&state).await;
        return;
    }
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    let app = routes::all(state);
    axum::serve(listener, app.into_make_service()).await.unwrap();
}
