//! The catalogue, held to its rules by reading it. The readers take the
//! tables and their columns from a migrated database; the statements run in
//! the tests of `crate::store`.

use std::collections::{BTreeMap, BTreeSet};

use bevaring_backend::ports::{ChangeStamp, Replacement, SessionEnd, SessionStart};
use bevaring_core::access::{AccountScope, Role};
use bevaring_core::session::{SignInMethod, TokenDigest};

use super::*;
use crate::test_support::{ago, alpha, csm, every_account, manager, open, scope, tables_of};

mod changes;

/// The digest of the token the samples ask about.
fn sample_digest() -> TokenDigest {
    "a".repeat(TokenDigest::LENGTH).parse().unwrap()
}

/// A request, with the identifier of its first event.
fn sample_stamp() -> ChangeStamp {
    ChangeStamp {
        at: ago(0),
        event: "00000000-0000-7000-8000-0000000000e1".parse().unwrap(),
        reference: "00000000-0000-7000-8000-0000000000f1".parse().unwrap(),
    }
}

/// Signing in, with a session or without one.
fn sample_start(with_a_session: bool) -> SessionStart {
    SessionStart {
        user: manager(),
        method: SignInMethod::Development,
        session: "00000000-0000-7000-8000-000000000051".parse().unwrap(),
        digest: sample_digest(),
        expires_at: ago(-1),
        stamp: sample_stamp(),
        replaces: with_a_session.then(|| Replacement {
            digest: "b".repeat(TokenDigest::LENGTH).parse().unwrap(),
            event: "00000000-0000-7000-8000-0000000000e2".parse().unwrap(),
        }),
    }
}

fn sample_end() -> SessionEnd {
    SessionEnd {
        digest: sample_digest(),
        stamp: sample_stamp(),
    }
}

/// One change of every builder, and of each of its shapes.
fn sample_changes() -> Vec<Change> {
    vec![
        session_start(&sample_start(true)),
        session_start(&sample_start(false)),
        session_end(&sample_end()),
    ]
}

