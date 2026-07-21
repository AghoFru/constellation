mod consent;
mod matching;
mod profile;
mod synthetic;

pub use consent::{
    ConsentError, IntroductionProposal, IntroductionStatus, MeetupProposal, MeetupStatus,
};
pub use matching::{CompatibilityAssessment, CompatibilityBand, ConstraintResults, assess_pair};
pub use profile::{ConnectionGoal, PrivateSocialProfile, PublicSocialProfile, UserId};
pub use synthetic::{DemoWorld, demo_world};
