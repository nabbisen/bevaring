# ADR 0011: Identifiers are UUIDs of version 7; time is an instant in UTC

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect

## Context

Records are created in a distributed runtime, are shown in addresses, are
exported, and may one day be moved between databases
([ADR 0006](0006-tenant-data-placement.md)). Evidence arrives late and
out of order, and people in different time zones read it.

## Decision

**Identifiers**

1. A record created by Bevaring is identified by a **UUID of version 7**
   (RFC 9562). It needs no central counter, does not reveal how many
   records exist, and sorts by creation time.
2. It is **stored and written as text**, in lowercase canonical form.
   Text sorts in the same order as the value, and can be read in every
   tool.
3. **Each kind of record has its own identifier type.** An account
   identifier cannot be passed where a ticket identifier is expected.
4. An identifier from a source system is an **external reference**. It
   has meaning only together with its tenant and its source, and never
   serves as a Bevaring identifier.
5. A tenant is addressed by a **slug**: 3 to 40 characters, lowercase
   letters, digits and hyphens, starting with a letter. The slug selects;
   it proves nothing.

**Time**

6. A point in time is an **instant in UTC**, in milliseconds since the
   Unix epoch, stored as an integer. There is no local time in the model
   or in storage.
7. Evidence carries **when it happened** according to the source and
   **when Bevaring received it**. The difference makes it possible to say
   what was known at a given moment.
8. A time is always **shown with its time zone**. Until the time zone of
   a person is designed ([DEC-19](../requirements/open-decisions.md)),
   every time is shown in UTC and labelled so.
9. Code does not read the clock. The instant "now" is passed in, so that
   every rule is a function of its inputs and can be tested.

## Consequences

- Identifiers can be created anywhere and merged without collision.
- A text identifier takes 36 bytes where a binary one takes 16. At the
  expected sizes this is accepted for readability.
- Version 7 embeds the creation time in the identifier. An identifier
  that is shown therefore reveals when its record was created.
- Showing UTC is correct and not convenient. It is a known limit until
  DEC-19 is closed.

## Alternatives considered

- **Sequential integers.** They reveal volumes, and collide when data of
  two databases is merged.
- **UUID version 4.** Random order scatters inserts across an index and
  gives no natural order to a timeline.
- **ULID.** The same properties as version 7, without being a standard.
- **Local times with offsets.** Two representations of one instant invite
  comparing them wrongly.
