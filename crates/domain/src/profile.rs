use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UserId(Uuid);

impl UserId {
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for UserId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionGoal {
    Friendship,
    Collaboration,
    Community,
    Dating,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrivateSocialProfile {
    pub user_id: UserId,
    pub connection_goal: ConnectionGoal,
    pub region: String,
    pub maximum_distance_km: u16,
    pub distance_to_candidate_km: u16,
    pub values: Vec<String>,
    pub interests: Vec<String>,
    pub communication_style: String,
    pub preferred_meetup_types: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PublicSocialProfile {
    pub user_id: UserId,
    pub alias: String,
    pub approximate_region: String,
    pub biography: String,
    pub selected_interests: Vec<String>,
    pub connection_intention: ConnectionGoal,
}
