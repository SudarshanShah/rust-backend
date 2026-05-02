mod controllers;
mod errors;
mod models;
mod repository;
mod config;
mod auth;

use crate::controllers::{delete_user, get_me, get_user, get_users, health_handler, login, register, update_user};
use axum::routing::{get, post};
use axum::Router;
use sqlx::postgres::PgPoolOptions;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub repo: repository::UserRepository,
    pub auth_config: config::AuthConfig,
}

#[tokio::main]
async fn main() {

    // Initialize tracing — do this FIRST, before anything else
    // EnvFilter reads RUST_LOG env variable, just like Log4j levels
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_backend=debug,axum=info".into())
        )
        .init();

    // Load .env file — reads DATABASE_URL into environment
    dotenvy::dotenv().ok();

    //let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");

    // Load config — one clean call, fully typed
    let cfg = config::AppConfig::load()
        .expect("Failed to load configuration");

    println!("📋 Config loaded: server on {}", cfg.server_addr());

    // Create connection pool — like Spring's DataSource / HikariCP
    // PgPool manages a pool of reusable connections automatically
    // let pool = PgPool::connect(&database_url)
    //     .await
    //     .expect("Failed to connect to Postgres");

    // PgPoolOptions lets us configure the pool
    // Like Spring's spring.datasource.hikari.maximum-pool-size
    let pool = PgPoolOptions::new()
        .max_connections(cfg.database.max_connections)
        .connect(&cfg.database.url)
        .await
        .expect("Failed to connect to Postgres");

    println!("Database connected!");

    let state = AppState {
        repo: repository::UserRepository::new(pool),
        auth_config: cfg.auth.clone(),
    };

    let app = Router::new()
        .route("/health", get(health_handler))
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/users/me", get(get_me))
        .route("/users", get(get_users))
        .route("/users/:id", get(get_user).delete(delete_user).put(update_user))
        .layer(TraceLayer::new_for_http()) // logs every request/response
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(cfg.server_addr()).await.unwrap();

    println!("Server running on http://{}", cfg.server_addr());

    axum::serve(listener, app).await.unwrap();

    // Arc = shared ownership across threads
    // Think of it like Spring's singleton bean scope — one instance, shared everywhere
    /*
    Why Arc and not just passing the struct directly?
    Axum runs handlers concurrently across threads. If two requests come in simultaneously, both need
    access to UserService. Arc gives shared ownership with safe reference counting — no copying,
    no locking (yet), just shared read access.

    Request 1 ──▶ handler ──▶ Arc::clone (cheap!) ──▶ UserService
    Request 2 ──▶ handler ──▶ Arc::clone (cheap!) ──▶ UserService (same instance)

    When you need mutable shared state (e.g., an in-memory counter), you'd use Arc<Mutex<T>>. But for things
    like DB pools and services, they handle their own internal synchronization — so Arc<T> alone is enough.
    */
    // let user_service = Arc::new(UserService::new());
    // let state = AppState {
    //     user_service: Arc::new(UserService::new()),
    // };
}
