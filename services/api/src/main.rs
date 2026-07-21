use std::{net::SocketAddr, sync::Arc};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use chrono::Utc;
use constellation_domain::{DemoWorld, demo_world};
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
    assessment: constellation_domain::CompatibilityAssessment,
    public_candidate: constellation_domain::PublicSocialProfile,
    introduction_proposal: constellation_domain::IntroductionProposal,
    meetup_proposal: constellation_domain::MeetupProposal,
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
                .unwrap_or_else(|_| "constellation_api=info,tower_http=info".into()),
        )
        .init();

    let state = Arc::new(RwLock::new(demo_world()));
    let app = router(state);
    let address = SocketAddr::from(([127, 0, 0, 1], 3001));
    let listener = TcpListener::bind(address).await?;
    info!(%address, "Constellation API listening");
    axum::serve(listener, app).await
}

fn router(state: SharedWorld) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/demo", get(get_demo))
        .route(
            "/api/demo/introduction/interest/{participant_index}",
            post(express_interest),
        )
        .route(
            "/api/demo/meetup/accept/{participant_index}",
            post(accept_meetup),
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
    let assessment = constellation_domain::assess_pair(&world.aster_private, &world.rowan_private);
    Json(DemoResponse {
        agent_message: "I met someone whose pace and curiosity may fit yours.",
        candidates_evaluated: 18,
        promising_candidates: 1,
        assessment,
        public_candidate: world.rowan_public.clone(),
        introduction_proposal: world.introduction_proposal.clone(),
        meetup_proposal: world.meetup_proposal.clone(),
    })
}

async fn express_interest(
    Path(participant_index): Path<usize>,
    State(state): State<SharedWorld>,
) -> Result<Json<TransitionResponse<constellation_domain::IntroductionStatus>>, StatusCode> {
    let mut world = state.write().await;
    let user_id = participant(world.introduction_proposal.participants, participant_index)?;
    let status = world
        .introduction_proposal
        .express_interest(user_id, Utc::now())
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(TransitionResponse {
        status,
        identities_may_be_revealed: world.introduction_proposal.may_reveal_identity(Utc::now()),
    }))
}

async fn accept_meetup(
    Path(participant_index): Path<usize>,
    State(state): State<SharedWorld>,
) -> Result<Json<TransitionResponse<constellation_domain::MeetupStatus>>, StatusCode> {
    let mut world = state.write().await;
    let user_id = participant(world.meetup_proposal.participants, participant_index)?;
    let status = world
        .meetup_proposal
        .accept(user_id, Utc::now())
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(TransitionResponse {
        status,
        identities_may_be_revealed: world.introduction_proposal.may_reveal_identity(Utc::now()),
    }))
}

fn participant(
    participants: [constellation_domain::UserId; 2],
    index: usize,
) -> Result<constellation_domain::UserId, StatusCode> {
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
            constellation_domain::UserId::new(),
            constellation_domain::UserId::new(),
        ];

        assert_eq!(participant(participants, 2), Err(StatusCode::BAD_REQUEST));
    }
}
