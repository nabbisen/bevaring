# Testing

A test in Bevaring exists to prove a statement about the product. This
page says which statements are proven at which level, where the tests
live, and what is not proven yet.

## Levels

| Level | Proves | Lives in | Runs in |
|---|---|---|---|
| **Domain** | The rules of the model: the signal rule and its identities, identifiers, time, roles and scopes. Includes property tests over generated inputs. | `crates/core` | `test` gate |
| **Use case** | A use case requires its permission, applies the account scope, and assembles the right result, against a store held in memory | `crates/backend` | `test` gate |
| **Statement contract** | The real SQL statements and the real migrations, on SQLite: the schema rules, every statement against two tenants, the meaning of each query, and agreement with the in-memory store | `crates/platform-cloudflare` | `test` gate |
| **Page** | Every page, in both languages and every state, is a correct, accessible, script-free document with the right content | `crates/ui` | `test` gate |
| **Pipeline** | The request pipeline: the order of its steps, every refusal, the headers, the language choice, the log record | `crates/gateway` | `test` gate |
| **End to end** | The built Worker in the local Workers runtime, with the real database binding and static files: as six different users, with requests no browser sends, on data that was received days ago, without sign-in, with a configuration that cannot be used, and with a database that cannot answer. And the local server as the tools start it, from a shell that sets what it must not take: what it listens on, that it offers no debugger, what it writes, what the runtime in front of the Worker answers by itself, and that it ends with its tool in every way the tool is stopped | `tools/e2e.py` | `e2e` gate |
| **Policy** | Rules of the project that no compiler checks | `tools/checks` | `policy` gate |

The levels are chosen so that each statement is proven at the lowest
level that can prove it. The end-to-end level is small and proves only
what the levels below cannot: that the parts work together in the real
runtime.

## The statement contract tests

They carry the weight of tenant isolation, so they deserve a description.

- The test database is SQLite, created from the **same migration files**
  the product uses. The statements are the **same constants** the Worker
  sends to D1, and rows pass through the **same conversions**. Only the
  thinnest layer differs: the code that hands a statement to the database.
- The fixture holds **two tenants** whose records deliberately share
  identifiers where the schema allows it, and whose texts are marked. A
  result that contains a marked text of the other tenant fails.
- Four groups of tests:
  - **schema** — every table follows the rules of
    [Tenancy](./tenancy.md), layer 2, and declares its plane;
  - **isolation** — every statement of the data plane, run for one
    tenant, returns nothing of the other;
  - **semantics** — each statement means what its name says, including
    its edge cases;
  - **equivalence** — the store on SQL and the store in memory give the
    same answers to the same questions, so the use-case tests and the
    statement tests describe one behaviour.
- Static tests read the catalogue itself. Each statement is read with a
  grammar that holds its key, the tenant or the user, so that no
  condition widens it ([Tenancy](./tenancy.md), layer 3); statements that
  break each rule are tests too, and each is refused for that rule. A
  data-plane statement also binds the tenant first, and every statement
  names its columns and never touches a table of the other plane.

## Rules for tests

1. Tests are not written in the file they test. The tests of `a.rs` are
   in `a/tests.rs` (a gate checks this).
2. Time is an input. No test reads the clock, sleeps, or depends on the
   date it runs on.
3. A test needs no network and no installed service, up to the
   end-to-end level.
4. Fixtures say what they are for. A test builds the smallest world that
   shows its point.
5. Test code may use `unwrap` and `panic!`. Product code may not.
6. A test that exists because of a requirement says which one.
7. A defect is fixed together with the test that would have caught it.
8. A generated input that once made a property test fail is kept. The
   test library writes it to `proptest-regressions/` next to the crate's
   sources, and tries it first in every later run. These files are
   committed.

## Proving that a check can fail

A check that always passes proves nothing.

- The policy checks have their own tests, which feed each check the
  violation it exists for.
- When a test or a gate is added, it is run once against a deliberate
  violation, and the review request says so.
