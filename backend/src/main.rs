use axum::{
    routing::{get, post},
    Json, Router,
    http::{Method},
};
use tower_http::cors::{CorsLayer, Any};
use shared::{EventContainer};
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(root))
        .route("/events", post(receive_events))
        .layer(cors);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}


// basic handler that responds with a static string
async fn root() -> &'static str {
    println!("hitting helloworld endpoint");
    "Hello, World!"
}

async fn receive_event(Json(payload): Json<EventContainer>) -> Json<serde_json::Value> {
    // Here you can process the event received from the frontend
    println!("Received event: {:?}", payload);

    // You can now use the shared logic. For example, you could
    // verify the hash chain or store the event in a database.

    Json(serde_json::json!({ "status": "success" }))
}

async fn receive_events(Json(payload): Json<Vec<EventContainer>>) -> Json<serde_json::Value> {
    println!("Received {} events", payload.len());
    for event in &payload {
        println!("Event: {:?}", event);
    }
    Json(serde_json::json!({ "status": "success", "count": payload.len() }))
}
