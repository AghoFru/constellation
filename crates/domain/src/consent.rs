use std::collections::HashSet;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::UserId;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IntroductionStatus {
    Discovered,
    AgentCompatible,
    AwaitingHumanInterest,
    MutuallyInterested,
    Rejected,
    Expired,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IntroductionProposal {
    pub participants: [UserId; 2],
    pub status: IntroductionStatus,
    pub expires_at: DateTime<Utc>,
    interested_users: HashSet<UserId>,
}

impl IntroductionProposal {
    #[must_use]
    pub fn awaiting_interest(participants: [UserId; 2], expires_at: DateTime<Utc>) -> Self {
        Self {
            participants,
            status: IntroductionStatus::AwaitingHumanInterest,
            expires_at,
            interested_users: HashSet::with_capacity(2),
        }
    }

    pub fn express_interest(
        &mut self,
        user_id: UserId,
        now: DateTime<Utc>,
    ) -> Result<IntroductionStatus, ConsentError> {
        self.ensure_active(user_id, now)?;
        self.interested_users.insert(user_id);
        if self.interested_users.len() == self.participants.len() {
            self.status = IntroductionStatus::MutuallyInterested;
        }
        Ok(self.status)
    }

    #[must_use]
    pub fn may_reveal_identity(&self, now: DateTime<Utc>) -> bool {
        self.status == IntroductionStatus::MutuallyInterested && now < self.expires_at
    }

    fn ensure_active(&mut self, user_id: UserId, now: DateTime<Utc>) -> Result<(), ConsentError> {
        if !self.participants.contains(&user_id) {
            return Err(ConsentError::NotParticipant);
        }
        if now >= self.expires_at {
            self.status = IntroductionStatus::Expired;
            return Err(ConsentError::Expired);
        }
        if self.status != IntroductionStatus::AwaitingHumanInterest {
            return Err(ConsentError::InvalidIntroductionState(self.status));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MeetupStatus {
    AwaitingBothUsers,
    AcceptedByOne,
    Confirmed,
    Declined,
    Expired,
    Canceled,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MeetupProposal {
    pub participants: [UserId; 2],
    pub venue_name: String,
    pub starts_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub status: MeetupStatus,
    accepted_users: HashSet<UserId>,
}

impl MeetupProposal {
    #[must_use]
    pub fn new(
        participants: [UserId; 2],
        venue_name: String,
        starts_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Self {
        Self {
            participants,
            venue_name,
            starts_at,
            expires_at,
            status: MeetupStatus::AwaitingBothUsers,
            accepted_users: HashSet::with_capacity(2),
        }
    }

    pub fn accept(
        &mut self,
        user_id: UserId,
        now: DateTime<Utc>,
    ) -> Result<MeetupStatus, ConsentError> {
        if !self.participants.contains(&user_id) {
            return Err(ConsentError::NotParticipant);
        }
        if now >= self.expires_at {
            self.status = MeetupStatus::Expired;
            return Err(ConsentError::Expired);
        }
        if matches!(
            self.status,
            MeetupStatus::Confirmed | MeetupStatus::Declined
        ) {
            return Err(ConsentError::InvalidMeetupState(self.status));
        }
        self.accepted_users.insert(user_id);
        self.status = if self.accepted_users.len() == self.participants.len() {
            MeetupStatus::Confirmed
        } else {
            MeetupStatus::AcceptedByOne
        };
        Ok(self.status)
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ConsentError {
    #[error("the consent has expired")]
    Expired,
    #[error("the user is not a participant")]
    NotParticipant,
    #[error("the introduction is in invalid state {0:?}")]
    InvalidIntroductionState(IntroductionStatus),
    #[error("the meetup is in invalid state {0:?}")]
    InvalidMeetupState(MeetupStatus),
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;

    #[test]
    fn identity_requires_two_independent_interests() {
        let users = [UserId::new(), UserId::new()];
        let now = Utc::now();
        let mut proposal = IntroductionProposal::awaiting_interest(users, now + Duration::hours(2));

        assert_eq!(
            proposal.express_interest(users[0], now),
            Ok(IntroductionStatus::AwaitingHumanInterest)
        );
        assert!(!proposal.may_reveal_identity(now));
        assert_eq!(
            proposal.express_interest(users[1], now),
            Ok(IntroductionStatus::MutuallyInterested)
        );
        assert!(proposal.may_reveal_identity(now));
    }

    #[test]
    fn meetup_requires_two_acceptances() {
        let users = [UserId::new(), UserId::new()];
        let now = Utc::now();
        let mut meetup = MeetupProposal::new(
            users,
            "Lantern Cafe".to_owned(),
            now + Duration::days(2),
            now + Duration::hours(12),
        );

        assert_eq!(
            meetup.accept(users[0], now),
            Ok(MeetupStatus::AcceptedByOne)
        );
        assert_eq!(meetup.accept(users[1], now), Ok(MeetupStatus::Confirmed));
    }

    #[test]
    fn expired_interest_never_reveals_identity() {
        let users = [UserId::new(), UserId::new()];
        let now = Utc::now();
        let mut proposal = IntroductionProposal::awaiting_interest(users, now);

        assert_eq!(
            proposal.express_interest(users[0], now),
            Err(ConsentError::Expired)
        );
        assert!(!proposal.may_reveal_identity(now));
    }
}