/// Every text of every change, with the name and the plane of the change.
fn change_texts() -> Vec<(&'static str, Plane, &'static str)> {
    sample_changes()
        .iter()
        .flat_map(|change| {
            change
                .texts()
                .map(|(sql, _)| (change.name(), change.plane(), sql))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Every text of the catalogue, with the name of what it belongs to and its
/// plane.
fn every_text() -> Vec<(&'static str, Plane, &'static str)> {
    ALL.iter()
        .map(|statement| (statement.name, statement.plane, statement.sql))
        .chain(change_texts())
        .collect()
}

/// One query of every builder, for the given scope.
fn sample_queries(scope: &TenantScope) -> Vec<Query> {
    let account = every_account()[0];
    vec![
        user_active(scope.user()),
        memberships_active(scope.user()),
        session_user(&sample_digest(), ago(0)),
        account_list(scope),
        account_find(scope, account),
        source_list(scope),
        ticket_high_priority(scope, ago(14)),
        ticket_high_priority_of_account(scope, account, ago(14)),
        touchpoint_of_account(scope, account, 50),
        ticket_unlinked_count(scope),
    ]
}

fn manager_scope() -> TenantScope {
    scope(manager(), &alpha(), Role::CsManager, AccountScope::All)
}

fn csm_scope() -> TenantScope {
    scope(csm(), &alpha(), Role::Csm, AccountScope::Assigned)
}

/// The identifiers and keywords of a statement, in lower case.
fn words(sql: &str) -> BTreeSet<String> {
    sql.split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// The numbers of the parameters a statement uses. A parameter without a
/// number is reported as zero.
fn parameter_numbers(sql: &str) -> BTreeSet<u32> {
    sql.split('?')
        .skip(1)
        .map(|rest| {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().unwrap_or(0)
        })
        .collect()
}

/// The tables a text names, with the name each is referred to by.
fn table_references(sql: &str) -> Vec<(String, String)> {
    let tokens: Vec<&str> = sql.split_whitespace().collect();
    let mut references = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if ["FROM", "JOIN", "INTO", "UPDATE"].contains(token) {
            let table = tokens[index + 1];
            let alias = if tokens.get(index + 2) == Some(&"AS") {
                tokens[index + 3]
            } else {
                table
            };
            references.push((table.to_owned(), alias.to_owned()));
        }
    }
    references
}

#[test]
fn statement_names_are_unique() {
    let names: BTreeSet<&str> = ALL
        .iter()
        .map(|statement| statement.name)
        .chain(ALL_CHANGES.iter().map(|change| change.name))
        .collect();
    assert_eq!(names.len(), ALL.len() + ALL_CHANGES.len());
}

#[test]
fn the_list_of_statements_is_complete() {
    let source = include_str!("../sql.rs");
    let declared = source
        .lines()
        .filter(|line| line.contains(": Statement = Statement {"))
        .count();
    assert_eq!(declared, ALL.len(), "a statement is missing from ALL");
    let declared = source
        .lines()
        .filter(|line| line.contains(": ChangeForm = ChangeForm {"))
        .count();
    assert_eq!(
        declared,
        ALL_CHANGES.len(),
        "a change is missing from ALL_CHANGES"
    );
}

#[test]
fn every_statement_has_a_builder_and_the_builder_uses_it() {
    let built: BTreeSet<&str> = sample_queries(&manager_scope())
        .iter()
        .map(Query::name)
        .collect();
    let all: BTreeSet<&str> = ALL.iter().map(|statement| statement.name).collect();
    assert_eq!(built, all);
    assert_eq!(sample_queries(&manager_scope()).len(), ALL.len());

    let built: BTreeSet<&str> = sample_changes().iter().map(Change::name).collect();
    let all: BTreeSet<&str> = ALL_CHANGES.iter().map(|change| change.name).collect();
    assert_eq!(built, all);
}

#[test]
fn a_statement_is_one_plain_statement() {
    for (name, _, sql) in every_text() {
        assert!(sql.is_ascii(), "{name}: not ASCII");
        assert!(!sql.contains(';'), "{name}: more than one statement");
        assert!(
            !sql.contains("--") && !sql.contains("/*"),
            "{name}: a comment"
        );
        assert!(
            !sql.contains('\n') && !sql.contains("  "),
            "{name}: broken line continuation"
        );
        assert!(
            !sql.contains('*') || sql.contains("COUNT(*)"),
            "{name}: SELECT *"
        );
        assert_eq!(sql.trim(), sql, "{name}: outer whitespace");
    }
}

#[test]
fn parameters_are_numbered_and_all_bound() {
    for query in sample_queries(&manager_scope()) {
        let numbers = parameter_numbers(query.sql());
        let count = u32::try_from(query.parameters().len()).unwrap();
        let expected: BTreeSet<u32> = (1..=count).collect();
        assert_eq!(numbers, expected, "{}", query.name());
    }
    // A change has one list of values, and each of its texts binds the
    // first of them, up to the highest number it names.
    for change in sample_changes() {
        let mut numbers = BTreeSet::new();
        let mut longest = 0;
        for (sql, parameters) in change.texts() {
            let used = parameter_numbers(sql);
            let highest = used.last().copied().unwrap_or(0);
            assert_eq!(
                parameters.len(),
                usize::try_from(highest).unwrap(),
                "{}: {sql}",
                change.name()
            );
            longest = longest.max(parameters.len());
            numbers.extend(used);
        }
        let count = u32::try_from(longest).unwrap();
        let expected: BTreeSet<u32> = (1..=count).collect();
        assert_eq!(numbers, expected, "{}", change.name());
        assert_eq!(longest, change.parameters.len(), "{}", change.name());
    }
    // The number of a text is written down: the product reads no SQL.
    for form in ALL_CHANGES {
        let texts = form
            .steps
            .iter()
            .flat_map(|step| [&step.new, &step.event, &step.change])
            .chain(outcome(form.plane));
        for text in texts {
            let highest = parameter_numbers(text.sql).last().copied().unwrap_or(0);
            assert_eq!(
                text.parameters,
                usize::try_from(highest).unwrap(),
                "{}: {}",
                form.name,
                text.sql
            );
        }
    }
}

#[test]
fn every_result_column_is_named() {
    for statement in ALL {
        let sql = statement.sql;
        let list = sql
            .strip_prefix("SELECT ")
            .and_then(|rest| rest.split(" FROM ").next())
            .unwrap_or_else(|| panic!("{}: not a SELECT", statement.name));
        let mut names = BTreeSet::new();
        for column in list.split(", ") {
            let (_, name) = column
                .rsplit_once(" AS ")
                .unwrap_or_else(|| panic!("{}: column {column:?} has no AS", statement.name));
            assert!(
                name.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                "{}: {name:?} is not a plain column name",
                statement.name
            );
            assert!(
                names.insert(name),
                "{}: two columns are named {name}",
                statement.name
            );
        }
    }
}

#[test]
fn a_statement_names_only_tables_of_its_plane() {
    let directory: BTreeSet<String> = tables_of("directory").into_iter().collect();
    let data: BTreeSet<String> = tables_of("data").into_iter().collect();
    let reference: BTreeSet<String> = tables_of("reference").into_iter().collect();
    assert!(!directory.is_empty() && !data.is_empty());

    for (name, plane, sql) in every_text() {
        let (own, other) = match plane {
            Plane::Directory => (&directory, &data),
            Plane::Data => (&data, &directory),
        };
        let used = words(sql);
        let foreign: Vec<&String> = used.intersection(other).collect();
        assert!(
            foreign.is_empty(),
            "{name}: names a table of the other plane: {foreign:?}"
        );

        let references = table_references(sql);
        assert!(!references.is_empty(), "{name}: names no table");
        for (table, _) in references {
            assert!(
                own.contains(&table) || reference.contains(&table),
                "{name}: {table:?} is not a table of its plane"
            );
        }
    }
}

/// The tables a text changes.
fn changed_tables(sql: &str) -> Vec<String> {
    let tokens: Vec<&str> = sql.split_whitespace().collect();
    tokens
        .windows(2)
        .filter(|pair| pair[0] == "INTO" || pair[0] == "UPDATE")
        .map(|pair| pair[1].to_owned())
        .collect()
}

/// Whether every table a text changes is one of its plane. A table of the
/// reference is none of any plane: a vocabulary changes by a migration.
fn changes_only_its_plane(sql: &str, plane: Plane) -> bool {
    let own = match plane {
        Plane::Directory => tables_of("directory"),
        Plane::Data => tables_of("data"),
    };
    changed_tables(sql).iter().all(|table| own.contains(table))
}

#[test]
fn the_table_a_statement_changes_is_one_of_its_plane() {
    let mut changed = 0;
    for (name, plane, sql) in every_text() {
        assert!(changes_only_its_plane(sql, plane), "{name}: {sql}");
        changed += changed_tables(sql).len();
    }
    assert!(changed >= 8, "only {changed} changed tables were found");

    let guard = "WHERE EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3)";
    for refused in [
        format!("INSERT INTO session_end_reason (reason) SELECT ?5 {guard}"),
        format!("UPDATE sign_in_method SET method = ?5 {guard}"),
        format!("INSERT INTO account (account_id) SELECT ?5 {guard}"),
    ] {
        assert!(
            !changes_only_its_plane(&refused, Plane::Directory),
            "{refused}"
        );
    }
}

#[test]
fn a_data_statement_restricts_every_table_by_the_tenant() {
    let schema = schema();
    let mut checked = 0;
    for statement in ALL
        .iter()
        .filter(|statement| statement.plane == Plane::Data)
    {
        assert_eq!(
            read(statement.sql, "tenant_id", &schema),
            Ok(()),
            "{}",
            statement.name
        );
        checked += 1;
    }
    assert!(checked >= 7);
}

#[test]
fn a_data_query_binds_the_tenant_of_its_scope_first() {
    for scope in [manager_scope(), csm_scope()] {
        let tenant = Param::Text(scope.tenant_id().to_string());
        let owner = match scope.account_scope() {
            AccountScope::All => Param::Null,
            AccountScope::Assigned => Param::Text(scope.user().to_string()),
        };
        for query in sample_queries(&scope) {
            if query.plane() != Plane::Data {
                continue;
            }
            assert_eq!(query.parameters()[0], tenant, "{}", query.name());
            if query.sql().contains("?2 IS NULL") {
                assert_eq!(query.parameters()[1], owner, "{}", query.name());
            }
        }
    }
}

#[test]
fn a_statement_that_reads_account_content_honours_the_account_scope() {
    // Tenant-wide statements are named here on purpose. Anything else that
    // reads the data plane must carry the owner filter.
    let tenant_wide = ["source_list", "ticket_unlinked_count"];
    for statement in ALL
        .iter()
        .filter(|statement| statement.plane == Plane::Data)
    {
        let filtered = statement.sql.contains("(?2 IS NULL OR ")
            && statement.sql.contains("owner_user_id = ?2)");
        assert_eq!(
            filtered,
            !tenant_wide.contains(&statement.name),
            "{}: account scope",
            statement.name
        );
    }
}

#[test]
fn a_directory_query_is_keyed_by_the_user_or_by_a_token_digest() {
    let schema = schema();
    for query in sample_queries(&manager_scope()) {
        if query.plane() != Plane::Directory {
            continue;
        }
        // The one statement that is not held to the user is named here on
        // purpose: it finds out who the user is.
        let key = if query.name() == "session_user" {
            assert_eq!(
                query.parameters()[0],
                Param::Text(sample_digest().to_string()),
                "{}",
                query.name()
            );
            "token_digest"
        } else {
            assert_eq!(
                query.parameters(),
                [Param::Text(manager().to_string())],
                "{}",
                query.name()
            );
            "user_id"
        };
        assert_eq!(read(query.sql(), key, &schema), Ok(()), "{}", query.name());
    }
}

#[test]
fn integers_convert_exactly_or_not_at_all() {
    assert_eq!(exact_f64(0), Some(0.0));
    assert_eq!(exact_f64(1_800_000_000_000), Some(1_800_000_000_000.0));
    assert_eq!(exact_f64(MAX_EXACT_INTEGER), Some(9_007_199_254_740_991.0));
    assert_eq!(
        exact_f64(-MAX_EXACT_INTEGER),
        Some(-9_007_199_254_740_991.0)
    );
    assert_eq!(exact_f64(MAX_EXACT_INTEGER + 1), None);
    assert_eq!(exact_f64(-MAX_EXACT_INTEGER - 1), None);
    assert_eq!(exact_f64(i64::MAX), None);
    assert_eq!(exact_f64(i64::MIN), None);
}

// --- the reader of a statement's key -------------------------------------
//
// It knows the one form that the reading statements of the catalogue have,
// as a grammar, and refuses every text that is not a sentence of it. Words
// in quotes stand as they are written. `[ … ]` may be left out, `{ … }`
// stands any number of times, also none, and `|` separates choices.
//
//     statement = "SELECT" column { "," column }
//                 "FROM" table [ "AS" alias ]
//                 { "JOIN" table "AS" alias "ON" condition }
//                 "WHERE" condition
//                 [ "ORDER" "BY" sort { "," sort } ]
//                 [ "LIMIT" parameter ]
//     column    = ( reference | "COUNT" "(" "*" ")" ) "AS" name
//     condition = test { "AND" test }
//     test      = value ( "=" | ">" ) value
//               | value "IS" "NULL"
//               | value "IN" "(" text { "," text } ")"
//               | "(" condition { "OR" condition } ")"
//     sort      = reference [ "DESC" ]
//     value     = reference | parameter | text
//     reference = name | alias "." name
//     table     = name
//     alias     = name
//
// - A `name` is a letter from `a` to `z`, followed by any number of these
//   letters, the digits `0` to `9` and `_`.
// - A `parameter` is `?` and a number of these digits that does not begin
//   with `0`.
// - A `text` is `'`, then one or more of the letters `a` to `z`, the digits
//   and `_`, then `'`.
// - A key word, a name and a parameter end where the next character is not
//   a letter, a digit or `_`.
// - Any number of spaces may stand between two pieces, before the first and
//   after the last. A space means nothing else, and no other white space is
//   part of a statement.
//
// A form that a statement needs is added here together with the reason why
// the key still holds, and never because it looks harmless.

/// The rule a statement breaks. The reader looks in this order and names
/// the first one that is broken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule {
    /// The statement is not a sentence of the grammar.
    Grammar,
    /// A table, a column or an alias is not what the schema and the
    /// statement make it.
    Names,
    /// The first test of `WHERE` is not the key of the first table.
    Key,
    /// The first test of an `ON` does not tie the joined table to the first.
    Tie,
}

/// The tables that the migrations create, each with its columns.
type Schema = BTreeMap<String, BTreeSet<String>>;

/// The schema of a database with every migration applied.
fn schema() -> Schema {
    let connection = open();
    let strings = |sql: &str, parameter: Option<&str>| -> Vec<String> {
        let mut statement = connection.prepare(sql).unwrap();
        let rows = statement.query_map(rusqlite::params_from_iter(parameter), |row| row.get(0));
        rows.unwrap().map(Result::unwrap).collect()
    };
    strings(
        "SELECT name FROM pragma_table_list \
         WHERE schema = 'main' AND type = 'table' AND name NOT LIKE 'sqlite_%'",
        None,
    )
    .into_iter()
    .map(|table| {
        let columns = strings("SELECT name FROM pragma_table_xinfo(?1)", Some(&table));
        (table, columns.into_iter().collect())
    })
    .collect()
}

/// A piece of a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Piece<'a> {
    /// Letters, digits and `_`: a key word, a name, or neither.
    Word(&'a str),
    /// The number of a parameter.
    Parameter(&'a str),
    Text,
    Sign(char),
}

/// A character of a word.
fn in_word(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

/// A character of a name or of a text.
fn in_name(character: char) -> bool {
    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
}

/// The pieces of a statement. `None` when a part of it is no piece.
fn pieces(sql: &str) -> Option<Vec<Piece<'_>>> {
    let mut pieces = Vec::new();
    let mut rest = sql.trim_start_matches(' ');
    while let Some(first) = rest.chars().next() {
        let after_first = &rest[first.len_utf8()..];
        let after_word = after_first.trim_start_matches(in_word);
        match first {
            ',' | '(' | ')' | '*' | '.' | '=' | '>' => {
                pieces.push(Piece::Sign(first));
                rest = after_first;
            }
            '?' => {
                let number = &after_first[..after_first.len() - after_word.len()];
                if number.is_empty()
                    || number.starts_with('0')
                    || !number.chars().all(|c| c.is_ascii_digit())
                {
                    return None;
                }
                pieces.push(Piece::Parameter(number));
                rest = after_word;
            }
            '\'' => {
                let (text, after) = after_first.split_once('\'')?;
                if text.is_empty() || !text.chars().all(in_name) {
                    return None;
                }
                pieces.push(Piece::Text);
                rest = after;
            }
            _ if in_word(first) => {
                pieces.push(Piece::Word(&rest[..rest.len() - after_word.len()]));
                rest = after_word;
            }
            _ => return None,
        }
        rest = rest.trim_start_matches(' ');
    }
    Some(pieces)
}

struct ColumnReference<'a> {
    alias: Option<&'a str>,
    column: &'a str,
}

enum Value<'a> {
    Reference(ColumnReference<'a>),
    Parameter(&'a str),
    Text,
}

enum Test<'a> {
    /// A value compared with another, by `=` or `>`.
    Compare(Value<'a>, char, Value<'a>),
    /// `IS NULL` or `IN (…)`.
    Of(Value<'a>),
    /// Conditions joined by `OR`, inside parentheses.
    Any(Vec<Condition<'a>>),
}

/// Tests joined by `AND`.
type Condition<'a> = Vec<Test<'a>>;

struct ResultColumn<'a> {
    /// `None` for `COUNT(*)`.
    reference: Option<ColumnReference<'a>>,
    name: &'a str,
}

struct TableUse<'a> {
    table: &'a str,
    alias: Option<&'a str>,
}

struct Join<'a> {
    joined: TableUse<'a>,
    on: Condition<'a>,
}

struct Sentence<'a> {
    columns: Vec<ResultColumn<'a>>,
    first: TableUse<'a>,
    joins: Vec<Join<'a>>,
    filter: Condition<'a>,
    order: Vec<ColumnReference<'a>>,
}

