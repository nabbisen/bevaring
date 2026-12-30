# RFC 003 — The foundation after its first reading

**Status.** Accepted.
**Tracks.** Milestone 0.2.0 of the [roadmap](../../ROADMAP.md), scope
item 6.
Requirements [SEC-TEN-02 and SEC-TEN-09](../../docs/src/requirements/security.md)
(the tenant in every statement, and tests that would notice its absence),
[UX-A11Y-02](../../docs/src/requirements/functional.md) (contrast), and
the rule of the repository that nothing of a real machine is committed.
**Touches.** Three checks of the `policy` gate and their self-tests
(`tools/checks/contrast.py`, `hygiene.py`, `sql.py`), the tests that
read the statement catalogue and the way the Worker opens its database
(`bevaring-platform-cloudflare`, `bevaring-gateway`), one phrase of the
message catalogue and the account page (`bevaring-i18n`, `bevaring-ui`),
and the sentences of the documents that describe them.
**Approval.** The design: the architect, on 2026-12-30, after each rule
below was tried on the files of commit `708066c` and the design was
read four times by readers that did not write it
("[What was tried](#what-was-tried)"). The RFC moves no security
boundary and changes no behaviour of the product beyond one sentence of
one page. Its place in milestone 0.2.0: the project owner, who
confirmed scope item 6 on 2026-12-30.

## Summary

