# Handoff 003-01 — Checks that hold what they say

**RFC.** [RFC 003, The foundation after its first reading](../../accepted/003-the-foundation-after-its-first-reading.md).
**Unit.** `003-01`: the one unit of the RFC.
**Depends on.** Unit 002-01, for part 5 only: it uses what the
catalogue gives for the place between two sentences.

## Purpose

Four checks of the foundation say more than they hold, and one page
says a sentence twice. Your first reading found them. This unit closes
them, in five parts that do not depend on each other. After it, each
check refuses what it cannot read, each was seen to fail on the defect
it guards against, and the documents say what each one still does not
hold.

## Background

- **Read first**: the RFC, all of it. Its section "What was tried" says
  what the architect ran on the files before writing this, and what a
  reader who did not write the design then found, in four readings. Those
  programs are not in the repository and prove nothing about your
  code. Every example of parts 1 to 4 was run through their last form
  and behaved as it is listed.
- **None of these checks is a proof.** The RFC has a table of what each
  one does not hold. The documents you update say the same.
- **The principle of the unit**: a check refuses what it cannot read. A
  form that a check does not know is a finding, never a pass.
- **This unit changes checks**, which no unit of RFC 002 may. It changes
  three checks under `tools/checks/`, their self-tests and the tests
  that read the catalogue, in the way stated here. A rule below that refuses a file
  of today is a question to the architect, not a reason to loosen the
  rule or to change the file.
- **The five parts may be five commits**, in any order. Part 5 is the
  only one that needs unit 002-01.

What is there today, as read in the code at commit `708066c`, and
read again at `ccdefe2`, which is unit 002-01 on `main`. That unit
changed none of the rows for parts 1 to 3; for parts 4 and 5 see
there:

| Part | Where | What it does today |
|---|---|---|
| 1 | `crates/platform-cloudflare/src/sql/tests.rs` | `a_data_statement_restricts_every_table_by_the_tenant` asks that the statement *contains* `WHERE tenant_id = ?1` (with the alias of the first table, when there is one) and, for each joined table, `ON alias.tenant_id = first.tenant_id`. `a_directory_query_is_keyed_by_the_user` asks that it contains `user_id = ?1`. The helper `table_references` finds the tables by the words `FROM` and `JOIN` |
| 2 | `tools/checks/sql.py` | `SQL_TEXT` finds key words in upper case, line by line. One more line refuses `.prepare(` outside `BINDERS` |
| 2 | `crates/platform-cloudflare/src/d1.rs`, `crates/gateway/src/entry.rs` | The binder has `D1::new(database: D1Database)`. The entry point calls `env.d1(DATABASE_BINDING)` and hands the database to it; when that fails, the configuration cannot be used (`ConfigError::DatabaseMissing`) |
| 3 | `tools/checks/hygiene.py` | `IPV4` and `is_documentation_address`. The self-tests build every address that must be found from parts (`address(...)` in `selftest.py`), so that the file holds none |
| 4 | `tools/checks/contrast.py` | `variables` reads `--name: #rrggbb;` from the start of each of the two blocks. `TEXT_PAIRS` and `GRAPHIC_PAIRS` are computed. The last lines refuse `#` after the two blocks |
| 5 | `crates/ui/src/account_detail.rs`, `crates/i18n/src/` | The list under "What this signal does not tell you" renders `limit_unlinked`, a space, and the phrase `unlinked_tickets(count)`, which states the rule a second time. The account list uses the same phrase alone, as a notice |

## Requirements served

- [SEC-TEN-02, SEC-TEN-09](../../../docs/src/requirements/security.md):
  the tenant in every statement, and tests that would notice its
  absence.
- [UX-A11Y-02](../../../docs/src/requirements/functional.md): contrast.
- [UX-I18N-01, UX-I18N-05](../../../docs/src/requirements/functional.md):
  both languages, no layout in a text.
- Scope item 6 of milestone 0.2.0 in the
  [roadmap](../../../ROADMAP.md).

## Change scope

| Part | Where | What |
|---|---|---|
| 1 | `crates/platform-cloudflare/src/sql/tests.rs` | The reader of a statement's key, and its own tests. Tests only |
| 2 | `crates/platform-cloudflare/src/d1.rs`, `crates/gateway/src/entry.rs` | The one constructor of the binder; its one call |
| 2 | `tools/checks/sql.py`, `tools/checks/selftest.py` | Who may reach the database; the search for SQL text |
| 3 | `tools/checks/hygiene.py`, `tools/checks/selftest.py` | IPv6 addresses |
| 4 | `tools/checks/contrast.py`, `tools/checks/selftest.py` | Colours outside the variables; the pairs that the stylesheet states |
| 5 | `crates/i18n/src/catalogue.rs`, `en.rs`, `ja.rs` and their tests; `crates/ui/src/account_detail.rs`, `account_detail/tests.rs`; `crates/ui/src/test_support.rs` | One new phrase; the item of the list; its tests; the comparison of text nodes, if a page test cannot call it yet |
| All | Documents | See "Documentation updates" |

## Non-change scope

- **The statement catalogue**, `crates/platform-cloudflare/src/sql.rs`.
  No statement changes. Every statement of today passes the new reader
  as it is written.
- **The stylesheet**, `public/assets/app.css`. It passes the new check
  as it is on `main` when you start. See part 4 for the one thing that
  may need the list of pairs to grow.
- The phrase `unlinked_tickets` and the notice of the account list that
  uses it.
- The other checks of the `policy` gate, `tools/gate.py`, `.github/`.
- What the Worker does. Part 2 moves one call from one file to another;
  no answer of the Worker changes.

## Required implementation

### Part 1. A key that cannot be widened