- For a control of security, the violation is put into the product: the
  check that guards the control is removed from the code, and the tests
  must fail. The checks of development sign-in, of the window of the
  signal and of the capability gate were each seen to fail this way
  ([validation record](./validation.md), Run 3), and so were the
  isolation of tenants (Run 4) and what the tools promise about the
  local server (Run 6).

## What is not proven yet

| Statement | Why not yet | Proven by |
|---|---|---|
| Behaviour on the real platform: latency, limits, cold starts | There is no hosted environment | The first staging environment (0.4.0) |
| Queue delivery, retries and dead letters | Ingestion is not built | 0.2.0, then staging |
| Upgrade of an existing database by a new migration | There is one migration | The second migration (0.2.0) |
| Use with a screen reader and with keyboard only, by a person | Needs a person and a plan | Pilot preparation (0.5.0) |
| The layout of a page: that it fits a narrow window and breaks no word | No gate lays a page out. It was measured by hand in one browser engine ([validation record](./validation.md), Run 5) | A gate in 0.2.0 (exit criterion 12 of the roadmap); until then a look before every release |
| That SQLite reads every statement of the reader's grammar as the grammar does | The design argues it and does not prove it | The tests with two tenants. When the grammar was designed, some six million statements that pass it were run on a database with rows of other tenants, and none returned one |
| That the reader of a statement's key keeps it to the tables of its plane | It does not: to the reader, a statement of the data plane that reads the memberships of its tenant is sound | Another test of the same file holds it |
| That a statement of the directory returns only what belongs to its user | The directory has no probe with two users, as the data plane has with two tenants. The tests of meaning state the memberships of each user of their fixture. The reader holds the key and the ties, not their meaning: a join of the memberships with themselves by the tenant reaches those of other members | A person at the review, until the second unit of [RFC 002](https://github.com/nabbisen/bevaring/blob/main/rfcs/accepted/002-changing-state-safely.md) is built. It was decided with its handoff, on 2026-12-30: the directory gets a proof by non-interference, as the data plane has, over every reading statement and every change |
| That the database refuses every short name of an organization that the domain refuses | It does not for a text with a zero byte: the functions for text of the database stop there, and what follows is not looked at. Three letters, a zero byte and anything after them are accepted. Found on 2026-12-30, while the second migration was designed; migration `0001` is released and is not edited | The domain refuses such a name, so no request can write one. Only a defect or the database's own console can. The tables of the second migration count bytes. A check on the bytes for the tables of `0001` needs a migration of its own and is not decided |
| That only the binder can reach the database | What JavaScript reflection takes from the environment has no name to search for. The entry point holds the environment, reads its settings so, and could reach the database so | The environment enters the product in one function of one file, read at every review of it |
| What the binder itself does with its database | No check looks at it | The binder is one short file, and the search for SQL text reads it too |
| That no statement outside the catalogue stands in the code | The search for SQL text does not see a statement that is put together from pieces, written with escapes or read from another file, nor a kind of statement that is not listed, such as `attach` | Only the catalogue can build a query, and only the binder reaches the database |
| An IPv6 address of a real machine with two colons, written without colons, or of six groups and the four numbers of an IPv4 address, in a committed file | The check reads runs of hexadecimal digits and colons with at least three colons: with two, an address cannot be told from a path or a slice | A person at the review |
| The contrast of a text on the background it really stands on | The check computes pairs of variables. A rule that sets only the text colour takes its background from an element around it, and no check here knows which | A person at the review of a change to the stylesheet. No gate is planned |
| That no property changes or sets a colour after it is set | The check refuses the properties it names, and another one passes it | A person at the review of a change to the stylesheet |
| Behaviour at a realistic volume of evidence | Needs agreed volumes ([DEC-09](../requirements/open-decisions.md)) | Before the pilot |
| That the tests would notice a changed line of product code (mutation testing) | Considered; costly to run | A decision of a later milestone |

## Evidence in a review request

A review request shows the output of the gates that were run, the tests
that were added, and, for every acceptance criterion of its handoff, the
test or the observation that proves it. See
[Process](../project/process.md).
