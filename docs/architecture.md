# Architecture

AgenticMatch separates presentation, application coordination, pure domain logic, and external
transport. Dependencies point inward.

## Presentation

Flutter is the primary consumer client. SolidJS supports the web experience and rapid visual
experiments. Neither client decides whether an identity may be revealed or a date is confirmed.

## Domain

The Rust domain crate owns profiles, reciprocal assessment, match consent, and date consent. The
matcher evaluates each hard constraint in both directions. Explanations are assembled only from
structured evidence already present in an assessment.

## Application API

Axum exposes bounded endpoints for the synthetic demonstration. In-memory state is intentionally
temporary. The next persistence adapter will store canonical state in PostgreSQL and use database
transactions for concurrent approvals.

## Protocol boundary

Protocol0 is transport for agent identity, discovery, and A2A tasks. Dating semantics remain in
AgenticMatch. An adapter will filter domain messages into a minimal derived-claim envelope before
performing any external request.
