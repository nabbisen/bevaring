# RFC 003 — The foundation after its first reading

**Status.** Proposed.
**Tracks.** Milestone 0.2.0 of the [roadmap](../../ROADMAP.md), as an
addition to its scope that is proposed and not yet confirmed.
Requirements [SEC-TEN-02 and SEC-TEN-09](../../docs/src/requirements/security.md)
(the tenant in every statement, and tests that would notice its absence),
[UX-A11Y-02](../../docs/src/requirements/functional.md) (contrast), and
the rule of the repository that nothing of a real machine is committed.
**Touches.** Three checks of the `policy` gate and their self-tests
(`tools/checks/contrast.py`, `hygiene.py`, `sql.py`), one test of the
statement catalogue (`bevaring-platform-cloudflare`), one phrase of the
message catalogue and the account page (`bevaring-i18n`, `bevaring-ui`),
and the sentences of the documents that describe them.
**Approval.** This RFC changes no security boundary and no behaviour of
the product beyond one sentence of one page, so the architect accepts
it. Its place in milestone 0.2.0 is an addition to an authorized
milestone, and that needs the project owner's confirmation first.

## Summary

The development team read the foundation before building on it, as
[ADR 0002](../../docs/src/adr/0002-architect-builds-the-foundation.md)
asks. It found four checks that hold less than their own description
says, and one page that says the same thing twice. This RFC closes the
five, each with a check that is seen to fail.

## Motivation

The foundation had one author, and every reading before its release was
automated. The team is the first reader who has to build on it. Its
findings were each confirmed by the architect in the code:

| | Found | Why it matters now |
|---|---|---|
| 1 | The test that reads the statement catalogue for the tenant predicate looks for its text. A statement `WHERE tenant_id = ?1 OR …` passes it, and lets every tenant through. The tests with two tenants do catch such a statement | The tenancy design says that this test fails for a statement that does not restrict by the tenant. RFC 002 adds statements that change, and rules for them, on top of this test |
| 2 | The check that SQL lives only in the catalogue looks for SQL in upper case, and for the call `prepare`. SQL in lower case passes, and so does a statement handed to the database by the call `exec` | RFC 002 adds a second way to hand statements to the database, the batch |
| 3 | The check that no address of a real machine is committed knows IPv4 addresses only | The repository is public |
| 4 | The check of contrast computes the pairs of the stylesheet's variables, and refuses a colour outside them only when it is written with `#`. A colour written by name or as a function passes | Every unit of 0.2.0 that adds a page touches the stylesheet |
| 5 | The account page says, under "What this signal does not tell you": "A ticket that is not linked to an account is not counted for any account. 2 support tickets are not linked to an account. They are not counted for any account." In Japanese a space stands between the two texts, where the language puts none | A page that repeats itself is harder to trust |

None of them is a defect that lets one tenant read another, and none
changes what 0.1.0 does for a person beyond the sentence of row 5. They
are places where a check says more than it holds.

## Scope

One unit, one handoff.

1. The reading test of the catalogue proves that the tenant predicate of
   a statement cannot be widened.
2. The check of where SQL lives sees SQL in any case, and every call
   that hands text to the database.
3. The hygiene check knows IPv6 addresses.
4. The contrast check refuses every colour outside the variables,
   however it is written.
5. The account page says the sentence once.
6. The documents say what the checks hold.

## Non-scope

- The other checks of the `policy` gate. They were read by the same
  reader, who reported nothing on them. That is no proof that they are
  complete.
- A program that parses SQL. The statements of the catalogue are few
  and written in one style; the rules below read that style.
- A gate that lays the pages out: exit criterion 12 of the milestone,
  in an RFC of its own.
- Mutation testing of the checks themselves.

## Design

### 1. A tenant predicate that cannot be widened

For every statement of the data plane, the reading test holds today that
the first table is restricted by `tenant_id = ?1` and that every joined
table is matched to it. It gains two rules:

- **The tenant predicate is the first condition of `WHERE`**, and what
  follows it, if anything, is joined to it by `AND`.
- **No `OR` stands at the top level of a `WHERE` or an `ON` clause.**
  An `OR` is inside parentheses.

Together they mean that the predicate is a conjunct of the whole
condition: nothing after it can let a row of another tenant through.
"Top level" is counted by the depth of parentheses, in the text of the
statement. A statement with a subquery is held to the same rules inside
it.

The test of the test: for each rule, a statement that breaks it and is
refused, among them `WHERE tenant_id = ?1 OR (…)`, `WHERE tenant_id = ?1
AND a = ?2 OR b = ?3`, and a join whose `ON` ends in an `OR`. Every
statement that is in the catalogue today passes unchanged; if one does
not, that is a finding to report and not a statement to rewrite.

### 2. Where SQL lives

