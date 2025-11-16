use actix_web::{web, App, HttpServer, HttpResponse, Responder, middleware::Logger};
use logsentinel_actix::LogSentinelMiddleware;
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use std::io;
use std::time::Duration;
use actix_web::rt::time::sleep;
use rand::Rng;
use chrono::Utc;

// ========== Data Models ==========
#[derive(Deserialize)]
struct SumRequest {
    a: i32,
    b: i32,
}

#[derive(Serialize)]
struct SumResponse {
    sum: i32,
    timestamp: String,
}

#[derive(Deserialize)]
struct UserAction {
    user: String,
    action: String,
}

// ========== Handlers ==========

// Simple “Hello World”
async fn hello() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "message": "Hello, World!",
        "timestamp": Utc::now()
    }))
}

// Delayed hello (simulates slow requests)
async fn delayed_hello() -> impl Responder {
    sleep(Duration::from_millis(300)).await;
    HttpResponse::Ok().json(serde_json::json!({
        "message": "Slightly delayed hello",
        "timestamp": Utc::now()
    }))
}

// Sum of two numbers
async fn sum(req: web::Json<SumRequest>) -> impl Responder {
    let result = req.a + req.b;
    HttpResponse::Ok().json(SumResponse {
        sum: result,
        timestamp: Utc::now().to_rfc3339(),
    })
}

// Randomized response (simulate flaky endpoint)
async fn random_response() -> impl Responder {
    let mut rng = rand::thread_rng();
    let n = rng.gen_range(0..3);

    match n {
        0 => HttpResponse::Ok().json(serde_json::json!({
            "status": "ok",
            "timestamp": Utc::now()
        })),
        1 => HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Bad request",
            "timestamp": Utc::now()
        })),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Server failure",
            "timestamp": Utc::now()
        })),
    }
}

// Simulate user activity with arbitrary payloads
async fn user_activity(info: web::Json<UserAction>) -> impl Responder {
    let delay = rand::thread_rng().gen_range(50..400);
    sleep(Duration::from_millis(delay)).await;

    HttpResponse::Ok().json(serde_json::json!({
        "user": info.user,
        "action": info.action,
        "processed_in_ms": delay,
        "timestamp": Utc::now()
    }))
}

// Always-error route (for SDK to log errors)
async fn error() -> impl Responder {
    HttpResponse::InternalServerError().json(serde_json::json!({
        "error": "Simulated server error",
        "timestamp": Utc::now()
    }))
}

// ========== Main ==========
#[actix_web::main]
async fn main() -> io::Result<()> {
    // Load environment vars
    dotenv().ok();
    unsafe{
        std::env::set_var("RUST_LOG", "actix_web=info");
    }
    
    env_logger::init();

    println!("Starting Actix test app on http://127.0.0.1:8080");

    HttpServer::new(|| {
        App::new()
            .wrap(LogSentinelMiddleware::new())
            .wrap(Logger::default())
            .route("/hello", web::get().to(hello))
            .route("/hello/slow", web::get().to(delayed_hello))
            .route("/sum", web::post().to(sum))
            .route("/random", web::get().to(random_response))
            .route("/user", web::post().to(user_activity))
            .route("/error", web::get().to(error))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