/// The grammar read from left to right, one function for each of its lines.
struct Parser<'a> {
    pieces: Vec<Piece<'a>>,
    at: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<Piece<'a>> {
        self.pieces.get(self.at).copied()
    }

    fn next(&mut self) -> Option<Piece<'a>> {
        let piece = self.peek()?;
        self.at += 1;
        Some(piece)
    }

    /// Whether the next piece is the given one, which is then passed.
    fn takes(&mut self, piece: Piece<'_>) -> bool {
        let taken = self.peek() == Some(piece);
        self.at += usize::from(taken);
        taken
    }

    fn expect(&mut self, piece: Piece<'_>) -> Option<()> {
        self.takes(piece).then_some(())
    }

    fn word(&mut self, word: &str) -> Option<()> {
        self.expect(Piece::Word(word))
    }

    fn sign(&mut self, sign: char) -> Option<()> {
        self.expect(Piece::Sign(sign))
    }

    fn name(&mut self) -> Option<&'a str> {
        match self.next()? {
            Piece::Word(word)
                if word.starts_with(|c: char| c.is_ascii_lowercase())
                    && word.chars().all(in_name) =>
            {
                Some(word)
            }
            _ => None,
        }
    }

    fn statement(mut self) -> Option<Sentence<'a>> {
        self.word("SELECT")?;
        let mut columns = vec![self.column()?];
        while self.takes(Piece::Sign(',')) {
            columns.push(self.column()?);
        }
        self.word("FROM")?;
        let table = self.table()?;
        let alias = if self.takes(Piece::Word("AS")) {
            Some(self.alias()?)
        } else {
            None
        };
        let first = TableUse { table, alias };
        let mut joins = Vec::new();
        while self.takes(Piece::Word("JOIN")) {
            let table = self.table()?;
            self.word("AS")?;
            let alias = Some(self.alias()?);
            self.word("ON")?;
            joins.push(Join {
                joined: TableUse { table, alias },
                on: self.condition()?,
            });
        }
        self.word("WHERE")?;
        let filter = self.condition()?;
        let mut order = Vec::new();
        if self.takes(Piece::Word("ORDER")) {
            self.word("BY")?;
            order.push(self.sort()?);
            while self.takes(Piece::Sign(',')) {
                order.push(self.sort()?);
            }
        }
        if self.takes(Piece::Word("LIMIT")) {
            match self.next()? {
                Piece::Parameter(_) => {}
                _ => return None,
            }
        }
        self.peek().is_none().then_some(Sentence {
            columns,
            first,
            joins,
            filter,
            order,
        })
    }

    fn column(&mut self) -> Option<ResultColumn<'a>> {
        let reference = if self.takes(Piece::Word("COUNT")) {
            self.sign('(')?;
            self.sign('*')?;
            self.sign(')')?;
            None
        } else {
            Some(self.reference()?)
        };
        self.word("AS")?;
        let name = self.name()?;
        Some(ResultColumn { reference, name })
    }

    fn condition(&mut self) -> Option<Condition<'a>> {
        let mut tests = vec![self.test()?];
        while self.takes(Piece::Word("AND")) {
            tests.push(self.test()?);
        }
        Some(tests)
    }

    fn test(&mut self) -> Option<Test<'a>> {
        if self.takes(Piece::Sign('(')) {
            let mut choices = vec![self.condition()?];
            while self.takes(Piece::Word("OR")) {
                choices.push(self.condition()?);
            }
            self.sign(')')?;
            return Some(Test::Any(choices));
        }
        let value = self.value()?;
        match self.next()? {
            Piece::Sign(operator @ ('=' | '>')) => {
                Some(Test::Compare(value, operator, self.value()?))
            }
            Piece::Word("IS") => {
                self.word("NULL")?;
                Some(Test::Of(value))
            }
            Piece::Word("IN") => {
                self.sign('(')?;
                self.expect(Piece::Text)?;
                while self.takes(Piece::Sign(',')) {
                    self.expect(Piece::Text)?;
                }
                self.sign(')')?;
                Some(Test::Of(value))
            }
            _ => None,
        }
    }

    fn sort(&mut self) -> Option<ColumnReference<'a>> {
        let reference = self.reference()?;
        self.takes(Piece::Word("DESC"));
        Some(reference)
    }

    fn value(&mut self) -> Option<Value<'a>> {
        match self.peek()? {
            Piece::Parameter(number) => {
                self.at += 1;
                Some(Value::Parameter(number))
            }
            Piece::Text => {
                self.at += 1;
                Some(Value::Text)
            }
            _ => self.reference().map(Value::Reference),
        }
    }

    fn reference(&mut self) -> Option<ColumnReference<'a>> {
        let name = self.name()?;
        if self.takes(Piece::Sign('.')) {
            Some(ColumnReference {
                alias: Some(name),
                column: self.name()?,
            })
        } else {
            Some(ColumnReference {
                alias: None,
                column: name,
            })
        }
    }

    fn table(&mut self) -> Option<&'a str> {
        self.name()
    }

    fn alias(&mut self) -> Option<&'a str> {
        self.name()
    }
}

