use std::net::SocketAddr;
use std::sync::Arc;

use axum::body::{self, Body};
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::{
    routing::{get, post},
    Router,
};
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};

use chessanalyzer::game::Game;

#[derive(Clone)]
struct AppState {
    game: Arc<RwLock<Game>>,
}

#[tokio::main]
async fn main() {
    let state = AppState {
        game: Arc::new(RwLock::new(Game::new())),
    };

    let app = Router::new()
        // UI
        .route("/", get(index))
        // API
        .route("/api/board", get(get_board_text))
        .route("/api/turn", get(get_turn))
        .route("/api/moves", get(get_legal_moves))
        .route("/api/move", post(post_move))
        .route("/api/reset", post(post_reset))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods([Method::GET, Method::POST])
                .allow_headers([axum::http::header::CONTENT_TYPE]),
        )
        .with_state(state);

    let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();
    println!("Listening on http://{}", addr);
    axum::serve(tokio::net::TcpListener::bind(addr).await.unwrap(), app)
        .await
        .unwrap();
}

async fn index() -> impl IntoResponse {
    // Read ../index.html relative to crate directory at runtime.
    // If not found, return a tiny fallback page.
    match tokio::fs::read_to_string("../index.html").await {
        Ok(contents) => {
            let mut headers = HeaderMap::new();
            headers.insert(
                axum::http::header::CONTENT_TYPE,
                HeaderValue::from_static("text/html; charset=utf-8"),
            );
            (headers, Html(contents)).into_response()
        }
        Err(_) => {
            let html = r#"<!doctype html><html><body><pre>index.html not found (expected at ../index.html)</pre></body></html>"#;
            Html(html).into_response()
        }
    }
}

async fn get_turn(State(state): State<AppState>) -> impl IntoResponse {
    let game = state.game.read().await;
    let turn_str = match game.turn {
        chessanalyzer::board::Side::White => "white",
        chessanalyzer::board::Side::Black => "black",
    };
    Response::builder()
        .header(
            axum::http::header::CONTENT_TYPE,
            "text/plain; charset=utf-8",
        )
        .body(turn_str.to_string())
        .unwrap()
}

async fn get_board_text(State(state): State<AppState>) -> impl IntoResponse {
    let game = state.game.read().await.clone();
    let s = format!("{}", game.board);
    Response::builder()
        .header(
            axum::http::header::CONTENT_TYPE,
            "text/plain; charset=utf-8",
        )
        .body(s)
        .unwrap()
}

async fn post_reset(State(state): State<AppState>) -> impl IntoResponse {
    let mut game = state.game.write().await;
    *game = Game::new();
    StatusCode::NO_CONTENT
}

async fn get_legal_moves(State(state): State<AppState>) -> impl IntoResponse {
    let game = state.game.read().await;
    let moves = game.board.generate_all_moves(game.turn);
    let body: Body = moves
        .into_iter()
        .map(|m| m.inner().to_le_bytes())
        .flatten()
        .collect::<Vec<u8>>()
        .into();

    Response::builder()
        .header(
            axum::http::header::CONTENT_TYPE,
            "text/plain; charset=utf-8",
        )
        .body(body)
        .unwrap()
}

async fn post_move(State(state): State<AppState>, body: Body) -> impl IntoResponse {
    let body = body::to_bytes(body, 4).await.unwrap();
    let mv = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    let mut game = state.game.write().await;
    let Ok(mv) = game.parse_move(mv) else {
        let msg = format!("Invalid move format: {}", mv);
        return Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .header(
                axum::http::header::CONTENT_TYPE,
                "text/plain; charset=utf-8",
            )
            .body(msg)
            .unwrap();
    };

    match game.make_move(mv) {
        Ok(()) => {
            let s = format!("{}", game.board);
            Response::builder()
                .header(
                    axum::http::header::CONTENT_TYPE,
                    "text/plain; charset=utf-8",
                )
                .body(s)
                .unwrap()
        }
        Err(e) => {
            let msg = format!("Invalid move: {}", e);
            Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .header(
                    axum::http::header::CONTENT_TYPE,
                    "text/plain; charset=utf-8",
                )
                .body(msg)
                .unwrap()
        }
    }
}