The development team read the foundation before building on it, as
[ADR 0002](../../docs/src/adr/0002-architect-builds-the-foundation.md)
asks. It found four checks that hold less than their own description
says, and one page that says the same thing twice. This RFC closes the
five. Each rule is one that refuses what it cannot read, each is shown
to fail on the defect it guards against, and what a check still does
not hold is written down in [one table](#what-is-not-held).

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

Reading the same code again for this design showed more of the same
kind, and they are closed with their neighbours:

- The test of the directory statements looks for the text
  `user_id = ?1` in the same way as row 1. A statement of the directory
  widened by `OR` would give one user the memberships of another.
- The pairs of the contrast check are a list kept by hand. Nothing ties
  it to the stylesheet: a rule that puts a text colour on a background
  could name a pair that was never computed.
- A variable of the stylesheet that is defined outside the two blocks
  of the colour schemes, or not written as `#rrggbb`, is not read by
  the check at all.
- Nothing asks that the `WHERE` of a statement is its own: a statement
  whose only `WHERE` stands inside an aggregate's `FILTER (…)` returns
  the rows of every tenant, and so does one whose key is the name of a
  result column and not a column of the table. The independent reading
  found both, and both were seen on a database.

## Scope

One unit, one handoff.

1. The tests that read the catalogue hold that the key of a statement,
   the tenant or the user, cannot be widened.
2. One file of the product names the database and asks for it, and the
   search for SQL text sees SQL in any case and over several lines.
3. The hygiene check knows IPv6 addresses.
4. The contrast check refuses every colour outside the variables,
   however it is written, and holds the pairs that the stylesheet
   itself states.
5. The account page says the sentence once.
6. The documents say what each check holds, and what it does not.

## Non-scope

- The other checks of the `policy` gate. They were read by the same
  reader, who reported nothing on them. That is no proof that they are
  complete.
- A program that parses all of SQL, of Rust or of CSS. The statements
  of the catalogue are few and written in one style, and the stylesheet
  is one file; the rules below read that style and refuse what leaves
  it. For the statements, the style is written out as a grammar.
- Rules for a statement with a subquery, an outer join or a table
  without a tenant, or for a statement that changes. RFC 002 brings
  some of them for the directory, with their rules. Until a statement
  needs one, the reader refuses it.
- A probe with two users for the statements of the directory, as the
  data plane has with two tenants. Whether one is needed is decided
  with the second unit of RFC 002, which adds statements there, from
  what this unit's planted defect shows.
- The contrast of a text on the background it really stands on, as a
  browser lays it out. No check of this repository knows the cascade;
  point 4 says what is held instead.
- A gate that lays the pages out: exit criterion 12 of the milestone,
  in an RFC of its own.
- Mutation testing of the checks themselves.

## Design

One principle runs through the five points: **a check refuses what it
cannot read.** A form that the check does not know is a finding, never
a pass. Where a list is needed, it is a list of what is allowed, so
that something new is refused until somebody decides about it. And a
feature that no file needs today gets no rule: it is refused until a
unit needs it and brings the rule.

None of these checks is a proof. Each reads one style of writing, and
[what it does not hold](#what-is-not-held) is part of the design.

### 1. A key that cannot be widened

Every statement of today reads, and has a **key**: for the data plane
the tenant, `tenant_id = ?1` on the first table; for the directory the
user, `user_id = ?1` on the first table. The tests hold today that the
key's text is somewhere in the statement.

From now on a test reads each statement with a **grammar**: the one
form that the statements of the catalogue have, written out in
seventeen lines. A text that is not a sentence of the grammar is
refused, whatever it is. The handoff holds the grammar; in words:

- **One shape.** `SELECT`, the result columns, `FROM`, the tables,
  `WHERE`, the condition, and then at most an order and a limit.
- **A result column** is a column of a table under its own name, or
  `COUNT(*)` under a name that no column has.
- **The tables** are one table, alone or with an alias, and then any
  number of `JOIN table AS alias ON condition`. Nothing else brings
  rows: no comma, no subquery, no second statement.
- **A condition** is tests joined by `AND`. A test compares two values,
  asks whether a value is null, asks whether a value is one of a list
  of texts, or is conditions joined by `OR` **inside parentheses**. A
  value is a column, a parameter or a text, and a text is one word in
  lower case.

Three rules follow the grammar:

- **Names.** Every table is a table of the schema, every column is a
  column of the table it is written for, and no alias is declared
  twice.
- **The key.** The first test of `WHERE` is the key of the first table
  equal to `?1`.
- **The tie.** The first test of every `ON` ties the joined table to
  the first table: the column of the same name on both sides, and the
  name is that of an identifier, one that ends in `_id`. In the data
  plane it is the tenant.

Why this holds the key: a test has one operator, and an `OR` stands
only inside parentheses, so the first test of a `WHERE` is a condition
of every row of the result; `JOIN` alone is an inner join, so the same
is true of the first test of its `ON`. The key and the tie name columns
of their tables. And only the tables after `FROM` and `JOIN` bring
rows. This is an argument and no proof: it rests on SQLite reading a
sentence of the grammar as the grammar does. The grammar says where
each piece ends and what a text may hold, so that there is one way to
read a statement.

The grammar is a list of what a statement may hold, and it holds what
the statements of today need and no more: no `UNION`, no `LEFT`, no
`NOT`, no function but `COUNT(*)`, no number, no double quote, no key
word in lower case. This design had three earlier forms that listed
what a statement may not hold, or what words it may hold without
saying where. Each reading of them found a statement that passed and
returned the rows of another tenant or user. A unit that needs a new
form adds it to the grammar, with the reason why the key still holds.
A statement that writes is not a sentence of this grammar; the unit
that brings the first one brings its form.

For the data plane that is the isolation of tenants, read from the
text. For the directory it is less: the rows are those of the user and
what is tied to them, and whether a user may see everything that is
tied to them is read by a person.

The test of the test: for each rule, statements that break it and are
refused **for that rule**, so that no example passes for a reason
beside the point. Every statement that is in the catalogue today passes
unchanged; if one does not, that is a finding to report and not a
statement to rewrite.

### 2. One way to the database

Two things hold that a statement outside the catalogue does not run.
The first is structure, and it carries the weight; the second is a net.

**The structure.** A query can be built only by the catalogue: that is
the type `Query`, and it holds today. What was open is the other side.
The entry point of the Worker asks the platform for the database and
hands it to the binder, so for one line a second file holds a database
that takes any text. That line moves into the binder:

- The binder gets the one constructor `D1::from_binding(env, name)`,
  which asks the environment for the database of that name. The
  constructor that takes a database is removed.
- The check then holds that **no product file but the binder mentions
  a way to the database of the platform**: the type `D1Database` and
  every name that begins with it, the word `d1` where it is not the
  binder's own module, the general function `get_binding`, and the
  macro `query!`. A mention counts in any form, also the
  function used as a value; the check of the capabilities works the
  same way.
- The check lists the ways *in*, and not the methods that take text,
  as the first draft of this RFC did: the pinned library has three such
  methods, on two types, and each new version may add one. The ways in
  are fewer and are read from the pinned version of the platform
  library. The upgrade recipe of the development guide says to read
  them again with a new version.

**The net.** The search for SQL text outside the catalogue:

- reads the text literals of a file, raw ones too, so that a statement
  written over several lines is one text, and ordinary code is none. A
  block comment in a product file is a finding: none has one, and the
  search does not learn to read what it can refuse;
- finds, in any case of the letters, the forms that need two key words:
  `select … from`, `insert into`, `delete from`, `update … set`,
  `replace into`, the words that create, alter or drop a table, an
  index, a view or a trigger, and `pragma`; with the words that SQLite
  allows between them, as in `insert or ignore into`. It keeps finding
  what it finds today, a key word in upper case alone;
- reads every product file but the catalogue. The files of the message
  catalogue get no exception: no sentence of today is taken for SQL.

### 3. IPv6 addresses

The hygiene check treats an IPv6 address as it treats an IPv4 address:
a candidate that the standard library accepts as an address is a
finding, unless it lies in the range for documentation
(`2001:db8::/32`) or is the loopback or the unspecified address.

The check reads every run of hexadecimal digits and colons with **at
least three colons**, and takes the largest parts of it that are
addresses, so that a word before the address or a port after it does
not hide it. With two colons, an address has the form `a::b`, and that
is also a path in Rust and a slice in Python; the check cannot tell
them apart. So an address with two colons is not found. The addresses
that are given to a machine have more groups; the ones with two colons
are a few well-known public services.

The check knows no address that ends in the four numbers of an IPv4
address: it judges what stands before the first dot. So the form that
carries an IPv4 address is a finding whatever it carries, and no file
of today has one.

The self-tests hold both sides: addresses that must be found, among
them one in brackets with a port, one after a word and a colon, and one
at the end of a sentence, and paths, times, hardware addresses and
versions that must not be.

### 4. Colours and the pairs

The stylesheet defines its colours once and uses them by name. The
check reads that style and refuses what leaves it:

- **The stylesheet is rules and `@media` blocks.** No other at-rule, no
  rule inside a rule, no backslash, no quote in a comment, and no
  comment sign and no line break in a text, no `url(` without quotes
  that holds what the check would read as a comment or a text, and
  nothing that does not end or match. An `@import` would bring a file that the
  check never reads, and the others are ways to make the check and a
  browser read two different stylesheets.
- **A variable is defined only in the two blocks of the colour
  schemes**, as a colour written `#rrggbb`, and those blocks hold
  nothing else but `color-scheme`. Each of the two is one rule: a
  second one would define a variable again, and the check would
  compute with the first. Every `var()` names one variable
  that both blocks define, and has no second value.
- **Outside those blocks no declaration names a colour of its own**: no
  `#`, no named colour of CSS, no word that begins with `-` but the one
  font name of today, and no function but those the stylesheet is known
  to use, which are `var` and `calc` today. A colour function is
  refused because it is not on that list, also one that CSS gets later.
- **A system colour stands only in the block for forced colours**,
  where the browser has replaced every colour and they are the right
  ones. Elsewhere its contrast against a variable is unknown.
- **The text colour is one variable, and so is the background**; a few
  key words that name no colour are allowed in their place, and
  nothing else is, in any block. A rule states each at most once. **A rule that sets both names a pair of the
  list.** The list of pairs is then no longer kept by hand alone: the
  stylesheet states which pairs it uses, where it can.
- **Nothing changes a colour after it is set**: the properties
  `opacity`, `filter`, `backdrop-filter`, `mix-blend-mode`,
  `background-blend-mode` and `all` are refused, and so are a property
  of one browser that the stylesheet does not have today and a property
  that is not written in lower case.

The stylesheet of today passes unchanged.

Every text colour of today keeps 4.5 to 1 on every background of today,
in both schemes; the lowest is 5.64 to 1. That was computed once for
this RFC and is not a rule, because the first unit of RFC 002 adds a
notice with the two reversed.

### 5. The account page

The item of the list keeps its first sentence, the rule. When tickets
of the organization are not linked, a second sentence gives the number
and does not repeat the rule:

| | English | Japanese |
|---|---|---|
| The rule, as today | A ticket that is not linked to an account is not counted for any account. | アカウントに紐付いていないチケットは、どのアカウントにも集計されません。 |
| The number, for one | In this organization, 1 support ticket is not linked to an account. | この組織では、1 件のサポートチケットがアカウントに紐付いていません。 |
| The number, for more | In this organization, 2 support tickets are not linked to an account. | この組織では、2 件のサポートチケットがアカウントに紐付いていません。 |

"In this organization" is there because the sentence stands on the page
of one account, and the number is not about that account.

The two sentences are joined by what the catalogue gives for the place
between two sentences, which the first unit of RFC 002 adds: a space in
English, nothing in Japanese. The notice above the account list keeps
its text: there the second sentence is the only place that states the
rule.

### What is not held

After this RFC, and written into the documents by its unit:

| Check | Does not hold | What holds instead |
|---|---|---|
| The reader of the catalogue | That SQLite reads every sentence of the grammar as the grammar does. The design argues it and does not prove it | The tests with two tenants; and the fourth reading, which ran some six million statements that pass the reader on a database with rows of other tenants and found none that returned one |
| The reader of the catalogue | That a statement names only tables of its plane | Another test of the same file, which stays |
| The reader of the catalogue | That a directory statement returns only what its user may see: it holds the key and the ties, not their meaning. A join of the memberships with themselves by the tenant reaches the memberships of the other members | The tests of meaning of the store, which state the memberships of each user of their fixture exactly; a person at the review |
| Who reaches the database | What JavaScript reflection can take from the environment. The entry point holds the environment, reads its settings that way already, and could reach the database so | The environment enters the product in one function of one file, read at every review of it |
| Who reaches the database | What the binder itself does with its database | The binder is one short file; the search for SQL text reads it too |
| The search for SQL text | A statement that is put together from pieces, written with escapes (`"select a\nfrom t"` is not found), or read from another file; a kind of statement that is not listed, such as `attach` | The structure of point 2 |
| The hygiene check | An IPv6 address with two colons; an address written without colons, as in a reverse lookup; an address of six groups and the four numbers of an IPv4 address | A person at the review |
| The contrast check | Whether a text stands on the background it is paired with. A rule that sets only the text colour takes its background from an element around it, and no check here knows the cascade | A person at the review of a change to the stylesheet |
| The contrast check | A property that changes or sets a colour and is not among those named | A person at the review |

### Alternatives that were considered

| Alternative | Why not |
|---|---|
| Fold each correction into the unit of RFC 002 that it is nearest to | A unit would then change the product and, in the same commit, the checks that judge it. A reviewer could not tell which change made a check pass |
| The architect repairs them | After 0.1.0 the architect designs and reviews ([ADR 0002](../../docs/src/adr/0002-architect-builds-the-foundation.md)); none of the five blocks the team |
| Leave them as stated limits | Three of the five grow with every unit of 0.2.0 |
| A list of what a statement must not hold | The first two forms of point 1. Two readings each found a statement that the list had not thought of: a `WHERE` inside a function, a comma after an `ON` |
| A list of the words and signs a statement may hold, and rules of shape over the text | The third form. A third reading found that a text can be the name of a result column, and that `IN` takes the name of a table. A list of words does not say where a word may stand; a grammar does |
| A parser for all of SQL in the test | One more dependency of the tests, and it would read forms that no statement has. The grammar reads the forms the catalogue has and refuses the rest, which is the point |
| Build every statement from parts, so that one function puts the key in | It would hold point 1 by construction. It also splits every statement into pieces that are harder to read at a review, for a rule that two kinds of test hold |
| Hold subqueries to the same rules, inside them | No statement of the data plane has one. The rules would be written for a case that does not exist; refusing it costs one line and loses nothing |
| List the methods of the database that take text, and allow them in the binder only | The first draft. The list follows the library: three methods on two types in the pinned version. A missed one is a pass, and nobody would see it |
| A lint that the compiler resolves (`disallowed_methods`) for the ways to the database | It knows the types, which a search for names does not. It needs the same list, and an exception in the binder, where the project allows none; and the other checks of this kind are searches for names |
| Compute every text colour on every background | It passes today, and it is the strongest rule. It forbids a light text on a dark band anywhere, which the notice of the environment is |
| A list of the colour functions to refuse | CSS adds colour functions. A list of what is allowed ages in the safe direction |
| A list of the properties the stylesheet may use | It would close the last row of the table above. Fifty-one names today, and every page that is added would change the list |
| An exception for the message catalogue in the search for SQL | A sentence such as "select a file from the list" would be taken for SQL. No sentence of today is. The exception would be written for a case that does not exist; the unit that brings such a sentence asks |

## What was tried

On 2026-12-30, on the files of commit `708066c`, with programs that are
not part of the repository. Each rule was written out as a small
program and run; this is what the handoff's examples come from. Then
readers that did not write the design read it and the handoff four
times, and each time tried to pass each rule with the defect it is
meant to stop. Every statement that it reported was run again by the
architect on a database before the design was changed. The rules above
are the ones after the fourth reading.

| Rule | On the files of today | On planted examples |
|---|---|---|
| 1 | All 7 statements of the data plane and both of the directory are sentences of the grammar and pass the three rules | 72 broken statements of the data plane and 11 of the directory, each refused for the first rule it breaks; 9 sound ones pass |
| 2, the structure | `D1Database` is named in the binder only. The word `d1` outside the binder's module stands in one other file, the entry point: the line that moves. `get_binding` and `query!` stand nowhere | — |
| 2, the net | The 42 product files outside the catalogue, 500 text literals, no block comment: nothing found. Run on the catalogue itself, it finds all 9 statements | 19 statements and one sentence found, among them lower case, mixed case, several lines, a raw literal and `insert or ignore`; 9 lines of ordinary code not found |
| 3 | No finding in the working tree, these documents among the files | 20 forms found, 20 not found, among them the three limits |
| 4 | 182 declarations: nothing found. 32 definitions of variables, all in the two blocks, all `#rrggbb`. 7 rules set both colours, all 7 pairs listed. 51 properties, one of them of one browser | 45 planted rules, each refused by the rule it is filed under; 6 sound ones pass |

**What the independent readings found.** Each of the first three forms
of point 1 let statements through that a database then showed to return
rows they must not (SQLite, the migration of 0.1.0, two tenants, two
users):

| Form | Statement | What it returned |
|---|---|---|
| First: the key first, no `OR` at the top | The only `WHERE` inside `FILTER (…)` of an aggregate | The accounts of both tenants |
| | `union select … from …` in lower case | The other tenant's accounts |
| | In the directory, a join whose `ON` ties nothing | A membership in every tenant |
| | The key as the name of a result column, on a table without that column | Every tenant |
| | An `OR` between two texts in double quotes that hold parentheses | The accounts of both tenants |
| Second: ten rules over the text | After an `ON`, a comma and one more table | The sources of both tenants |
| | `UNION VALUES (…)` after the condition | A row that is in no table |
| | In the directory, a tie of `status` to `status` | A membership in every tenant |
| Third: a list of words and signs, and rules of shape | The key as the name of a result column, the name written as a text | Every tenant |
| | `IN` and the name of a table | Whether a given row of another user exists |
| | In the directory, a chain of joins, each tied to the one before | The tenants of another member |

The fourth form refuses each of them: the three joins of the directory
for their tie, the others for not being a sentence of the grammar.

The readings also found ways to the database that the first form of
point 2 did not name (the function as a value, `get_binding` with the
macro, reflection), statements the net missed (`insert or ignore into`,
a raw literal with a quote inside, a statement after a block comment),
address forms the candidate rule missed (an address after a word and a
colon, or before a port), and colours the rules let pass (a declaration
inside a scheme block, `!important` beside a variable, `@import`, a
second block that defines a variable again, a text and a comment that
hide each other). Each is in the rules above or in the table of what is
not held.

**The fourth reading** was of the grammar alone, by a reader that had
seen none of the earlier ones. It wrote the reader from the handoff's
text, and ran on a database with rows of other tenants and users every
statement it could make that passes: about 1.7 million made from the
grammar and 4.7 million made by changing sound ones, of which about
four million ran without an error. None returned a row, a value or a
hint of another tenant or user. It found no leak. It found that the
first notes under the grammar did not say where a piece ends, so that
`ISNULL` and `ASname` could be read in two ways, that SQLite reads a
name after `ORDER BY` as a result first, and that a text could hold
any character. The grammar was tightened for each; a tightening lets
nothing more pass, and was tried on the same examples.

**What this does not show.** Three readings each found a leak, and one
found none. That nothing is left to find is not shown by a reading that
finds nothing; what speaks for the fourth form is that it is closed,
where the three before it were open. The tests with two tenants stay.

None of these runs is a test of the repository. They showed that the
rules can be held and that the files of that day pass them.

**As built.** Unit 003-01 built the five points in five commits, the
last `37dee8e`, and was approved on 2026-12-30. The rules above are
now tests of the statement catalogue and self-tests of the checks, and
each planted defect of the handoff was seen to fail what it names. The
team found one more way to make the check of the stylesheet and a
browser read two stylesheets, a `url(` without quotes that holds a
comment sign, and closed it; the sentence is in point 4.

## Security, privacy and tenancy

The threat model does not change. No flow of data is added, and no
behaviour: the Worker opens the same database under the same name, in
one file instead of two. Points 1 and 2 strengthen layer 3 of the
[tenancy design](../../docs/src/design/tenancy.md): after this RFC the
reading tests hold what the design says of them, and the tests with two
tenants stay the proof that they are not the only one. For the
directory there is no such second proof yet; the table of what is not
held says so.

## Accessibility and localization

One sentence of the account page changes, in both languages, and the
space between two Japanese sentences on that page goes. The Japanese
text is the architect's and is reviewed with the unit.

## Tests and evidence

| Level | Proves |
|---|---|
| The self-tests of the `policy` checks | For points 2, 3 and 4: every form that must be found is found, and every form that must not be is not. An existing self-test changes only where this RFC changes what it tests |
| The tests of the statement catalogue | Point 1, with a statement that breaks each rule and is refused for that rule |
| Page tests | The account page with no, one and two unlinked tickets, in both languages, with the words written out |
| The end-to-end gate | The Worker still opens its database: every page that reads it is read as before |
| Planted defects | Each, put back into the real files, one at a time: a widened statement in the catalogue, for each plane; lower-case SQL in a product file; a second file that mentions a way to the database; an IPv6 address in a document; one rule of the stylesheet broken for each of its six rules; the old sentence on the page. The check is seen to fail, and the file is restored |

## Rollout and compatibility

No migration, no configuration, no data. One sentence of one page
changes. The unit depends on the first unit of RFC 002 for the place
between two sentences, and it comes before the second unit of RFC 002,
which adds rules to the tests that read the catalogue.

Until the unit is built, the
[testing page](../../docs/src/design/testing.md) lists the gaps under
what is not proven yet.

## Open questions

None. Whether these corrections are part of milestone 0.2.0 was the
one question; the project owner confirmed it on 2026-12-30.