/// Every reference of a condition, at any depth.
fn references<'c, 'a>(condition: &'c Condition<'a>, found: &mut Vec<&'c ColumnReference<'a>>) {
    let reference = |value: &'c Value<'a>| match value {
        Value::Reference(reference) => Some(reference),
        Value::Parameter(_) | Value::Text => None,
    };
    for test in condition {
        match test {
            Test::Compare(left, _, right) => {
                found.extend([left, right].into_iter().filter_map(reference));
            }
            Test::Of(value) => found.extend(reference(value)),
            Test::Any(choices) => {
                for choice in choices {
                    references(choice, found);
                }
            }
        }
    }
}

/// Rule 2: every name of the sentence is what the schema and the sentence
/// make it.
fn names_are_sound(sentence: &Sentence<'_>, schema: &Schema) -> bool {
    let tables: Vec<&TableUse<'_>> = core::iter::once(&sentence.first)
        .chain(sentence.joins.iter().map(|join| &join.joined))
        .collect();
    if !sentence.joins.is_empty() && sentence.first.alias.is_none() {
        return false;
    }
    // The columns each alias stands for, and those of the one table that
    // is written without one.
    let mut aliases: BTreeMap<&str, &BTreeSet<String>> = BTreeMap::new();
    let mut bare = None;
    for used in &tables {
        let Some(columns) = schema.get(used.table) else {
            return false;
        };
        match used.alias {
            Some(alias) => {
                if aliases.insert(alias, columns).is_some() {
                    return false;
                }
            }
            None => bare = Some(columns),
        }
    }

    let mut written: Vec<&ColumnReference<'_>> = sentence
        .columns
        .iter()
        .filter_map(|column| column.reference.as_ref())
        .chain(&sentence.order)
        .collect();
    references(&sentence.filter, &mut written);
    for join in &sentence.joins {
        references(&join.on, &mut written);
    }
    let every_reference_names_a_column = written.iter().all(|reference| {
        let columns = match reference.alias {
            Some(alias) => aliases.get(alias).copied(),
            None => bare,
        };
        columns.is_some_and(|columns| columns.contains(reference.column))
    });

    let every_result_has_the_name_it_should =
        sentence
            .columns
            .iter()
            .all(|column| match &column.reference {
                Some(reference) => column.name == reference.column,
                None => tables.iter().all(|used| {
                    schema
                        .get(used.table)
                        .is_some_and(|columns| !columns.contains(column.name))
                }),
            });
    every_reference_names_a_column && every_result_has_the_name_it_should
}