One function in `sql/tests.rs`, the **reader**, judges the text of a
reading statement against a **key**, and says which rule it breaks. The
key is the column that restricts the first table to `?1`: `tenant_id`
for the data plane, `user_id` for the directory.

The reader does not look for what a statement must not hold. Three
forms of this design did, and each time a reading found a statement
that the list had not thought of. The reader knows the one form that
the statements of the catalogue have, as a grammar, and refuses every
text that is not a sentence of it.

**The grammar.** Words in quotes stand as they are written.
`[ … ]` may be left out, `{ … }` stands any number of times, also
none, and `|` separates choices.

```text
statement = "SELECT" column { "," column }
            "FROM" table [ "AS" alias ]
            { "JOIN" table "AS" alias "ON" condition }
            "WHERE" condition
            [ "ORDER" "BY" sort { "," sort } ]
            [ "LIMIT" parameter ]
column    = ( reference | "COUNT" "(" "*" ")" ) "AS" name
condition = test { "AND" test }
test      = value ( "=" | ">" ) value
          | value "IS" "NULL"
          | value "IN" "(" text { "," text } ")"
          | "(" condition { "OR" condition } ")"
sort      = reference [ "DESC" ]
value     = reference | parameter | text
reference = name | alias "." name
table     = name
alias     = name
```

- A `name` is a letter from `a` to `z`, followed by any number of
  these letters, the digits `0` to `9` and `_`.
- A `parameter` is `?` and a number of these digits that does not
  begin with `0`.
- A `text` is `'`, then one or more of the letters `a` to `z`, the
  digits and `_`, then `'`. The texts of today are three such words.
- A key word, a name and a parameter end where the next character is
  not a letter, a digit or `_`: `ASname` and `ISNULL` are no pieces of
  the grammar, in either case of their letters.
- Any number of spaces may stand between two pieces, before the first
  and after the last. A space means nothing else, and no other white
  space is part of a statement.

The reader looks in this order, and names the first rule that is
broken:

| | Rule | A statement is refused when |
|---|---|---|
| 1 | Grammar | it is not a sentence of the grammar |
| 2 | Names | a `table` is not a table that the migrations create; an alias is declared twice; a statement with a join has a first table without an alias; a `reference` with an alias names an alias that the statement does not declare, or a column that its table does not have; a `reference` without an alias stands in a statement whose table has an alias, or names a column that the table does not have; the name of a `column` that is a `reference` is not the name of that column; or the name of a `COUNT(*)` is a column of a table of the statement |
| 3 | Key | the first `test` of `WHERE` is not the key of the first table, `=`, `?1`, in that order |
| 4 | Tie | the first `test` of an `ON` is not `joined.column = first.column`: the alias of the table that this `JOIN` adds on the left, the alias of the first table on the right, the same column on both sides, and its name ends in `_id`. In the data plane the column is `tenant_id` |

- The names of the schema are read from a database with every
  migration applied, as the tests of the schema read them.
- Rule 2 means that a statement either has one table without an alias
  and writes its columns bare, or gives every table an alias and
  writes every column with one. It also means that a result has the
  name of its column, so that a name in the statement never stands for
  two things: SQLite reads a name after `ORDER BY` as a result first.
- Rule 4 means that a table without a tenant cannot be joined in the
  data plane, and that a table is tied to the first table and not to
  another joined one. No statement needs either.
- **Why this holds the key.** It is an argument and no proof, and it
  rests on SQLite reading a sentence of the grammar as the grammar
  does. A test has one operator, and `AND` binds more tightly than
  `OR`, which stands only inside parentheses: so the first test of a
  `WHERE` is a condition of every row of the result. `JOIN` alone is
  an inner join, so the same is true of the first test of its `ON`. By
  rule 2 the key and the tie name columns of their tables, and in
  `WHERE` and `ON` SQLite reads a name as a column before anything
  else. And only the tables after `FROM` and `JOIN` bring rows; a
  `COUNT(*)` adds the one row of its number. For the directory the
  argument reaches one tie from the rows of the user and no further;
  what that lets a statement see is in the RFC's table of what is not
  held.
- The grammar holds what the statements of today need and no more. It
  has no `UNION`, no `LEFT`, no `NOT`, no function but `COUNT(*)`, no
  subquery, no number, no double quote and no key word in lower case.
  A unit that needs a form adds it to the grammar, in its handoff,
  with the reason why the key still holds. **This unit adds none**: if
  a statement of `main` is not a sentence of the grammar when you
  start, that is a question to the architect.
- A statement that writes is not a sentence of this grammar. The
  catalogue has none today.
- Write the grammar above the reader, as a comment, in the form it has
  here. The reader is the grammar read from left to right, one
  function for each line of it; it needs no library.
- The two existing tests named above are replaced by tests that run the
  reader over every statement of the catalogue, each plane with its
  key. The count `checked >= 7` and the assertion on the parameters of
  a directory query stay. The other tests of the file stay as they
  are. One of them holds what the reader does not:
  `a_statement_names_only_tables_of_its_plane`. To the reader, a
  statement of the data plane that reads the memberships of its tenant
  is sound.

These statements are refused, each **for the rule named**, which is the
first in the order above that it breaks. A test states the rule with
the statement:

```text
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND "(" = 'x' OR 'x' = ")"
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 or name = ?2
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 and name = ?2
Grammar  SELECT display_name AS name FROM source WHERE tenant_id = ?1 AND kind IS NULL union select name from account
Grammar  SELECT display_name AS name FROM source WHERE tenant_id = ?1 UNION SELECT name AS name FROM account
Grammar  SELECT display_name AS name FROM source WHERE tenant_id = ?1 AND kind IS NULL UNION VALUES ('x')
Grammar  SELECT (SELECT name FROM account) AS name FROM source WHERE tenant_id = ?1
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND name IN (SELECT name FROM account)
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND (?2, ?3) IN tenant_space
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND (?2, ?3) IN 'tenant_space'
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = 'it''s'
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = 'this OR that'
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = ''
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND owner_user_id ISNULL
Grammar  SELECT name ASname FROM account WHERE tenant_id = ?1
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 ORDERBY name
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1x
Names    SELECT name AS account_id, account_id AS name FROM account WHERE tenant_id = ?1 ORDER BY account_id DESC
Names    SELECT COUNT(*) AS name FROM account WHERE tenant_id = ?1
Names    SELECT name AS name FROM account AS x WHERE x.tenant_id = ?1
Grammar  SELECT name AS name, COUNT(*) FILTER (WHERE tenant_id = ?1 AND (?2 IS NULL OR owner_user_id = ?2)) OVER () AS n FROM account
Grammar  SELECT COUNT(*) AS n FROM account AS a JOIN source AS s ON (s.tenant_id = a.tenant_id WHERE a.tenant_id = ?1)
Grammar  SELECT name AS name FROM account
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 IS NOT NULL AND name = ?2
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 IS NULL AND name = ?2
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 = ?2
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 IN ('x')
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 || '' AND name = ?2
Grammar  SELECT name AS name FROM account WHERE NOT tenant_id = ?1
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 OR name = ?2
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 OR (?2 IS NULL)
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = ?2 OR name = ?3
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = '(' OR name = ')'
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 AND (name = ?2
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 OR 1 = 1
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?01
Grammar  SELECT name AS name, ?1 AS tenant_id FROM account WHERE tenant_id = ?1
Grammar  SELECT name AS name, ?1 tenant_id FROM account WHERE tenant_id = ?1
Grammar  SELECT name AS name, ?1 'tenant_id' FROM account WHERE tenant_id = ?1
Grammar  SELECT name AS name, ?1 AS 'tenant_id' FROM account WHERE tenant_id = ?1
Grammar  SELECT name AS name, ?1 AS TENANT_ID FROM account WHERE tenant_id = ?1
Grammar  SELECT * FROM account WHERE tenant_id = ?1
Grammar  SELECT max(name) AS max FROM account WHERE tenant_id = ?1
Grammar  SELECT k.subject AS subject FROM support_ticket AS k LEFT JOIN account AS a ON a.tenant_id = k.tenant_id WHERE k.tenant_id = ?1
Grammar  SELECT k.subject AS subject, a.name AS left FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id left JOIN source AS s ON s.tenant_id = k.tenant_id WHERE k.tenant_id = ?1
Grammar  SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id CROSS JOIN source AS s ON s.tenant_id = k.tenant_id WHERE k.tenant_id = ?1
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 GROUP BY name HAVING name = ?2 OR name = ?3
Grammar  SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a WHERE k.tenant_id = ?1
Grammar  SELECT name AS name FROM account, source WHERE tenant_id = ?1
Grammar  SELECT s.display_name AS name FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id AND a.account_id = k.account_id, source AS s WHERE k.tenant_id = ?1
Grammar  SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id OR a.account_id = k.account_id WHERE k.tenant_id = ?1
Grammar  SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id AND a.account_id = k.account_id OR a.name IS NULL WHERE k.tenant_id = ?1
Grammar  SELECT name AS name FROM account WHERE tenant_id = ?1 ORDER BY name LIMIT ?2 offset ?3
Names    SELECT name AS name FROM plan WHERE tenant_id = ?1
Names    SELECT name AS name FROM sqlite_schema WHERE tenant_id = ?1
Names    SELECT kind AS kind FROM source_kind WHERE tenant_id = ?1
Names    SELECT subject AS subject FROM support_ticket JOIN account AS a ON a.tenant_id = support_ticket.tenant_id WHERE tenant_id = ?1
Names    SELECT subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id WHERE k.tenant_id = ?1
Names    SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id JOIN source AS a ON a.tenant_id = k.tenant_id WHERE k.tenant_id = ?1
Names    SELECT account.name AS name FROM account WHERE tenant_id = ?1
Names    SELECT k.name AS name FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id WHERE k.tenant_id = ?1
Key      SELECT name AS name FROM account WHERE name = ?2 AND tenant_id = ?1
Key      SELECT name AS name FROM account WHERE (tenant_id = ?1 OR name = ?2) AND name = ?2
Key      SELECT name AS name FROM account WHERE tenant_id = ?2
Key      SELECT name AS name FROM account WHERE ?1 = tenant_id
Key      SELECT name AS name FROM account WHERE tenant_id > ?1
Key      SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id WHERE a.tenant_id = ?1
Tie      SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON (a.tenant_id = k.tenant_id OR a.name IS NULL) AND a.account_id = k.account_id WHERE k.tenant_id = ?1
Tie      SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.account_id = k.account_id AND a.tenant_id = k.tenant_id WHERE k.tenant_id = ?1
Tie      SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = a.tenant_id WHERE k.tenant_id = ?1
Tie      SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id JOIN source AS s ON s.tenant_id = a.tenant_id WHERE k.tenant_id = ?1
```

For the directory, with the key `user_id`:

```text
Grammar  SELECT slug AS slug, ?1 AS user_id FROM tenant WHERE user_id = ?1
Grammar  SELECT slug AS slug, ?1 'user_id' FROM tenant WHERE user_id = ?1
Grammar  SELECT t.slug AS slug FROM membership AS m JOIN tenant AS t ON t.tenant_id = m.tenant_id AND t.slug IS NULL, app_user AS u WHERE m.user_id = ?1
Grammar  SELECT display_name AS display_name FROM app_user WHERE user_id = ?1 OR status = 'active'
Grammar  SELECT t.slug AS slug FROM membership AS m JOIN tenant AS t ON t.tenant_id = m.tenant_id OR t.slug IS NULL WHERE m.user_id = ?1
Grammar  SELECT display_name AS display_name FROM app_user WHERE user_id = ?1 AND (?2, ?3) IN membership
Names    SELECT slug AS slug FROM tenant WHERE user_id = ?1
Key      SELECT u.display_name AS display_name FROM membership AS m JOIN app_user AS u ON u.user_id = m.user_id WHERE u.user_id = ?1
Tie      SELECT t.slug AS slug FROM membership AS m JOIN tenant AS t ON t.status = 'active' WHERE m.user_id = ?1 AND m.status = 'active'
Tie      SELECT t.slug AS slug FROM membership AS m JOIN tenant AS t ON t.status = m.status WHERE m.user_id = ?1 AND m.status = 'active'
Tie      SELECT t.slug AS slug FROM membership AS m JOIN membership AS x ON x.tenant_id = m.tenant_id JOIN membership AS y ON y.user_id = x.user_id JOIN tenant AS t ON t.tenant_id = y.tenant_id WHERE m.user_id = ?1
```

These pass, with the key `tenant_id`:

```text
SELECT name AS name FROM account WHERE tenant_id = ?1
SELECT x.name AS name FROM account AS x WHERE x.tenant_id = ?1
SELECT name AS name FROM account WHERE tenant_id = ?1 ORDER BY name DESC, account_id LIMIT ?2
SELECT name AS name FROM account WHERE tenant_id = ?1 AND (?2 IS NULL OR owner_user_id = ?2) AND name IN ('or', 'x')
SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = 'this_or_that'
SELECT name AS name FROM account WHERE tenant_id = ?1 AND (name = ?2 OR (name = ?3 AND account_id = ?4))
SELECT COUNT(*) AS n FROM support_ticket WHERE tenant_id = ?1 AND account_id IS NULL
SELECT tenant_id AS tenant_id, name AS name FROM account WHERE tenant_id = ?1
SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id AND a.account_id = k.account_id JOIN source AS s ON s.tenant_id = k.tenant_id AND s.source_id = k.source_id WHERE k.tenant_id = ?1 AND (?2 IS NULL OR a.owner_user_id = ?2)
```

Statements of these forms were run on a database with two tenants and
two users, and returned rows of another tenant or user, or a row that
is in no table: the `union` in lower case; `UNION VALUES`; the `WHERE`
inside `FILTER`; the comma and one more table after an `ON`; a result
column named like the key, also when the name is written as a text;
an `OR` between texts in double quotes; a tie of the directory to a
text or by `status`; and the chain of joins of the last example of the
directory. `IN` with the name of a table told whether a row of another
user exists. They are the reason why the grammar is closed. Do not add
a form to it because it looks harmless.

### Part 2. One way to the database

**2.1 The constructor.** In `d1.rs`, `D1::new` is replaced by the one
constructor of the type:

```rust
/// The D1 database that the environment binds under `name`.
///
/// This is the only place of the product that asks the platform for a
/// database, and this file is the only one that names its type. The
/// `policy` gate holds both.
///
/// # Errors
///
/// The error of the platform, when the environment binds no D1
/// database under that name.
pub fn from_binding(env: &Env, name: &str) -> worker::Result<Self>
```

`entry.rs` calls it where it calls `env.d1` today. A failure is still
`ConfigError::DatabaseMissing`, and nothing else about the request
changes. No constructor that takes a database remains, and the binder
hands its database to nobody: no public item of `d1.rs` returns it or
a reference to it.

**2.2 Who may reach the database.** In `sql.py`, the line about
`.prepare(` is replaced. A product file that is not a binder is a
finding when it holds, outside comments, **any mention** of a way to
the database. A comment at the end of a line is a comment too:

| Mention | Found | Not found |
|---|---|---|
| A name that begins with `D1Database` | `D1Database`, `D1DatabaseSession`, `worker::D1Database` | `D1`, `D1Store` |
| The word `d1`, unless it is the binder's own module: `bevaring_platform_cloudflare::d1::`, `crate::d1::` or `mod d1;` | `env.d1(NAME)`, `Env::d1(&env, NAME)`, `let open = Env::d1;`, `context.d1(NAME)`, `use worker::d1::D1Result;` | `use bevaring_platform_cloudflare::d1::{D1, D1Store};`, `crate::d1::D1`, `pub mod d1;` |
| The word `get_binding` | `env.get_binding(NAME)`, `env.get_binding::<T>(NAME)` | |
| The macro `query!` | `worker::query!(&db, "…")`, `query!(db, "…")` | `the query!` in a comment |

Test code is skipped, as today. The message says what is asked: only
the binder mentions a way to the database of the platform. In the
pinned version of the platform library these are the ways that have a
name: two functions named `d1`, the general `get_binding`, and the
macro, which gives a value its type without naming it. What JavaScript
reflection can take from the environment has no name to look for; the
RFC states it as a limit.

**2.3 The search for SQL text.** `SQL_TEXT` stays, as it is and where
it is. A second search is added, for every product file but the
catalogue:

- it reads the **text literals** of the file, each as one text, with
  the breaks of lines and the continuation `\` folded into one space.
  A raw literal, `r"…"` with any number of `#` around the quotes, is
  one text with the quotes inside it. A character literal and a
  lifetime open no text. A comment runs from `//` to the end of its
  line, also after code, and nothing in it is read;
