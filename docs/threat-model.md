# Threat model

The first release assumes external agents and registries may be malicious.

## Principal risks

- A fake user supplies an optimized or stolen identity.
- An external agent probes repeated requests to infer private attributes.
- A participant attempts to reveal identity before mutual approval.
- A registry correlates approximate claims to identify a person.
- A model or external message injects instructions into the application.
- Retries or concurrency confirm a meetup after only one human accepted.
- Detailed feedback leaks to the other participant.

## Initial controls

- Private and public profile types are separate.
- Compatibility messages contain bands, expiry, and uncertainty, not raw attributes.
- Introduction and meetup transitions require independent participant identities.
- Expiry is evaluated at the transition boundary.
- The domain never treats model output as authorization.
- External calls will have strict schemas, timeouts, retry budgets, and request limits.

Authentication, durable audit receipts, revocation propagation, rate limiting, and abuse reporting
must be complete before real-user testing.