/// Judges a reading statement against its key: `tenant_id` for the data
/// plane; `user_id` for the directory, and `token_digest` for the statement
/// that finds the user of a session.
///
/// Why a statement that passes holds its key is argued in RFC 003: a test
/// has one operator and `OR` stands inside parentheses only, so the first
/// test of `WHERE`, and of the `ON` of an inner join, holds for every row.
fn read(sql: &str, key: &str, schema: &Schema) -> Result<(), Rule> {
    let sentence = pieces(sql)
        .and_then(|pieces| Parser { pieces, at: 0 }.statement())
        .ok_or(Rule::Grammar)?;
    if !names_are_sound(&sentence, schema) {
        return Err(Rule::Names);
    }
    let first = sentence.first.alias;
    let keyed = matches!(
        sentence.filter.first(),
        Some(Test::Compare(Value::Reference(left), '=', Value::Parameter("1")))
            if left.alias == first && left.column == key
    );
    if !keyed {
        return Err(Rule::Key);
    }
    let every_join_is_tied = sentence.joins.iter().all(|join| {
        matches!(
            join.on.first(),
            Some(Test::Compare(Value::Reference(left), '=', Value::Reference(right)))
                if left.alias == join.joined.alias
                    && right.alias == first
                    && left.column == right.column
                    && left.column.ends_with("_id")
                    && (key != "tenant_id" || left.column == key)
        )
    });
    if !every_join_is_tied {
        return Err(Rule::Tie);
    }
    Ok(())
}

