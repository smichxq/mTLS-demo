use axum::{Router, routing::{get, post}};
use rustls::crypto::ring::default_provider;

use crate::tls::cert::get_tls_config;

mod tls;

#[tokio::main]
async fn main() {

    // 初始化rustls加密后端
    default_provider()
        .install_default()
        .expect("install rustls crypto provider");

    let app = Router::new()
        .route("/api", get(hello))
        .route("/login", post(login));
    axum_server::bind_rustls(
        "0.0.0.0:443".parse::<std::net::SocketAddr>().unwrap(),
        get_tls_config()
    )
    .serve(app.into_make_service())
    .await
    .unwrap();
}

async fn login(
    json: axum::Json<serde_json::Value>
) -> &'static str {
    println!("Received login request with data: {:?}", json);
    "ok"
}


async fn hello() -> &'static str {
    "ok"
}