- **a block comment, `/*` outside a literal and outside a comment, is
  a finding.** No product file has one, and the reader does not learn
  to read what it can refuse;
- in a literal it finds, in any case of the letters: `select … from`;
  `insert into` and `insert or <word> into`; `replace into`;
  `delete from`; `update <table> set`, also with `or <word>` before the
  table and `as <word>` after it, where `<table>` is anything without a
  space; `create`, `alter` or `drop` followed by `table`, `index`,
  `view` or `trigger` (with `unique`, `temp`, `temporary` or `virtual`
  between); and `pragma` followed by a word.

A finding says which of the two searches made it.

Found, each as the content of a Rust file:

```text
let q = "select name from account";
const S: &str = "select a AS a \
   from account \
   where tenant_id = ?1";
"Insert Into account (name) VALUES (?1)"
"insert or ignore into account (name) values (?1)"
"delete
 from account"
"update account
 set name = ?1"
"update or replace account set name = ?1"
"update main.account set name = ?1"
"update account as a set name = ?1"
"create unique index i on t (a)"
"drop trigger t"
"pragma foreign_keys = on"
let c = '"'; let q = "select a from t";
let c = '\"'; let q = "select a from t";
r#"select "name" from account"#
r"select a from t"
fn f(x: &'static str, y: Formatter<'_>) { let q = "select a from t"; }
let a = "x // y"; let q = "select a from t";
let a = 1; // it's "quoted
let q = "select a from t";
```

and the sentence `"Select a file from the list."`: no file gets an
exception. If a sentence of the product is found one day, that is a
question to the architect.

Not found:

```text
let selected = select(&html);
fn update(&mut self) {}
const DELETE: &str = "delete";
self.update(); self.set(1);
let chosen = select(&html); let from = 1;
let a = select(&html, "a"); let b = String::from("x");
"could not update the account"
"selected from"
// "select a from t"
```

### Part 3. IPv6 addresses

In `hygiene.py`, beside the search for IPv4 addresses:

- the check reads every **run** of hexadecimal digits, in either case,
  and colons that holds at least three colons;
- a **part** of a run is the run without some of its groups at the
  start, at the end, or both; a group ends at a single colon. The
  check takes every part that `ipaddress.IPv6Address` accepts, that
  holds at least three colons, and that no larger such part contains.
  So a word before the address, a port after it or a colon that ends
  a phrase does not hide it;
- each such address is a finding, with the message of an IPv4 address,
  unless it lies in `2001:db8::/32`, or is `::1` or `::` in any
  spelling.

The check knows no address that ends in the four numbers of an IPv4
address. A dot is not part of a run, so such an address is judged by
what stands before its first dot.

The self-tests build every address that must be found from parts, as
they do for IPv4. Below, `G` stands for three groups of a unique local
address that you make up, and `D` for a documentation address of your
choice.

| Must be found | Must not be found |
|---|---|
| `G:1:2:3:4:5` and `G::1` | `D` in the short and in the full form, and the loopback written as eight groups |
| `G::1` written in upper case | `std::fmt::Display`, `core::net::Ipv6Addr::LOCALHOST`, `crate::d1::D1`, `a::b`, `a::b::c`, `face::bad::add` |
| A link-local address with four groups after `fe80::` | `12:30:45`, `1:2:3:4`, `2026-12-30T03:59:52Z` |
| `[G::1]:443` and `G::1.443` | A hardware address of six groups. The other check finds it; this one must not |
| `G::1.` and `G::1...`, at the end of a sentence | `items[1::2]`, `items[::2]` |
| `G::1: the router`, `inet6:G::1`, `inet6:G:1:2:3:4:5`, `iface:G:1:2:3:4:5` | `D` in brackets with a port |
| `G:1:2:3:4:5:eth0`, `G::1%eth0` and `addr=G::1,` | `src: D`, with the space |
| `::ffff:` before the four numbers of an IPv4 address, also of the loopback: the check knows no such form | |
| `D` directly after `inet6:`, without a space: the word ends in a digit, and the check cannot tell where the address begins | |
| A documentation address of eight groups with a ninth group after it: one of its two parts of eight groups is not in the range | |

**The limits are tested too.** Three forms are not found: an address
with two colons, such as a link-local address of one group; an address
written without colons, as a name for a reverse lookup is; and an
address of six groups and the four numbers of an IPv4 address, without
`::`. One self-test says so for each, with a comment that this is a
limit the RFC states, so that nobody reads more into the check.

### Part 4. Colours and the pairs

In `contrast.py`, the last lines are replaced by these rules. A
declaration is `property: value` inside a rule. The check reads the
stylesheet once from its start to its end: a comment runs from `/*` to
the next `*/`, a text from a quote to the next quote of the same kind,
and neither is read for declarations.

**The two blocks** are the one rule `:root` at the top level and the
one rule `:root` directly inside `@media (prefers-color-scheme: dark)`.
The selector is exactly `:root`.