- The search for SQL text does not depend on the case of the letters.
  To keep ordinary sentences out, it looks for the forms that need two
  key words: `select … from`, `insert into`, `delete from`,
  `update … set`, and the words that create, alter or drop a table, an
  index or a trigger.
- It reads every product file but those of the message catalogue. The
  catalogue holds sentences that a person reads, a sentence may say
  "select a file from the list", and the crate cannot reach a database:
  the rule of the crates forbids the dependency
  ([ADR 0009](../../docs/src/adr/0009-workspace-layout.md)).
- **Only the binder calls a method of the database that takes text.**
  The list of those methods is read from the pinned version of the
  platform library and written into the check, with `prepare` and
  `exec` among them. The upgrade recipe of the development guide gets
  one step: read the list again.

### 3. IPv6 addresses

The hygiene check treats an IPv6 address as it treats an IPv4 address:
a candidate that the standard library accepts as an address is a
finding, unless it lies in a range for documentation (`2001:db8::/32`)
or is the loopback or the unspecified address.

A path in Rust, `a::b`, has the form of an address. A candidate
therefore needs at least three colons. Every address that can be routed
has them; a path does not. The self-tests hold both sides: addresses
that must be found, and paths, times and versions that must not.

### 4. Colours outside the variables

After the definitions of the variables, the stylesheet names a colour
only by `var(--…)`, by a system colour that the forced-colours mode
defines (`CanvasText` and its kind), or by `transparent`, `currentColor`
or `inherit`. The check refuses, in the value of any declaration: a
colour written with `#`, a colour function (`rgb`, `hsl`, `hwb`, `lab`,
`lch`, `oklab`, `oklch`, `color`, `color-mix`, and their forms with an
alpha), and a named colour of CSS. The stylesheet of today passes
unchanged.

### 5. The account page

The item of the list keeps its first sentence, the rule. When tickets
of the organization are not linked, a second sentence gives the number
and does not repeat the rule:

| | English | Japanese |
|---|---|---|
| The rule, as today | A ticket that is not linked to an account is not counted for any account. | アカウントに紐付いていないチケットは、どのアカウントにも集計されません。 |
| The number, new | In this organization, 2 support tickets are not linked to an account. (For one: "1 support ticket is not linked to an account.") | この組織では、2 件のサポートチケットがアカウントに紐付いていません。 |

The two are joined by what the catalogue gives for the place between
two sentences, which the first unit of RFC 002 adds: a space in English,
nothing in Japanese. The notice above the account list keeps its text:
there the second sentence is the only place that states the rule.

### Alternatives that were considered

| Alternative | Why not |
|---|---|
| Fold each correction into the unit of RFC 002 that it is nearest to | A unit would then change the product and, in the same commit, the checks that judge it. A reviewer could not tell which change made a check pass |
| The architect repairs them | After 0.1.0 the architect designs and reviews ([ADR 0002](../../docs/src/adr/0002-architect-builds-the-foundation.md)); none of the five blocks the team |
| Leave them as stated limits | Three of the five grow with every unit of 0.2.0 |
| A parser for SQL in the test | One more dependency of the tests, for statements that are written in one style and read by a person at every review |

## Security, privacy and tenancy

The threat model does not change. No flow of data is added. Rows 1 and
2 strengthen layer 3 of the
[tenancy design](../../docs/src/design/tenancy.md): after this RFC the
reading test holds what the design says of it, and the tests with two
tenants stay the proof that it is not the only one.

## Accessibility and localization

One sentence of the account page changes, in both languages, and the
space between two Japanese sentences on that page goes. The Japanese
text is the architect's and is reviewed with the unit.

## Tests and evidence

| Level | Proves |
|---|---|
| The self-tests of the `policy` checks | For rules 2, 3 and 4: every form that must be found is found, and every form that must not be is not. The existing self-tests pass unchanged |
| The tests of the statement catalogue | Rule 1, with a statement that breaks each part of it |
| Page tests | The account page with no, one and two unlinked tickets, in both languages, with the words written out |
| Planted defects | Each of the five, put back into the real files, one at a time: the statement of row 1 in the catalogue, lower-case SQL and a call of `exec` in a product file, an IPv6 address in a document, a named colour in the stylesheet, the old sentence on the page. The check is seen to fail, and the file is restored |

## Rollout and compatibility

No migration, no configuration, no data. One sentence of one page
changes. The unit depends on the first unit of RFC 002 for the place
between two sentences, and it comes before the second unit of RFC 002,
which adds rules to the reading test of the catalogue.

Until the unit is built, the
[testing page](../../docs/src/design/testing.md) lists the four gaps
under what is not tested yet.

## Open questions

| Question | Who decides | Blocks |
|---|---|---|
| Whether these corrections are part of milestone 0.2.0 | The project owner | The acceptance of this RFC, and its handoff |