// --- what the reader refuses, and for which rule --------------------------

const REFUSED_WITH_THE_TENANT: &[(Rule, &str)] = &[
    (
        Rule::Grammar,
        r#"SELECT name AS name FROM account WHERE tenant_id = ?1 AND "(" = 'x' OR 'x' = ")""#,
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 or name = ?2",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 and name = ?2",
    ),
    (
        Rule::Grammar,
        "SELECT display_name AS name FROM source WHERE tenant_id = ?1 AND kind IS NULL union select name from account",
    ),
    (
        Rule::Grammar,
        "SELECT display_name AS name FROM source WHERE tenant_id = ?1 UNION SELECT name AS name FROM account",
    ),
    (
        Rule::Grammar,
        "SELECT display_name AS name FROM source WHERE tenant_id = ?1 AND kind IS NULL UNION VALUES ('x')",
    ),
    (
        Rule::Grammar,
        "SELECT (SELECT name FROM account) AS name FROM source WHERE tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 AND name IN (SELECT name FROM account)",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 AND (?2, ?3) IN tenant_space",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 AND (?2, ?3) IN 'tenant_space'",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = 'it''s'",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = 'this OR that'",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = ''",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 AND owner_user_id ISNULL",
    ),
    (
        Rule::Grammar,
        "SELECT name ASname FROM account WHERE tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 ORDERBY name",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1x",
    ),
    (
        Rule::Names,
        "SELECT name AS account_id, account_id AS name FROM account WHERE tenant_id = ?1 ORDER BY account_id DESC",
    ),
    (
        Rule::Names,
        "SELECT COUNT(*) AS name FROM account WHERE tenant_id = ?1",
    ),
    (
        Rule::Names,
        "SELECT name AS name FROM account AS x WHERE x.tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name, COUNT(*) FILTER (WHERE tenant_id = ?1 AND (?2 IS NULL OR owner_user_id = ?2)) OVER () AS n FROM account",
    ),
    (
        Rule::Grammar,
        "SELECT COUNT(*) AS n FROM account AS a JOIN source AS s ON (s.tenant_id = a.tenant_id WHERE a.tenant_id = ?1)",
    ),
    (Rule::Grammar, "SELECT name AS name FROM account"),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 IS NOT NULL AND name = ?2",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 IS NULL AND name = ?2",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 = ?2",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 IN ('x')",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 || '' AND name = ?2",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE NOT tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 OR name = ?2",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 OR (?2 IS NULL)",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = ?2 OR name = ?3",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = '(' OR name = ')'",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 AND (name = ?2",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 OR 1 = 1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?01",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name, ?1 AS tenant_id FROM account WHERE tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name, ?1 tenant_id FROM account WHERE tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name, ?1 'tenant_id' FROM account WHERE tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name, ?1 AS 'tenant_id' FROM account WHERE tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name, ?1 AS TENANT_ID FROM account WHERE tenant_id = ?1",
    ),
    (Rule::Grammar, "SELECT * FROM account WHERE tenant_id = ?1"),
    (
        Rule::Grammar,
        "SELECT max(name) AS max FROM account WHERE tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT k.subject AS subject FROM support_ticket AS k LEFT JOIN account AS a ON a.tenant_id = k.tenant_id WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT k.subject AS subject, a.name AS left FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id left JOIN source AS s ON s.tenant_id = k.tenant_id WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id CROSS JOIN source AS s ON s.tenant_id = k.tenant_id WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 GROUP BY name HAVING name = ?2 OR name = ?3",
    ),
    (
        Rule::Grammar,
        "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account, source WHERE tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT s.display_name AS name FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id AND a.account_id = k.account_id, source AS s WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id OR a.account_id = k.account_id WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id AND a.account_id = k.account_id OR a.name IS NULL WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT name AS name FROM account WHERE tenant_id = ?1 ORDER BY name LIMIT ?2 offset ?3",
    ),
    (
        Rule::Names,
        "SELECT name AS name FROM plan WHERE tenant_id = ?1",
    ),
    (
        Rule::Names,
        "SELECT name AS name FROM sqlite_schema WHERE tenant_id = ?1",
    ),
    (
        Rule::Names,
        "SELECT kind AS kind FROM source_kind WHERE tenant_id = ?1",
    ),
    (
        Rule::Names,
        "SELECT subject AS subject FROM support_ticket JOIN account AS a ON a.tenant_id = support_ticket.tenant_id WHERE tenant_id = ?1",
    ),
    (
        Rule::Names,
        "SELECT subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Names,
        "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id JOIN source AS a ON a.tenant_id = k.tenant_id WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Names,
        "SELECT account.name AS name FROM account WHERE tenant_id = ?1",
    ),
    (
        Rule::Names,
        "SELECT k.name AS name FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Key,
        "SELECT name AS name FROM account WHERE name = ?2 AND tenant_id = ?1",
    ),
    (
        Rule::Key,
        "SELECT name AS name FROM account WHERE (tenant_id = ?1 OR name = ?2) AND name = ?2",
    ),
    (
        Rule::Key,
        "SELECT name AS name FROM account WHERE tenant_id = ?2",
    ),
    (
        Rule::Key,
        "SELECT name AS name FROM account WHERE ?1 = tenant_id",
    ),
    (
        Rule::Key,
        "SELECT name AS name FROM account WHERE tenant_id > ?1",
    ),
    (
        Rule::Key,
        "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id WHERE a.tenant_id = ?1",
    ),
    (
        Rule::Tie,
        "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON (a.tenant_id = k.tenant_id OR a.name IS NULL) AND a.account_id = k.account_id WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Tie,
        "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.account_id = k.account_id AND a.tenant_id = k.tenant_id WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Tie,
        "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = a.tenant_id WHERE k.tenant_id = ?1",
    ),
    (
        Rule::Tie,
        "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id JOIN source AS s ON s.tenant_id = a.tenant_id WHERE k.tenant_id = ?1",
    ),
];