| | Rule | Refused |
|---|---|---|
| 1 | **The form of the stylesheet.** It holds rules and `@media` blocks that hold rules | Any other at-rule; a rule inside a rule; an `@media` inside anything; a backslash anywhere, also between quotes; a quote inside a comment; `/*`, `*/` or a line break between quotes |
| 2 | **Where variables are defined.** Only in the two blocks, as `--name: #rrggbb`. The two blocks hold nothing else but `color-scheme` | A second rule `:root` in either place; a variable in any other rule; a variable with another value; any other declaration in the two blocks; a `var()` that does not hold exactly one name that both blocks define |
| 3 | **No colour of its own.** Outside the two blocks, in the value of a declaration | A `#`; a function other than `var` and `calc`; a word that is a named colour of CSS, in any case; a word that begins with `-`, other than `-apple-system` |
| 4 | **System colours.** In the value of a declaration, in any case | A word that is a system colour, outside a block whose condition is exactly `(forced-colors: active)` |
| 5 | **The text colour and the background.** The value of `color` is exactly `var(--name)` or `inherit`. The value of `background` and of `background-color` is exactly `var(--name)`, `transparent`, `none` or `inherit`. A rule declares `color` at most once, and a background at most once | Any other value, also a variable with something beside it, and also a system colour in the block for forced colours; a second declaration of either in one rule; and a rule that declares `color` and a background, each as a variable, whose pair is not in `TEXT_PAIRS` |
| 6 | **Nothing changes a colour afterwards.** | A property that is not written in lower case; the properties `opacity`, `filter`, `backdrop-filter`, `mix-blend-mode`, `background-blend-mode` and `all`; a property that begins with `-`, other than `-webkit-text-size-adjust` |

- **Added after the review, on 2026-12-30.** Rule 1 also refuses what
  the check cannot read as a browser does, and the team found the first
  of these: a `url(` without quotes that holds `/*`, a quote, a
  bracket, a brace, a `;` or a line break, because a browser reads such
  a `url(` in one piece and the check would open a comment in it; a
  bracket or a brace that matches nothing; a comment or a text that
  does not end; a declaration without a colon; and text or a `;`
  outside a rule.
- A word is a run of letters and `-` that holds a letter and that no
  letter, digit, `-` or `_` touches. The `-` of `calc(100% - 2rem)` is
  no word. The property `background` is not the system colour
  `Background`: rules 3 and 4 read values only.
- The named colours are the 148 of CSS Color Level 4. The system
  colours are its 19 and its 23 deprecated ones. The two lists are
  data: write them out in the check, in lower case and in the order of
  the alphabet, and let a self-test hold that each is sorted, without a
  double, and 148 and 42 long.
- Rules 3 to 6 read the declarations outside the two blocks, and rule 3
  does not read what stands inside `var()`: that is rule 2's.
- `variables()` reads the first rule `:root` of each place. Rule 2 is
  what makes that the only one.
- An example below is filed under the first rule, in the order 1 to 6,
  that refuses it.

**Rule 5 refuses one rule of the stylesheet of `main`, and that is
expected.** Unit 002-01 added the notice of the environment: the rule
`.environment` declares the text `--bg` on the background `--fg`, and
the pair `("bg", "fg")` is not in the list. Add it to `TEXT_PAIRS`: it
has the ratio of its reverse, which is there. Read at `ccdefe2`, that
is the only thing in the stylesheet that the six rules refuse. Any
other refusal of the stylesheet of `main`, by any rule, is a question
to the architect.

Refused, each as the only addition to a stylesheet that is otherwise
the two blocks of today. `\n` stands for a line break:

```text
1   @import "other.css";
1   @supports (color: red) { .x { margin: 0; } }
1   .x { margin: 0; & .y { margin: 0; } }
1   .x { border-color: r\65 d; }
1   .x::before { content: "\""; }
1   .x::before { content: "/*"; } .y { border-color: red; } .z::before { content: "*/"; }
1   /* it's */ .y { border-color: red; } /* it's */
2   .x { --mine: #777777; }
1   .x::before { content: "a\n; } .y { border-color: red; } .z::before { content: "b"; } .w::before { content: "c\n; }
2   :root { --fg: #000000; }
2   @media (prefers-color-scheme: dark) { :root { --fg: #ffffff; } }
2   :root { --fg: black; }
2   :root { color: var(--fg); }
2   .x { border-color: var(--missing); }
2   .x { border-color: var(--fg, red); }
2   .x { border-color: var( --fg ); }
3   .x { border-color: red; }
3   .x { border-color: White; }
3   .x { border-color: #777; }
3   .x { border-color: rgb(0 0 0); }
3   .x { border: 1px solid rgba(0,0,0,.5); }
3   .x { outline-color: hsl(0 0% 50%); }
3   .x { border-color: oklch(0.5 0.1 20); }
3   .x { border-color: color-mix(in srgb, var(--fg), var(--bg)); }
3   .x { border-color: light-dark(var(--fg), var(--bg)); }
3   .x { background-image: linear-gradient(var(--bg), var(--fg)); }
3   .x { background-image: url(x.png); }
3   .x { box-shadow: 0 0 2px black; }
3   .x { border-color: -webkit-link; }
3   .x { border-color: -apple-system-red; }
4   .x { border-color: GrayText; }
4   .x { border-color: WindowText; }
5   .x { color: var(--muted) !important; }
5   .x { background: var(--raised-bg) none; }
5   .x { background-color: unset; }
5   .x { color: transparent; }
5   .x { color: var(--fg); background: currentColor; }
5   .x { color: var(--stale-fg); background: var(--stale-bg); background-color: var(--raised-bg); }
5   .x { color: var(--muted); background: var(--raised-bg); }
6   .x { Color: var(--muted); }
6   .x { opacity: 0.3; }
6   .x { mix-blend-mode: difference; }
6   .x { filter: none; }
6   .x { all: initial; }
6   .x { -webkit-text-fill-color: var(--muted); }
```

Passes:

```text
.x { color: var(--fg); border: 1px solid currentColor; background: transparent; }
.x { color: var(--stale-fg); background: var(--stale-bg); }
.x { width: calc(100% - 2rem); margin: -0.5rem; white-space: nowrap; font-family: -apple-system, system-ui, sans-serif; }
.x::before { content: "red #fff rgb("; }
@media (forced-colors: active) { .x { border-color: CanvasText; } }
@media print { .x { background: none; color: inherit; } }
```

### Part 5. The account page

