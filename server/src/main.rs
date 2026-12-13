use axum::{routing::get, Router};
use tower_http::services::{ServeDir, ServeFile};

async fn health() -> &'static str {
    "ok"
}

/// Rute API plus berkas statis web; rute tak dikenal jatuh ke index.html (SPA).
fn app(web_dir: &str) -> Router {
    let spa = ServeDir::new(web_dir).fallback(ServeFile::new(format!("{web_dir}/index.html")));
    Router::new()
        .route("/health", get(health))
        .fallback_service(spa)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    let web_dir = std::env::var("WEB_DIR").unwrap_or_else(|_| "../web/dist".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("gagal membuka port");
    tracing::info!("mendengarkan di port {port}");
    axum::serve(listener, app(&web_dir))
        .await
        .expect("server berhenti");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn get_path(path: &str) -> (StatusCode, String) {
        let dir = std::env::temp_dir().join("usaha-pusat-tes");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), "<html>web</html>").unwrap();
        let res = app(dir.to_str().unwrap())
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn health_ok() {
        assert_eq!(get_path("/health").await, (StatusCode::OK, "ok".into()));
    }

    #[tokio::test]
    async fn rute_tak_dikenal_menyajikan_index() {
        let (status, body) = get_path("/laporan/ringkasan").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("web"));
    }
}
