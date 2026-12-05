use std::env;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use tokio::signal::unix::{SignalKind, signal};

#[derive(Serialize, sqlx::FromRow)]
struct Match {
    id: i64,
    home: String,
    away: String,
    kickoff_at: String,
    status: Status,
}

#[derive(Serialize, sqlx::FromRow)]
struct Goal {
    team: String,
    minute: i64,
    player: String,
}

#[derive(Serialize)]
struct MatchWithGoals {
    #[serde(flatten)]
    found: Match,
    goals: Vec<Goal>,
}

#[derive(Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
enum Status {
    Scheduled,
    Live,
    Finished,
}

#[derive(Deserialize)]
struct ListQuery {
    status: Option<Status>,
}

async fn list_matches(
    State(pool): State<SqlitePool>,
    Query(query): Query<ListQuery>,
) -> Result<Json<Vec<Match>>, StatusCode> {
    let matches = sqlx::query_as::<_, Match>(
        "SELECT m.id, h.name AS home, a.name AS away, m.kickoff_at, m.status
         FROM matches m
         JOIN teams h ON h.id = m.home_team_id
         JOIN teams a ON a.id = m.away_team_id
         WHERE ?1 IS NULL OR m.status = ?1
         ORDER BY m.kickoff_at",
    )
    .bind(query.status)
    .fetch_all(&pool)
    .await
    .map_err(internal)?;
    Ok(Json(matches))
}

async fn show_match(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<MatchWithGoals>, StatusCode> {
    let found = sqlx::query_as::<_, Match>(
        "SELECT m.id, h.name AS home, a.name AS away, m.kickoff_at, m.status
         FROM matches m
         JOIN teams h ON h.id = m.home_team_id
         JOIN teams a ON a.id = m.away_team_id
         WHERE m.id = ?1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(internal)?
    .ok_or(StatusCode::NOT_FOUND)?;
    let goals = sqlx::query_as::<_, Goal>(
        "SELECT t.name AS team, g.minute, g.player
         FROM goals g JOIN teams t ON t.id = g.team_id
         WHERE g.match_id = ?1 ORDER BY g.minute",
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .map_err(internal)?;
    Ok(Json(MatchWithGoals { found, goals }))
}

fn internal(error: sqlx::Error) -> StatusCode {
    tracing::error!(%error, "database error");
    StatusCode::INTERNAL_SERVER_ERROR
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().with_ansi(false).init();

    let url = env::var("DATABASE_URL").unwrap_or("sqlite:matches.db?mode=rwc".into());
    let pool = SqlitePoolOptions::new().connect(&url).await?;
    sqlx::raw_sql(include_str!("../schema.sql"))
        .execute(&pool)
        .await?;

    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/matches", get(list_matches))
        .route("/matches/{id}", get(show_match))
        .with_state(pool);

    let port = env::var("PORT").unwrap_or("8080".into());
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    tracing::info!("listening on {}", listener.local_addr()?);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    tracing::info!("stopped");
    Ok(())
}

async fn shutdown_signal() {
    let mut terminate =
        signal(SignalKind::terminate()).expect("cannot listen for SIGTERM");
    tokio::select! {
        _ = terminate.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
}
