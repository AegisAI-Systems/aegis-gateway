use axum::{Json, Router, http::StatusCode, routing::get};
use serde::Serialize;
use std::{
    future::Future,
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tokio::net::TcpListener;

#[derive(Clone, Default)]
pub struct Readiness(Arc<AtomicBool>);

impl Readiness {
    pub fn mark_ready(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_ready(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

async fn live() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn ready(readiness: axum::extract::State<Readiness>) -> (StatusCode, Json<HealthResponse>) {
    if readiness.is_ready() {
        (StatusCode::OK, Json(HealthResponse { status: "ready" }))
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(HealthResponse {
                status: "not_ready",
            }),
        )
    }
}

pub fn app(readiness: Readiness) -> Router {
    Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
        .with_state(readiness)
}

/// Serves `router` on `listener` until `shutdown` resolves, then drains
/// in-flight requests and returns.
///
/// The shutdown trigger is injected so the composition root can pass the OS
/// signal listener while tests pass a deterministic future.
pub async fn serve(
    listener: TcpListener,
    router: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, Response, StatusCode, header::CONTENT_TYPE},
    };
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpStream,
        sync::oneshot,
        time::{Duration, timeout},
    };
    use tower::ServiceExt;

    async fn get_path(router: Router, path: &str) -> Response<Body> {
        router
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    /// Asserts status, `Content-Type: application/json`, and the exact body.
    async fn assert_json(response: Response<Body>, status: StatusCode, expected_body: &str) {
        assert_eq!(response.status(), status);
        assert_eq!(
            response.headers().get(CONTENT_TYPE).unwrap(),
            "application/json"
        );
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(&body[..], expected_body.as_bytes());
    }

    #[tokio::test]
    async fn liveness_returns_minimal_success_response() {
        let response = get_path(app(Readiness::default()), "/health/live").await;
        assert_json(response, StatusCode::OK, r#"{"status":"ok"}"#).await;
    }

    #[tokio::test]
    async fn readiness_returns_unavailable_until_marked_ready() {
        let readiness = Readiness::default();
        let response = get_path(app(readiness.clone()), "/health/ready").await;
        assert_json(
            response,
            StatusCode::SERVICE_UNAVAILABLE,
            r#"{"status":"not_ready"}"#,
        )
        .await;

        readiness.mark_ready();
        let response = get_path(app(readiness), "/health/ready").await;
        assert_json(response, StatusCode::OK, r#"{"status":"ready"}"#).await;
    }

    #[tokio::test]
    async fn unknown_route_returns_not_found() {
        let response = get_path(app(Readiness::default()), "/unknown").await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    /// Covers the server's graceful-shutdown wiring (`serve`) with an injected
    /// trigger. It does not exercise the OS signal listener in `main.rs`; see
    /// DEVELOPMENT.md for the manual signal procedure.
    #[tokio::test]
    async fn serve_terminates_after_shutdown_trigger() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let (trigger, signal) = oneshot::channel::<()>();
        let server = tokio::spawn(serve(listener, app(Readiness::default()), async move {
            let _ = signal.await;
        }));

        // The server is live and answering before shutdown is requested.
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream
            .write_all(b"GET /health/live HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        let mut raw = Vec::new();
        timeout(Duration::from_secs(5), stream.read_to_end(&mut raw))
            .await
            .expect("response timed out")
            .unwrap();
        let raw = String::from_utf8(raw).unwrap();
        assert!(
            raw.starts_with("HTTP/1.1 200"),
            "unexpected response: {raw}"
        );
        assert!(raw.ends_with(r#"{"status":"ok"}"#));
        assert!(!server.is_finished());

        trigger.send(()).unwrap();
        timeout(Duration::from_secs(5), server)
            .await
            .expect("server did not shut down after trigger")
            .expect("server task panicked")
            .expect("server returned an I/O error");
    }
}
