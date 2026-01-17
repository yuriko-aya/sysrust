use axum::{
    Router,
    routing::{get, post},
    http::StatusCode,
    response::IntoResponse,
};
use std::path::PathBuf;
use tokio::net::UnixListener;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use hyper::body::Incoming;
use hyper_util::rt::TokioIo;
use tower::Service;

mod auth;
mod config;
mod handlers;
mod system;

#[tokio::main]
async fn main() {
    // Initialize configuration
    config::init_token();
    
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "sysrust=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Build our application with routes
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/system/info", get(handlers::get_system_info))
        .route("/api/system/disk", get(handlers::get_disk_usage))
        .route("/api/system/cpu", get(handlers::get_cpu_usage))
        .route("/api/system/memory", get(handlers::get_memory_usage))
        .route("/api/systemd/:service/start", post(handlers::start_service))
        .route("/api/systemd/:service/stop", post(handlers::stop_service))
        .route("/api/systemd/:service/restart", post(handlers::restart_service))
        .route("/api/systemd/:service/status", get(handlers::service_status))
        .route("/api/package/install", post(handlers::install_package))
        .route("/api/process/:pid/kill", post(handlers::kill_process))
        .route("/api/logs", get(handlers::get_logs))
        .layer(axum::middleware::from_fn(auth::auth_middleware))
        .layer(TraceLayer::new_for_http());

    // Unix socket path
    let socket_path = PathBuf::from("/tmp/sysrust.sock");
    
    // Remove old socket if exists
    if socket_path.exists() {
        std::fs::remove_file(&socket_path).expect("Failed to remove old socket");
    }

    // Bind to Unix socket
    let listener = UnixListener::bind(&socket_path).expect("Failed to bind Unix socket");
    
    // Set socket permissions to allow nginx (www-data) to connect
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o666);
        std::fs::set_permissions(&socket_path, perms)
            .expect("Failed to set socket permissions");
    }
    
    tracing::info!("Listening on Unix socket: {:?}", socket_path);

    // Serve on Unix socket
    loop {
        let (stream, _addr) = match listener.accept().await {
            Ok(conn) => conn,
            Err(e) => {
                tracing::error!("Failed to accept connection: {}", e);
                continue;
            }
        };

        let tower_service = app.clone();

        tokio::spawn(async move {
            let socket = TokioIo::new(stream);
            let hyper_service = hyper::service::service_fn(move |request: hyper::Request<Incoming>| {
                tower_service.clone().call(request)
            });

            if let Err(err) = hyper_util::server::conn::auto::Builder::new(hyper_util::rt::TokioExecutor::new())
                .serve_connection(socket, hyper_service)
                .await
            {
                tracing::error!("Error serving connection: {:?}", err);
            }
        });
    }
}

async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}
