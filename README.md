# Constellation

**A user-owned social network where your agent goes first.**

[![CI](https://github.com/AghoFru/constellation/actions/workflows/ci.yml/badge.svg)](https://github.com/AghoFru/constellation/actions/workflows/ci.yml)
[![License: AGPL v3](https://img.shields.io/badge/license-AGPL--3.0-blue.svg)](LICENSE)

Social software makes people search, rank, swipe, and perform. Constellation explores a different
model: every person has a small private agent that learns what belongs in their life, talks to
other user-owned agents, and returns with a few considered introductions.

The introduction might be a new friend, a collaborator, a local group, an activity, or a date.
There is no infinite people feed. The agent can explore, but the human remains the authority.

> Your agent can knock on doors. Only you can open one.

## The product loop

```text
You teach your agent                         Other people do the same
         |                                            |
         v                                            v
 private goals, interests, limits              their private agents
         |                                            |
         +---------- derived claims only -------------+
                              |
                              v
                reciprocal fit and feasibility
                              |
                              v
                 a considered introduction
                              |
                              v
               both humans independently approve
                              |
                              v
                    identity reveal or meetup
```

Agents never exchange raw private profiles. They can compare bounded, derived claims such as
"schedule overlap is high" or "distance is impractical". Identity, messages, and plans stay
locked behind explicit human consent.

## What makes this different

- **Social, not dating-only.** Friendship, collaboration, communities, activities, and dating are
  connection modes built on the same consent model.
- **No feed to optimize.** Success is a useful connection, not another hour of engagement.
- **Reciprocal by construction.** A proposal must work for both people, not only the requester.
- **Private by default.** Raw traits stay with the user's agent. Disclosure is narrow and audited.
- **Editable understanding.** Inferences are suggestions the human can correct, hide, or delete.
- **Human authority.** Agents cannot reveal identity, speak as a person, or confirm a meetup alone.

## Current vertical slice

This repository is an early, synthetic-only prototype, not a production social network.

It currently includes:

- A Flutter mobile experience for the companion-first interaction.
- A responsive SolidJS web version for rapid product experiments.
- A Rust domain core for reciprocal constraints and evidence-grounded explanations.
- Explicit introduction and meetup consent state machines.
- A bounded Axum API over deterministic demo state.
- Tests for reciprocal feasibility, consent expiry, identity protection, and double approval.

It does not claim to predict human compatibility. It does not scrape platforms, send messages as
users, expose exact location, or use real people's data.

## Architecture

```text
 Flutter mobile            SolidJS web
       |                         |
       +----------+--------------+
                  |
              Axum API
                  |
        Rust application boundary
                  |
  profiles | assessment | consent | meetup
                  |
        PostgreSQL adapter (next)
                  |
       Protocol0 adapter (next)
```

Dependencies point inward. Presentation code cannot authorize disclosure. Pure Rust domain code
owns consequential transitions, while database, clocks, models, and network transports sit behind
narrow adapters.

Constellation currently treats Protocol0 as an external agent transport boundary, not as product
semantics. The application owns selective disclosure, reciprocal interest, consent, and meetup
state. See [the verified gap analysis](docs/protocol0-gap-analysis.md).

## Run it

Requirements: Rust 1.96+, Flutter 3.44+, Node 26+, and pnpm 11+.

Start the API:

```bash
cargo run -p constellation-api
```

Start the web client in another terminal:

```bash
pnpm install
pnpm --filter @constellation-social/web dev
```

Run the Flutter client:

```bash
cd apps/mobile
flutter run
```

PostgreSQL is reserved for the persistence phase and can be started with:

```bash
docker compose up -d postgres
```

## Verify it

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
pnpm --filter @constellation-social/web build
pnpm --filter @constellation-social/web lint
flutter --suppress-analytics analyze apps/mobile
flutter test apps/mobile
```

## Privacy invariants

- Discovery and abstract compatibility checks can be enabled without identity disclosure.
- Both humans must independently request an introduction before identity can be revealed.
- A meetup requires two independent approvals.
- Expired or revoked consent cannot authorize a transition.
- Rejection details and private feedback never cross the agent boundary.
- Model output is evidence, never authorization.

Read [the architecture](docs/architecture.md) and [threat model](docs/threat-model.md) before
extending any disclosure or automation path.

## Direction

Constellation should begin as a coherent application with open domain contracts. A new social
protocol is premature until multiple independent clients or registries need the same wire format.
Protocol0 can provide agent identity, discovery, and messaging where its public interface is
verified. Constellation should own only the missing social and consent semantics.

The next milestones are:

1. Persist profiles, consent receipts, disclosure logs, and bounded jobs in PostgreSQL.
2. Build onboarding around connection modes, tradeoffs, and editable agent understanding.
3. Add 100 deterministic synthetic people, groups, activities, and registries.
4. Implement a complete local protocol adapter, then the validated Protocol0 transport adapter.
5. Add audit, revocation, export, deletion, feedback, and adversarial privacy tests.
6. Test whether the product creates useful introductions before adding growth mechanics.

## License

Constellation is open source under [AGPL-3.0-only](LICENSE). The network-facing copyleft license is
intentional: improvements to the shared social infrastructure should remain available to users.
