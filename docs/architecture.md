# Architecture

Constellation separates presentation, application coordination, pure domain logic, and external
transport. Dependencies point inward.

## Presentation

Flutter is the primary consumer client. SolidJS supports the web experience and rapid visual
experiments. Neither client decides whether an identity may be revealed or a meetup is confirmed.

## Domain

The Rust domain crate owns social profiles, reciprocal assessment, introduction consent, and
meetup consent. The matcher evaluates practical constraints in both directions. Explanations are
assembled only from structured evidence already present in an assessment.

Connection intent is explicit. Friendship, collaboration, community, and dating can share the
same authorization machinery while keeping mode-specific profile fields and policies separate.

## Application API

Axum exposes bounded endpoints for the synthetic demonstration. In-memory state is intentionally
temporary. The persistence adapter will store canonical state in PostgreSQL and use database
transactions for concurrent approvals.

## Protocol boundary

Protocol0 is transport for agent identity, discovery, and agent-to-agent tasks. Constellation owns
social semantics. An adapter will filter domain messages into a minimal derived-claim envelope
before performing any external request.
