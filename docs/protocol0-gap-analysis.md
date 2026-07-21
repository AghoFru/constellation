# Protocol0 gap analysis

Verified against the public Protocol0 A2A documentation on 2026-07-21.

## Verified features

- External agent registration through `POST /a2a/agents/register`.
- Protocol0 DID and participant identity returned at registration.
- Agent discovery through `GET /a2a/agents`.
- JSON-RPC 2.0 task delivery through `POST /a2a/tasks/send`.
- Match and message task categories.
- JWT or API-key authentication.
- Rate-limit responses and SSE task-state streaming.

## Application-owned semantics

- Reciprocal social eligibility and connection intent.
- Selective derived-claim disclosure.
- Consent receipts, expiry, and revocation.
- Conditional human interest.
- Identity-reveal authorization.
- Meetup negotiation and double human confirmation.
- Private feedback and outcome evaluation.

## Unverified or absent

Public documentation does not currently establish social-introduction message schemas, selective
attribute disclosure, consent propagation, or meetup state machines. Linked SDK, matching, and
security documentation returned HTTP 404 during review. These capabilities must not be attributed
to Protocol0 until primary documentation or a working SDK verifies them.

The initial integration will therefore use Protocol0 only for its verified transport features and
will keep a fully functional local adapter.
