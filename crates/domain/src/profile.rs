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
pub enum Gender {
    Woman,
    Man,
    NonBinary,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipGoal {
    LongTerm,
    Casual,
    Friendship,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AgeRange {
    pub minimum: u8,
    pub maximum: u8,
}

impl AgeRange {
    #[must_use]
    pub fn contains(self, age: u8) -> bool {
        self.minimum <= age && age <= self.maximum
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrivateProfile {
    pub user_id: UserId,
    pub age: u8,
    pub accepted_ages: AgeRange,
    pub gender: Gender,
    pub interested_genders: Vec<Gender>,
    pub relationship_goal: RelationshipGoal,
    pub region: String,
    pub maximum_distance_km: u16,
    pub distance_to_candidate_km: u16,
    pub smokes: bool,
    pub accepts_smoking: bool,
    pub values: Vec<String>,
    pub interests: Vec<String>,
    pub communication_style: String,
    pub preferred_date_types: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PublicProfile {
    pub user_id: UserId,
    pub alias: String,
    pub age_band: String,
    pub approximate_region: String,
    pub biography: String,
    pub selected_interests: Vec<String>,
    pub relationship_intention: RelationshipGoal,
}
