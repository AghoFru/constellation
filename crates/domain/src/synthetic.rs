use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    AgeRange, DateProposal, Gender, MatchProposal, PrivateProfile, PublicProfile, RelationshipGoal,
    UserId,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DemoWorld {
    pub alice_private: PrivateProfile,
    pub bob_private: PrivateProfile,
    pub alice_public: PublicProfile,
    pub bob_public: PublicProfile,
    pub match_proposal: MatchProposal,
    pub date_proposal: DateProposal,
}

#[must_use]
pub fn demo_world() -> DemoWorld {
    let alice_id = UserId::new();
    let bob_id = UserId::new();
    let now = Utc::now();
    let alice_private = private_profile(alice_id, 31, Gender::Woman, Gender::Man);
    let mut bob_private = private_profile(bob_id, 33, Gender::Man, Gender::Woman);
    bob_private.communication_style = "thoughtful and independent".to_owned();

    DemoWorld {
        alice_public: public_profile(alice_id, "Aster", "30-34"),
        bob_public: public_profile(bob_id, "Rowan", "30-34"),
        alice_private,
        bob_private,
        match_proposal: MatchProposal::awaiting_interest(
            [alice_id, bob_id],
            now + Duration::days(2),
        ),
        date_proposal: DateProposal::new(
            [alice_id, bob_id],
            "Lantern Garden Cafe".to_owned(),
            now + Duration::days(3),
            now + Duration::days(2),
        ),
    }
}

fn private_profile(
    user_id: UserId,
    age: u8,
    gender: Gender,
    interested_gender: Gender,
) -> PrivateProfile {
    PrivateProfile {
        user_id,
        age,
        accepted_ages: AgeRange {
            minimum: 28,
            maximum: 38,
        },
        gender,
        interested_genders: vec![interested_gender],
        relationship_goal: RelationshipGoal::LongTerm,
        region: "North Harbor".to_owned(),
        maximum_distance_km: 24,
        distance_to_candidate_km: 8,
        smokes: false,
        accepts_smoking: false,
        values: vec![
            "curiosity".to_owned(),
            "kindness".to_owned(),
            "growth".to_owned(),
        ],
        interests: vec![
            "long walks".to_owned(),
            "small concerts".to_owned(),
            "cooking".to_owned(),
        ],
        communication_style: "warm and frequent".to_owned(),
        preferred_date_types: vec!["quiet cafe".to_owned(), "garden walk".to_owned()],
    }
}

fn public_profile(user_id: UserId, alias: &str, age_band: &str) -> PublicProfile {
    PublicProfile {
        user_id,
        alias: alias.to_owned(),
        age_band: age_band.to_owned(),
        approximate_region: "North Harbor".to_owned(),
        biography: "Curious, grounded, and happiest around good food and gentle adventures."
            .to_owned(),
        selected_interests: vec!["Cooking".to_owned(), "Live music".to_owned()],
        relationship_intention: RelationshipGoal::LongTerm,
    }
}