**5.1 The phrase.** The trait `Phrases` gets one method, implemented
for both languages:

```rust
/// How many support tickets of the organization are linked to no
/// account, as the sentence that follows the rule `limit_unlinked`.
/// It does not state the rule again.
fn limit_unlinked_number(&self, count: u32) -> String;
```

with exactly these words:

| Count | English | Japanese |
|---|---|---|
| 1 | `In this organization, 1 support ticket is not linked to an account.` | `この組織では、1 件のサポートチケットがアカウントに紐付いていません。` |
| Every other count, here 2 | `In this organization, 2 support tickets are not linked to an account.` | `この組織では、2 件のサポートチケットがアカウントに紐付いていません。` |

In Japanese a space stands between the number and `件`, as in the
phrase `unlinked_tickets` of today, and none before the number.

**5.2 The item.** In the list under "What this signal does not tell
you", the second item is:

- with no unlinked ticket: `limit_unlinked`, and nothing after it, not
  a space either;
- with one or more: `limit_unlinked`, then what `between_sentences`
  gives, then `limit_unlinked_number(count)`. Nothing else stands
  between them.

**What `between_sentences` gives and the phrase are one text in the
view**, joined before they are handed to it, as `render` does for the
notice of the environment. The view layer writes an empty text as a
space, so the join as a child of its own would put a space into the
Japanese item. Unit 002-01 found this. The page test compares the
item with `joined_text` of `test_support.rs`, which that unit added:
the text nodes joined with nothing, and the words written out.

The page calls `unlinked_tickets` no longer. The account list does, as
before.

## Module boundaries and constraints

- `bevaring-i18n` owns the words; `bevaring-ui` owns the markup.
- `bevaring-platform-cloudflare` owns the database. After part 2 the
  gateway names the binding and nothing more.
- No new dependency, in Rust or in the tools. The checks use the
  standard library of Python, as today.
- No lint exception. If a lint refuses the constructor of part 2 as
  written, stop and ask.
- The size budget of the module holds (`python3 -B tools/gate.py wasm`).

## Tests

| Part | Level | Test | Proves |
|---|---|---|---|
| 1 | `bevaring-platform-cloudflare`, `sql/tests.rs` | The reader over every statement of the catalogue, each plane with its key; every example above, with its rule | The catalogue of today passes; each rule refuses what it names |
| 2 | Self-tests of the `policy` checks | Every cell of the table of 2.2, found and not found; a binder that holds all of them and has no finding. The examples of 2.3, found and not found; a block comment | Only the binder mentions a way to the database; the search finds statements and leaves code alone |
| 2 | `wasm` and `e2e` gates | As they are | The Worker builds and still opens its database: every page that reads it is read as before |
| 3 | Self-tests | The table of part 3, and the three limits | Both sides, and what is not held |
| 4 | Self-tests | Every example of part 4, refused by the rule it is filed under; the two lists; the stylesheet of `main` has no finding | Each rule refuses what it names and the stylesheet passes |
| 5 | `bevaring-i18n` | The phrase for 0, 1, 2 and 11, in both languages, with the words written out | The words, and that only one is singular |
| 5 | `bevaring-ui`, `account_detail/tests.rs` | The second item of the list with 0, 1 and 2 unlinked tickets, in both languages, **as its text nodes joined with nothing**, with the words written out. Use the comparison that unit 002-01 made for the notice; if a page test cannot call it, make it callable in `test_support.rs` | One rule, at most one number, one space in English and none in Japanese, none at the end |
| All | Planted defects | See below | Each check fails on the defect it guards against |

**Planted defects.** Each is put into the real file, alone; the gate or
test is run and seen to fail; the file is restored, and its checksum
before and after is recorded. None is ever committed.

| | Planted | Must fail |
|---|---|---|
| a | In the catalogue, `account_list`: `WHERE tenant_id = ?1 OR (?2 IS NULL OR owner_user_id = ?2)` | The reader. Record which other tests fail as well |
| b | In the catalogue, `user_active`: `WHERE user_id = ?1 OR status = 'active'`. Then, alone, `memberships_active` with the tie of its join replaced by `t.status = 'active'` | The reader, each time. Record whether any other test fails, and say so plainly if none does: the directory has no probe with two users, and the architect decides from your answer whether unit 002-02 brings one |
| c | In a product file of the gateway: a constant that holds a statement in lower case, over three lines | `policy` |
| d | After 2.1, in `entry.rs`: a call of `env.d1(…)`. Then, alone: `use worker::D1Database;` in another file of the gateway. Then, alone: `let open = Env::d1;` in `entry.rs` | `policy`, each time |
| e | In a page of `docs/src/`: an IPv6 address of the unique local range, made up for this | `policy` |
| f | In the stylesheet, one for each of the six rules, one at a time: `@import "other.css";`; `--mine: #777777` inside a rule; `border-color: rgb(0 0 0)`; `border-color: GrayText` outside the block for forced colours; a rule with `color: var(--muted)` and `background: var(--raised-bg)`; `opacity: 0.5` | `policy`, each time |
| g | In `account_detail.rs`: the old phrase `unlinked_tickets` in the place of the new one | The page test of part 5 |

## Documentation updates

- `docs/src/design/tenancy.md`, "Layer 3": what the tests that read the
  catalogue hold now, for both planes, in the words of the rules; that
  one file reaches the database. The sentence that says what the test
  does not yet see goes.
- `docs/src/design/testing.md`: the description of the static test of
  the catalogue. In "What is not proven yet", the four rows that name
  RFC 003 go. Every row of the RFC's table "What is not held" has its
  row there afterwards; the rows on the probe of the directory and on
  the contrast of a text on the background it really stands on are
  there already and stay.