const REFUSED_WITH_THE_USER: &[(Rule, &str)] = &[
    (
        Rule::Grammar,
        "SELECT slug AS slug, ?1 AS user_id FROM tenant WHERE user_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT slug AS slug, ?1 'user_id' FROM tenant WHERE user_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT t.slug AS slug FROM membership AS m JOIN tenant AS t ON t.tenant_id = m.tenant_id AND t.slug IS NULL, app_user AS u WHERE m.user_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT display_name AS display_name FROM app_user WHERE user_id = ?1 OR status = 'active'",
    ),
    (
        Rule::Grammar,
        "SELECT t.slug AS slug FROM membership AS m JOIN tenant AS t ON t.tenant_id = m.tenant_id OR t.slug IS NULL WHERE m.user_id = ?1",
    ),
    (
        Rule::Grammar,
        "SELECT display_name AS display_name FROM app_user WHERE user_id = ?1 AND (?2, ?3) IN membership",
    ),
    (
        Rule::Names,
        "SELECT slug AS slug FROM tenant WHERE user_id = ?1",
    ),
    (
        Rule::Key,
        "SELECT u.display_name AS display_name FROM membership AS m JOIN app_user AS u ON u.user_id = m.user_id WHERE u.user_id = ?1",
    ),
    (
        Rule::Tie,
        "SELECT t.slug AS slug FROM membership AS m JOIN tenant AS t ON t.status = 'active' WHERE m.user_id = ?1 AND m.status = 'active'",
    ),
    (
        Rule::Tie,
        "SELECT t.slug AS slug FROM membership AS m JOIN tenant AS t ON t.status = m.status WHERE m.user_id = ?1 AND m.status = 'active'",
    ),
    (
        Rule::Tie,
        "SELECT t.slug AS slug FROM membership AS m JOIN membership AS x ON x.tenant_id = m.tenant_id JOIN membership AS y ON y.user_id = x.user_id JOIN tenant AS t ON t.tenant_id = y.tenant_id WHERE m.user_id = ?1",
    ),
];

