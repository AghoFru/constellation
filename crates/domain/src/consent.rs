use std::collections::HashSet;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::UserId;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatchStatus {
    Discovered,
    AgentCompatible,
    AwaitingHumanInterest,
    MutuallyInterested,
    Rejected,
    Expired,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MatchProposal {
    pub participants: [UserId; 2],
    pub status: MatchStatus,
    pub expires_at: DateTime<Utc>,
    interested_users: HashSet<UserId>,
}

impl MatchProposal {
    #[must_use]
    pub fn awaiting_interest(participants: [UserId; 2], expires_at: DateTime<Utc>) -> Self {
        Self {
            participants,
            status: MatchStatus::AwaitingHumanInterest,
            expires_at,
            interested_users: HashSet::with_capacity(2),
        }
    }

    pub fn express_interest(
        &mut self,
        user_id: UserId,
        now: DateTime<Utc>,
    ) -> Result<MatchStatus, ConsentError> {
        self.ensure_active(user_id, now)?;
        self.interested_users.insert(user_id);
        if self.interested_users.len() == self.participants.len() {
            self.status = MatchStatus::MutuallyInterested;
        }
        Ok(self.status)
    }

    #[must_use]
    pub fn may_reveal_identity(&self, now: DateTime<Utc>) -> bool {
        self.status == MatchStatus::MutuallyInterested && now < self.expires_at
    }

    fn ensure_active(&mut self, user_id: UserId, now: DateTime<Utc>) -> Result<(), ConsentError> {
        if !self.participants.contains(&user_id) {
            return Err(ConsentError::NotParticipant);
        }
        if now >= self.expires_at {
            self.status = MatchStatus::Expired;
            return Err(ConsentError::Expired);
        }
        if self.status != MatchStatus::AwaitingHumanInterest {
            return Err(ConsentError::InvalidMatchState(self.status));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DateStatus {
    AwaitingBothUsers,
    AcceptedByOne,
    Confirmed,
    Declined,
    Expired,
    Canceled,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DateProposal {
    pub participants: [UserId; 2],
    pub venue_name: String,
    pub starts_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub status: DateStatus,
    accepted_users: HashSet<UserId>,
}

impl DateProposal {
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
            status: DateStatus::AwaitingBothUsers,
            accepted_users: HashSet::with_capacity(2),
        }
    }

    pub fn accept(
        &mut self,
        user_id: UserId,
        now: DateTime<Utc>,
    ) -> Result<DateStatus, ConsentError> {
        if !self.participants.contains(&user_id) {
            return Err(ConsentError::NotParticipant);
        }
        if now >= self.expires_at {
            self.status = DateStatus::Expired;
            return Err(ConsentError::Expired);
        }
        if matches!(self.status, DateStatus::Confirmed | DateStatus::Declined) {
            return Err(ConsentError::InvalidDateState(self.status));
        }
        self.accepted_users.insert(user_id);
        self.status = if self.accepted_users.len() == self.participants.len() {
            DateStatus::Confirmed
        } else {
            DateStatus::AcceptedByOne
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
    #[error("the match is in invalid state {0:?}")]
    InvalidMatchState(MatchStatus),
    #[error("the date is in invalid state {0:?}")]
    InvalidDateState(DateStatus),
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;

    #[test]
    fn identity_requires_two_independent_interests() {
        let users = [UserId::new(), UserId::new()];
        let now = Utc::now();
        let mut proposal = MatchProposal::awaiting_interest(users, now + Duration::hours(2));

        assert_eq!(
            proposal.express_interest(users[0], now),
            Ok(MatchStatus::AwaitingHumanInterest)
        );
        assert!(!proposal.may_reveal_identity(now));
        assert_eq!(
            proposal.express_interest(users[1], now),
            Ok(MatchStatus::MutuallyInterested)
        );
        assert!(proposal.may_reveal_identity(now));
    }

    #[test]
    fn date_requires_two_acceptances() {
        let users = [UserId::new(), UserId::new()];
        let now = Utc::now();
        let mut date = DateProposal::new(
            users,
            "Lantern Cafe".to_owned(),
            now + Duration::days(2),
            now + Duration::hours(12),
        );

        assert_eq!(date.accept(users[0], now), Ok(DateStatus::AcceptedByOne));
        assert_eq!(date.accept(users[1], now), Ok(DateStatus::Confirmed));
    }

    #[test]
    fn expired_interest_never_reveals_identity() {
        let users = [UserId::new(), UserId::new()];
        let now = Utc::now();
        let mut proposal = MatchProposal::awaiting_interest(users, now);

        assert_eq!(
            proposal.express_interest(users[0], now),
            Err(ConsentError::Expired)
        );
        assert!(!proposal.may_reveal_identity(now));
    }
}
