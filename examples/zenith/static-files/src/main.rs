use zenith::{endpoint::StaticFilesEndpoint, listener::TcpListener, Route, Server};

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    if std::env::var_os("RUST_LOG").is_none() {
        std::env::set_var("RUST_LOG", "zenith=debug");
    }
    tracing_subscriber::fmt::init();

    let app = Route::new().nest(
        "/",
        StaticFilesEndpoint::new("./zenith/static-files/files").show_files_listing(),
    );
    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .run(app)
        .await
}