const SOUND: &[&str] = &[
    "SELECT name AS name FROM account WHERE tenant_id = ?1",
    "SELECT x.name AS name FROM account AS x WHERE x.tenant_id = ?1",
    "SELECT name AS name FROM account WHERE tenant_id = ?1 ORDER BY name DESC, account_id LIMIT ?2",
    "SELECT name AS name FROM account WHERE tenant_id = ?1 AND (?2 IS NULL OR owner_user_id = ?2) AND name IN ('or', 'x')",
    "SELECT name AS name FROM account WHERE tenant_id = ?1 AND name = 'this_or_that'",
    "SELECT name AS name FROM account WHERE tenant_id = ?1 AND (name = ?2 OR (name = ?3 AND account_id = ?4))",
    "SELECT COUNT(*) AS n FROM support_ticket WHERE tenant_id = ?1 AND account_id IS NULL",
    "SELECT tenant_id AS tenant_id, name AS name FROM account WHERE tenant_id = ?1",
    "SELECT k.subject AS subject FROM support_ticket AS k JOIN account AS a ON a.tenant_id = k.tenant_id AND a.account_id = k.account_id JOIN source AS s ON s.tenant_id = k.tenant_id AND s.source_id = k.source_id WHERE k.tenant_id = ?1 AND (?2 IS NULL OR a.owner_user_id = ?2)",
];

/// Each statement is refused for the rule named with it, so that none
/// passes for a reason beside the point.
fn assert_refused(examples: &[(Rule, &str)], key: &str) {
    let schema = schema();
    for (rule, sql) in examples {
        assert_eq!(read(sql, key, &schema), Err(*rule), "{sql}");
    }
}

#[test]
fn a_statement_that_does_not_hold_the_tenant_is_refused_for_its_rule() {
    assert_refused(REFUSED_WITH_THE_TENANT, "tenant_id");
}

#[test]
fn a_statement_that_does_not_hold_the_user_is_refused_for_its_rule() {
    assert_refused(REFUSED_WITH_THE_USER, "user_id");
}

#[test]
fn a_statement_that_holds_its_key_passes() {
    let schema = schema();
    for sql in SOUND {
        assert_eq!(read(sql, "tenant_id", &schema), Ok(()), "{sql}");
    }
}

#[test]
fn spaces_separate_the_pieces_of_a_statement_and_nothing_else_does() {
    let schema = schema();
    assert_eq!(
        read(
            "  SELECT name AS name FROM account WHERE tenant_id=?1  ",
            "tenant_id",
            &schema
        ),
        Ok(())
    );
    for sql in [
        "SELECT name AS name FROM account\tWHERE tenant_id = ?1",
        "SELECT name AS name FROM account\nWHERE tenant_id = ?1",
        "SELECT name AS name FROM account\u{a0}WHERE tenant_id = ?1",
        "",
    ] {
        assert_eq!(
            read(sql, "tenant_id", &schema),
            Err(Rule::Grammar),
            "{sql:?}"
        );
    }
}