- `docs/src/design/ui.md`, "Accessibility": the row on contrast says
  what the check holds after part 4.
- `docs/src/project/development.md`: in "Upgrade a pinned version",
  with the platform unit, one more thing to read again: the ways in
  which the platform library hands out a database. In the pinned
  version they are two functions named `d1`, the general `get_binding`
  and the macro `query!`. In "Change the schema", at the step that
  extends the statement catalogue: where the rules are that the reader
  holds a statement to.
- The first comment of `sql.py`, `hygiene.py` and `contrast.py`: what
  the check holds, and what it does not.
- `CHANGELOG.md`, under "Unreleased": under "Changed", one entry for
  the sentence of the account page, written for a person who uses
  Bevaring; under "Security", one entry for the checks, in one or two
  sentences.

`ROADMAP.md`, the RFCs, the decision records and the validation record
are the architect's and are not changed by this unit.

## Acceptance criteria

1. Every statement of the catalogue passes the reader with the key of
   its plane, and `sql.rs` is unchanged.
2. Every example of part 1 that must be refused is refused for the rule
   named with it, the first that it breaks, and every example that must
   pass, passes.
3. `D1` has one constructor, `from_binding`, and no public item of
   `d1.rs` gives its database away. No other product file holds a
   mention of the table of 2.2.
4. The `policy` gate finds each form of the column "Found" of 2.2 and
   none of the column "Not found"; it finds each text of the list
   "Found" of 2.3 and none of the list "Not found".
5. The `e2e` gate passes with the number of checks it had before the
   unit, or more.
6. The hygiene check finds each address of the left column of part 3
   and none of the right column, and a self-test states each of the
   three limits.
7. The contrast check refuses each example of part 4 by the rule it is
   filed under, the first that refuses it, refuses none that must pass, and has no finding on the
   stylesheet of `main`.
8. With 0, 1 and 2 unlinked tickets, the second item of the list is, as
   its text nodes joined with nothing: the rule alone; the rule, one
   space and the sentence for one in English, and the two with nothing
   between them in Japanese; the same with the sentence for two.
9. The account list shows the notice it showed, with its words.
10. With each planted defect of the table, what is named there fails;
    without it, nothing fails.
11. The existing self-tests of the checks pass, unchanged or with the
    changes this handoff asks for; each changed one is named in the
    review request.
12. All eight gates pass in continuous integration on the commit that
    is handed in. Before each push the gates that the commit touches
    passed on the developer's machine; over the whole unit these are
    `policy` with the checks' own tests, `fmt`, `lint`, `test`, `docs`,
    `wasm` and `e2e`.
13. The documents named above say what is built, and what is not held.

## Prohibited shortcuts

- Do not change a statement of the catalogue or a rule of the
  stylesheet so that a check passes. A file of today that a rule
  refuses is a finding for the architect.
- Do not loosen a rule, shorten a list or add an exception that this
  handoff does not name. The unit has no exception for any file.
- Do not keep `D1::new`, under any visibility, and do not add a second
  way to make a `D1`.
- Do not let an example be refused for another rule than the one named
  with it, and do not drop an example that is hard to refuse.
- Do not write a real address into a file, for a self-test or for a
  planted defect. Build it from parts, or make one up in the unique
  local range.
- Do not commit a planted defect, on any branch.
- Do not reword the sentences of part 5.

## Risks

| Risk | What to do |
|---|---|
| The reader grows into a parser | It reads one style: the statements of the catalogue. What it cannot read it refuses. If a rule cannot be held without understanding more of SQL, stop and ask |
| The reader of text literals grows into a parser of Rust | It has to tell a literal from a comment, a character and a lifetime, and no more. What it cannot read it reports as a finding, as it does with a block comment |
| A lint or the gate for documentation refuses the constructor as written | Stop and ask; do not add an exception |
| A word of an ordinary value is a colour name: `transition: background 1s` would be found by rule 4 | The stylesheet of today holds none. If the stylesheet of `main` holds one when you start, ask |
| A statement of `main` is not a sentence of the grammar | All nine of today are. Unit 002-01 adds none. If one is not, ask; do not add a form to the grammar and do not rewrite the statement |
| The reader grows into a parser for SQL | It is the grammar of this handoff, seventeen lines, and one function for each. A form that the grammar does not have is refused, not read |
| The reader and SQLite read one text in two ways | This is how each earlier form of the rule failed. The notes under the grammar say where a piece ends and what a text may hold, so that there is one way to read it. Where this handoff leaves a reading open, ask; do not choose the one that accepts more |
| A text literal of product code is taken for SQL | None of the 500 literals of today is. If one is when you start, report it; do not reword it and do not add an exception |
| The search for IPv6 finds something in a file of today | Today it finds nothing: every address in the repository is the loopback or lies in the range for documentation. A finding is to be reported, with the file and the line and without repeating the address |
| Unit 002-01 changed what part 5 builds on | The architect reads this handoff against `main` before you start. If the catalogue has no `between_sentences` then, stop and ask |

## Evidence for the review request

The form is `rfcs/templates/review-request.md`. It contains:

- the summary lines of the gates that were run before the pushes, with
  the guard's report, and the run of continuous integration on the
  commit that is handed in; the number of checks of the `policy` gate
  and of the `e2e` gate, and the number of tests, before and after;
- the list of tests and self-tests added and changed, and each existing
  expectation that had to change, with the reason;
- for each planted defect: what was changed, what failed, with the
  line of the output that says so, and the checksum of the file before
  and after. For a and b, the names of all tests that failed;
- for each acceptance criterion, the test or the check that shows it;
- every finding on a file of today that a new rule made, if any;
- every decision that this handoff left open, and how it was taken.
