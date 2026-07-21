use std::{net::SocketAddr, sync::Arc};

use agentic_match_domain::{DemoWorld, demo_world};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use chrono::Utc;
use serde::Serialize;
use tokio::{net::TcpListener, sync::RwLock};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing::info;

type SharedWorld = Arc<RwLock<DemoWorld>>;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

#[derive(Serialize)]
struct DemoResponse {
    agent_message: &'static str,
    candidates_evaluated: u16,
    promising_candidates: u8,
    assessment: agentic_match_domain::CompatibilityAssessment,
    public_candidate: agentic_match_domain::PublicProfile,
    match_proposal: agentic_match_domain::MatchProposal,
    date_proposal: agentic_match_domain::DateProposal,
}

#[derive(Serialize)]
struct TransitionResponse<T> {
    status: T,
    identities_may_be_revealed: bool,
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "agentic_match_api=info,tower_http=info".into()),
        )
        .init();

    let state = Arc::new(RwLock::new(demo_world()));
    let app = router(state);
    let address = SocketAddr::from(([127, 0, 0, 1], 3001));
    let listener = TcpListener::bind(address).await?;
    info!(%address, "AgenticMatch API listening");
    axum::serve(listener, app).await
}

fn router(state: SharedWorld) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/demo", get(get_demo))
        .route(
            "/api/demo/interest/{participant_index}",
            post(express_interest),
        )
        .route(
            "/api/demo/date/accept/{participant_index}",
            post(accept_date),
        )
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn get_demo(State(state): State<SharedWorld>) -> Json<DemoResponse> {
    let world = state.read().await;
    let assessment = agentic_match_domain::assess_pair(&world.alice_private, &world.bob_private);
    Json(DemoResponse {
        agent_message: "I met someone whose pace and curiosity may fit yours.",
        candidates_evaluated: 18,
        promising_candidates: 1,
        assessment,
        public_candidate: world.bob_public.clone(),
        match_proposal: world.match_proposal.clone(),
        date_proposal: world.date_proposal.clone(),
    })
}

async fn express_interest(
    Path(participant_index): Path<usize>,
    State(state): State<SharedWorld>,
) -> Result<Json<TransitionResponse<agentic_match_domain::MatchStatus>>, StatusCode> {
    let mut world = state.write().await;
    let user_id = participant(world.match_proposal.participants, participant_index)?;
    let status = world
        .match_proposal
        .express_interest(user_id, Utc::now())
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(TransitionResponse {
        status,
        identities_may_be_revealed: world.match_proposal.may_reveal_identity(Utc::now()),
    }))
}

async fn accept_date(
    Path(participant_index): Path<usize>,
    State(state): State<SharedWorld>,
) -> Result<Json<TransitionResponse<agentic_match_domain::DateStatus>>, StatusCode> {
    let mut world = state.write().await;
    let user_id = participant(world.date_proposal.participants, participant_index)?;
    let status = world
        .date_proposal
        .accept(user_id, Utc::now())
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(TransitionResponse {
        status,
        identities_may_be_revealed: world.match_proposal.may_reveal_identity(Utc::now()),
    }))
}

fn participant(
    participants: [agentic_match_domain::UserId; 2],
    index: usize,
) -> Result<agentic_match_domain::UserId, StatusCode> {
    participants
        .get(index)
        .copied()
        .ok_or(StatusCode::BAD_REQUEST)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn participant_index_is_bounded() {
        let participants = [
            agentic_match_domain::UserId::new(),
            agentic_match_domain::UserId::new(),
        ];

        assert_eq!(participant(participants, 2), Err(StatusCode::BAD_REQUEST));
    }
}
