use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    ConnectionGoal, IntroductionProposal, MeetupProposal, PrivateSocialProfile,
    PublicSocialProfile, UserId,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DemoWorld {
    pub aster_private: PrivateSocialProfile,
    pub rowan_private: PrivateSocialProfile,
    pub aster_public: PublicSocialProfile,
    pub rowan_public: PublicSocialProfile,
    pub introduction_proposal: IntroductionProposal,
    pub meetup_proposal: MeetupProposal,
}

#[must_use]
pub fn demo_world() -> DemoWorld {
    let aster_id = UserId::new();
    let rowan_id = UserId::new();
    let now = Utc::now();
    let aster_private = private_profile(aster_id);
    let mut rowan_private = private_profile(rowan_id);
    rowan_private.communication_style = "thoughtful and independent".to_owned();

    DemoWorld {
        aster_public: public_profile(aster_id, "Aster"),
        rowan_public: public_profile(rowan_id, "Rowan"),
        aster_private,
        rowan_private,
        introduction_proposal: IntroductionProposal::awaiting_interest(
            [aster_id, rowan_id],
            now + Duration::days(2),
        ),
        meetup_proposal: MeetupProposal::new(
            [aster_id, rowan_id],
            "Lantern Garden Cafe".to_owned(),
            now + Duration::days(3),
            now + Duration::days(2),
        ),
    }
}

fn private_profile(user_id: UserId) -> PrivateSocialProfile {
    PrivateSocialProfile {
        user_id,
        connection_goal: ConnectionGoal::Friendship,
        region: "North Harbor".to_owned(),
        maximum_distance_km: 24,
        distance_to_candidate_km: 8,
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
        preferred_meetup_types: vec!["quiet cafe".to_owned(), "garden walk".to_owned()],
    }
}

fn public_profile(user_id: UserId, alias: &str) -> PublicSocialProfile {
    PublicSocialProfile {
        user_id,
        alias: alias.to_owned(),
        approximate_region: "North Harbor".to_owned(),
        biography: "Curious, grounded, and happiest around food and gentle adventures.".to_owned(),
        selected_interests: vec!["Cooking".to_owned(), "Live music".to_owned()],
        connection_intention: ConnectionGoal::Friendship,
    }
}
