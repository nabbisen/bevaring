# Handoffs of RFC 003 — The foundation after its first reading

This is the entry point for whoever builds
[RFC 003](../../accepted/003-the-foundation-after-its-first-reading.md).
The RFC is the design and is binding. It has one unit.

## The unit

| Unit | Handoff | Depends on | State |
|---|---|---|---|
| 003-01 | [Checks that hold what they say](./01-checks-that-hold-what-they-say.md) | 002-01 | **Ready.** Unit 002-01 is accepted. The architect read this handoff against `main` at `ccdefe2` on 2026-12-30 and changed parts 4 and 5 for what that unit built |

Its place among the units of the milestone: after
[002-01](../002-changing-state-safely/README.md) and before 002-02,
which adds rules to the tests that this unit rewrites.

## What holds for the unit

The same as for every unit of RFC 002, and it is written there once:
[what holds for every unit](../002-changing-state-safely/README.md#what-holds-for-every-unit),
[when to stop and ask](../002-changing-state-safely/README.md#when-to-stop-and-ask)
and [the review](../002-changing-state-safely/README.md#the-review).

One thing is different, and the handoff says where: this unit **does**
change checks of the `policy` gate. It changes the ones its handoff
names, in the way the handoff states, and no other.
