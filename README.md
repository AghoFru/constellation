# AgenticMatch

AgenticMatch is an open-source experiment in user-owned relationship agents. Each person teaches
a small private companion what matters to them. Agents evaluate reciprocal fit and return only
thoughtful possibilities. Humans approve every identity reveal, message, and date confirmation.

This repository contains the first vertical slice. It uses synthetic people only and makes no
claim that it can predict romantic compatibility.

## What works

- A Flutter mobile companion with resting, exploring, and returning states.
- A responsive SolidJS web experience with the same interaction.
- A Rust domain core with reciprocal hard constraints and grounded explanations.
- Independent mutual-interest and double-confirmation state machines.
- A small Axum demo API backed by deterministic application logic.
- Tests for reciprocal constraints, expiry, identity protection, and confirmation.

## Architecture

```text
Flutter mobile       SolidJS web
       \                 /
        \               /
           Axum API
              |
     Rust application boundary
              |
  matching | consent | profiles
              |
      PostgreSQL (next phase)
              |
 Protocol0 adapter (next phase)
```

Presentation code cannot authorize disclosure. The Rust domain owns all consequential state
transitions. Private attributes never enter public profile or protocol response types.

## Run locally

Requirements: Rust 1.96+, Flutter 3.44+, Node 26+, and pnpm 11+.

```bash
cargo run -p agentic-match-api
```

In another terminal:

```bash
cd apps/web
pnpm install
pnpm dev
```

For mobile:

```bash
cd apps/mobile
flutter run
```

## Verify

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
pnpm --filter @agentic-match/web build
pnpm --filter @agentic-match/web lint
flutter --suppress-analytics analyze apps/mobile
flutter test apps/mobile
```

## Privacy model

- Search and compatibility checks are allowed by default.
- Identity stays hidden until both humans independently express interest.
- A date requires two independent human approvals.
- Expired consent cannot authorize disclosure.
- No detailed rejection reason is sent to another person.
- Synthetic data is the only supported dataset in this version.

See [the threat model](docs/threat-model.md) and
[Protocol0 gap analysis](docs/protocol0-gap-analysis.md).

## Current limitations

- Demo state is held in memory and resets with the API process.
- The Flutter and SolidJS clients currently demonstrate the interaction locally.
- PostgreSQL persistence, authentication, audit storage, and background jobs are not connected.
- Protocol0 transport is documented but not implemented in this first slice.
- The synthetic world contains one demonstration pair, not the planned 100-person corpus.

## Roadmap

1. Persist profiles, consent, disclosure receipts, and jobs in PostgreSQL.
2. Build evidence-based onboarding and editable agent understanding.
3. Generate 100 deterministic synthetic inhabitants and registries.
4. Add the fully functional local protocol adapter.
5. Add the bounded, validated Protocol0 transport adapter.
6. Complete the date negotiation, feedback, audit, export, and deletion flows.
7. Run an adversarial privacy review before any real-user alpha.

AgenticMatch is licensed under AGPL-3.0-only.
