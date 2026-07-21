use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{PrivateProfile, UserId};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompatibilityBand {
    Incompatible,
    Low,
    Moderate,
    High,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConstraintResults {
    pub reciprocal_age: bool,
    pub reciprocal_gender_interest: bool,
    pub relationship_goal: bool,
    pub distance: bool,
    pub smoking: bool,
}

impl ConstraintResults {
    #[must_use]
    pub fn passed(&self) -> bool {
        self.reciprocal_age
            && self.reciprocal_gender_interest
            && self.relationship_goal
            && self.distance
            && self.smoking
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompatibilityAssessment {
    pub first_user_id: UserId,
    pub second_user_id: UserId,
    pub constraints: ConstraintResults,
    pub lifestyle: CompatibilityBand,
    pub communication: CompatibilityBand,
    pub values: CompatibilityBand,
    pub interest_overlap: CompatibilityBand,
    pub practical_feasibility: CompatibilityBand,
    pub uncertainty: f32,
    pub explanation: Vec<String>,
    pub tensions: Vec<String>,
}

#[must_use]
pub fn assess_pair(first: &PrivateProfile, second: &PrivateProfile) -> CompatibilityAssessment {
    let constraints = evaluate_constraints(first, second);
    let values = band_for_overlap(&first.values, &second.values);
    let interests = band_for_overlap(&first.interests, &second.interests);
    let communication = if first.communication_style == second.communication_style {
        CompatibilityBand::High
    } else {
        CompatibilityBand::Moderate
    };
    let practical = if constraints.distance {
        CompatibilityBand::High
    } else {
        CompatibilityBand::Incompatible
    };

    CompatibilityAssessment {
        first_user_id: first.user_id,
        second_user_id: second.user_id,
        lifestyle: interests,
        communication,
        values,
        interest_overlap: interests,
        practical_feasibility: practical,
        uncertainty: 0.22,
        explanation: grounded_explanation(values, interests, communication, &constraints),
        tensions: grounded_tensions(first, second),
        constraints,
    }
}

fn evaluate_constraints(first: &PrivateProfile, second: &PrivateProfile) -> ConstraintResults {
    ConstraintResults {
        reciprocal_age: first.accepted_ages.contains(second.age)
            && second.accepted_ages.contains(first.age),
        reciprocal_gender_interest: first.interested_genders.contains(&second.gender)
            && second.interested_genders.contains(&first.gender),
        relationship_goal: first.relationship_goal == second.relationship_goal,
        distance: first.distance_to_candidate_km <= first.maximum_distance_km
            && second.distance_to_candidate_km <= second.maximum_distance_km,
        smoking: (!second.smokes || first.accepts_smoking)
            && (!first.smokes || second.accepts_smoking),
    }
}

fn band_for_overlap(first: &[String], second: &[String]) -> CompatibilityBand {
    let first_set: BTreeSet<&str> = first.iter().map(String::as_str).collect();
    let second_set: BTreeSet<&str> = second.iter().map(String::as_str).collect();
    let shared_count = first_set.intersection(&second_set).count();
    let total_count = first_set.union(&second_set).count();

    match (shared_count, total_count) {
        (0, _) => CompatibilityBand::Low,
        (shared, total) if shared * 2 >= total => CompatibilityBand::High,
        _ => CompatibilityBand::Moderate,
    }
}

fn grounded_explanation(
    values: CompatibilityBand,
    interests: CompatibilityBand,
    communication: CompatibilityBand,
    constraints: &ConstraintResults,
) -> Vec<String> {
    let mut reasons = Vec::with_capacity(3);
    if constraints.passed() {
        reasons.push("Both agents confirmed the major reciprocal constraints.".to_owned());
    }
    if values != CompatibilityBand::Low {
        reasons.push("Their confirmed values show meaningful overlap.".to_owned());
    }
    if interests != CompatibilityBand::Low || communication == CompatibilityBand::High {
        reasons.push(
            "Their interests and communication pace offer an easy starting point.".to_owned(),
        );
    }
    reasons
}

fn grounded_tensions(first: &PrivateProfile, second: &PrivateProfile) -> Vec<String> {
    if first.communication_style == second.communication_style {
        Vec::new()
    } else {
        vec!["Their preferred communication rhythms differ and deserve a conversation.".to_owned()]
    }
}

#[cfg(test)]
mod tests {
    use crate::demo_world;

    use super::*;

    #[test]
    fn reciprocal_constraints_pass_for_demo_pair() {
        let world = demo_world();
        let assessment = assess_pair(&world.alice_private, &world.bob_private);

        assert!(assessment.constraints.passed());
        assert!(!assessment.explanation.is_empty());
    }

    #[test]
    fn one_sided_age_acceptance_is_rejected() {
        let mut world = demo_world();
        world.bob_private.accepted_ages.maximum = 30;

        let assessment = assess_pair(&world.alice_private, &world.bob_private);

        assert!(!assessment.constraints.reciprocal_age);
        assert!(!assessment.constraints.passed());
    }
}
