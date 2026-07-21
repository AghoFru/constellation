mod consent;
mod matching;
mod profile;
mod synthetic;

pub use consent::{ConsentError, DateProposal, DateStatus, MatchProposal, MatchStatus};
pub use matching::{CompatibilityAssessment, CompatibilityBand, ConstraintResults, assess_pair};
pub use profile::{AgeRange, Gender, PrivateProfile, PublicProfile, RelationshipGoal, UserId};
pub use synthetic::{DemoWorld, demo_world};
