//! The second reader: it reads the texts of a change.
//!
//! It knows the forms below and refuses every other text, before any rule
//! is asked. `condition`, `reference`, `table`, `alias`, `name`, `parameter`
//! and `text` are those of the grammar of reading statements, with its notes
//! on where a piece ends and what a space is.
//!
//! ```text
//! new     = "INSERT" "INTO" table "(" name { "," name } ")"
//!           "SELECT" reference { "," reference }
//!           "FROM" table "AS" alias
//!           "WHERE" alias "." "event_id" "=" parameter
//! event   = "INSERT" "INTO" table "(" name { "," name } ")"
//!           "SELECT" item { "," item }
//!           "FROM" table "AS" alias
//!           "WHERE" condition [ "AND" guard ]
//! change  = "UPDATE" table "SET" name "=" plain { "," name "=" plain }
//!           "WHERE" name "=" parameter "AND" guard
//!         | "INSERT" "INTO" table "(" name { "," name } ")"
//!           "SELECT" plain { "," plain }
//!           "WHERE" guard
//! outcome = "SELECT" guard "AS" "applied"
//! guard   = "EXISTS" "(" "SELECT" "1" "FROM" table
//!           "WHERE" "event_id" "=" parameter ")"
//! item    = reference | parameter | type
//!         | "json_object" "(" text "," plain ")"
//! plain   = parameter | text
//! ```
//!
//! - A `type` is `'`, a name, `.`, a name, `'`: the type of an event. The
//!   reader of reading statements does not know this piece.
//! - In an event, the `condition` ends before an `AND` that is followed by
//!   `EXISTS`.
//! - A `new` and an `outcome` are held to the letter: the text of the
//!   handoff with a parameter in the place of `?3`, and the constant of the
//!   plane.

use super::*;

/// The rule a change breaks. The reader looks in this order and names the
/// first one that is broken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChangeRule {
    /// A text is not a sentence of its form, or the list of texts cannot be
    /// cut into steps of three and an outcome.
    Grammar,
    /// A table, a column, an alias or the place of an item is not what the
    /// schema and the text make it.
    Names,
    /// An event or a statement that changes is not keyed by a column that
    /// is a key of its table by itself.
    Key,
    /// The parameters of the texts do not tie each step to its event, and
    /// every later step to the first.
    Batch,
}

/// The audit record of a plane. The data plane has none yet.
fn audit_record(plane: Plane) -> Option<&'static str> {
    match plane {
        Plane::Directory => Some("directory_audit_event"),
        Plane::Data => None,
    }
}

/// The audit records of every plane.
const AUDIT_RECORDS: [&str; 1] = ["directory_audit_event"];

/// The words of both grammars that are written in capitals. An alias is
/// none of them, in any case of letters.
const KEY_WORDS: [&str; 21] = [
    "and", "as", "by", "count", "desc", "exists", "from", "in", "insert", "into", "is", "join",
    "limit", "null", "on", "or", "order", "select", "set", "update", "where",
];

/// The outcome of the directory, to the letter.
const OUTCOME: &str =
    "SELECT EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3) AS applied";

/// "The identifier is new", up to its parameter, to the letter.
const NEW: &str = "INSERT INTO directory_audit_event (event_id, occurred_at, event_type, \
                   actor_user_id, target_id, request_reference, detail) SELECT e.event_id, \
                   e.occurred_at, e.event_type, e.actor_user_id, e.target_id, \
                   e.request_reference, e.detail FROM directory_audit_event AS e \
                   WHERE e.event_id = ";

/// What the reader reads of the schema.
struct Facts {
    columns: Schema,
    /// The columns that are a key of their table by themselves.
    keys: Schema,
}

fn facts() -> Facts {
    let columns = schema();
    let connection = open();
    let strings = |sql: &str, parameter: &str| -> Vec<String> {
        let mut statement = connection.prepare(sql).unwrap();
        let rows = statement.query_map([parameter], |row| row.get(0));
        rows.unwrap().map(Result::unwrap).collect()
    };
    let keys = columns
        .keys()
        .map(|table| {
            let mut keys = BTreeSet::new();
            let primary = strings("SELECT name FROM pragma_table_info(?1) WHERE pk > 0", table);
            if let [only] = primary.as_slice() {
                keys.insert(only.clone());
            }
            let unique = "SELECT name FROM pragma_index_list(?1) WHERE \"unique\" = 1 AND \
                          partial = 0";
            for index in strings(unique, table) {
                let indexed = strings("SELECT name FROM pragma_index_info(?1)", &index);
                if let [only] = indexed.as_slice() {
                    keys.insert(only.clone());
                }
            }
            (table.clone(), keys)
        })
        .collect();
    Facts { columns, keys }
}

/// The type of an event, as a piece. No rule of a grammar asks for a word
/// with quotes, so it stands only where [`Parser::item`] looks for it.
const TYPE: Piece<'static> = Piece::Word("'type'");

/// The pieces of a text of a change: those of a reading statement, and the
/// type of an event.
fn change_pieces(sql: &str) -> Option<Vec<Piece<'_>>> {
    let parts: Vec<&str> = sql.split('\'').collect();
    if parts.len() % 2 == 0 {
        return None;
    }
    let is_text = |text: &str| !text.is_empty() && text.chars().all(in_name);
    let is_name = |text: &str| {
        text.starts_with(|c: char| c.is_ascii_lowercase()) && text.chars().all(in_name)
    };
    let mut found = Vec::new();
    for (index, part) in parts.into_iter().enumerate() {
        if index % 2 == 0 {
            found.extend(pieces(part)?);
        } else if is_text(part) {
            found.push(Piece::Text);
        } else if part
            .split_once('.')
            .is_some_and(|(left, right)| is_name(left) && is_name(right))
        {
            found.push(TYPE);
        } else {
            return None;
        }
    }
    Some(found)
}

enum Item<'a> {
    Reference(ColumnReference<'a>),
    Parameter(&'a str),
    Type,
    /// `json_object`, with its key and its value.
    Detail,
}

struct Guard<'a> {
    table: &'a str,
    event: &'a str,
}

struct Event<'a> {
    into: &'a str,
    names: Vec<&'a str>,
    items: Vec<Item<'a>>,
    from: &'a str,
    alias: &'a str,
    condition: Condition<'a>,
    guard: Option<Guard<'a>>,
}

enum Changing<'a> {
    Update {
        table: &'a str,
        sets: Vec<&'a str>,
        key: &'a str,
        parameter: &'a str,
        guard: Guard<'a>,
    },
    Insert {
        table: &'a str,
        names: Vec<&'a str>,
        values: usize,
        guard: Guard<'a>,
    },
}

struct Read<'a> {
    new: &'a str,
    event: Event<'a>,
    change: Changing<'a>,
}

impl<'a> Parser<'a> {
    /// One or more of something, separated by commas.
    fn list<T>(&mut self, one: impl Fn(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let mut found = vec![one(self)?];
        while self.takes(Piece::Sign(',')) {
            found.push(one(self)?);
        }
        Some(found)
    }

    fn parameter(&mut self) -> Option<&'a str> {
        match self.next()? {
            Piece::Parameter(number) => Some(number),
            _ => None,
        }
    }

    /// `INSERT INTO table ( name, … )`
    fn insert_into(&mut self) -> Option<(&'a str, Vec<&'a str>)> {
        self.word("INSERT")?;
        self.word("INTO")?;
        let table = self.table()?;
        self.sign('(')?;
        let names = self.list(Self::name)?;
        self.sign(')')?;
        Some((table, names))
    }

    /// A parameter or a text. No rule asks which, or what it says.
    fn plain(&mut self) -> Option<()> {
        matches!(self.next()?, Piece::Parameter(_) | Piece::Text).then_some(())
    }

    fn item(&mut self) -> Option<Item<'a>> {
        if self.takes(TYPE) {
            return Some(Item::Type);
        }
        if self.takes(Piece::Word("json_object")) {
            self.sign('(')?;
            self.expect(Piece::Text)?;
            self.sign(',')?;
            self.plain()?;
            self.sign(')')?;
            return Some(Item::Detail);
        }
        match self.peek()? {
            Piece::Parameter(_) => self.parameter().map(Item::Parameter),
            _ => self.reference().map(Item::Reference),
        }
    }

    fn guard(&mut self) -> Option<Guard<'a>> {
        self.word("EXISTS")?;
        self.sign('(')?;
        self.word("SELECT")?;
        self.word("1")?;
        self.word("FROM")?;
        let table = self.table()?;
        self.word("WHERE")?;
        self.word("event_id")?;
        self.sign('=')?;
        let event = self.parameter()?;
        self.sign(')')?;
        Some(Guard { table, event })
    }

    fn event(mut self) -> Option<Event<'a>> {
        let (into, names) = self.insert_into()?;
        self.word("SELECT")?;
        let items = self.list(Self::item)?;
        self.word("FROM")?;
        let from = self.table()?;
        self.word("AS")?;
        let alias = self.alias()?;
        self.word("WHERE")?;
        let mut condition = vec![self.test()?];
        let mut guard = None;
        while self.takes(Piece::Word("AND")) {
            if self.peek() == Some(Piece::Word("EXISTS")) {
                guard = Some(self.guard()?);
                break;
            }
            condition.push(self.test()?);
        }
        self.peek().is_none().then_some(Event {
            into,
            names,
            items,
            from,
            alias,
            condition,
            guard,
        })
    }

    fn changing(mut self) -> Option<Changing<'a>> {
        let changing = if self.takes(Piece::Word("UPDATE")) {
            let table = self.table()?;
            self.word("SET")?;
            let sets = self.list(|parser| {
                let name = parser.name()?;
                parser.sign('=')?;
                parser.plain()?;
                Some(name)
            })?;
            self.word("WHERE")?;
            let key = self.name()?;
            self.sign('=')?;
            let parameter = self.parameter()?;
            self.word("AND")?;
            let guard = self.guard()?;
            Changing::Update {
                table,
                sets,
                key,
                parameter,
                guard,
            }
        } else {
            let (table, names) = self.insert_into()?;
            self.word("SELECT")?;
            let values = self.list(Self::plain)?.len();
            self.word("WHERE")?;
            let guard = self.guard()?;
            Changing::Insert {
                table,
                names,
                values,
                guard,
            }
        };
        self.peek().is_none().then_some(changing)
    }
}

/// The parameter of a `new`, when the text is that of the handoff with a
/// parameter in the place of `?3`.
fn new_parameter(text: &str) -> Option<&str> {
    let number = text.strip_prefix(NEW)?.strip_prefix('?')?;
    let is_number = !number.is_empty()
        && !number.starts_with('0')
        && number.chars().all(|c| c.is_ascii_digit());
    is_number.then_some(number)
}

/// Rule 1: the list is steps of three and the outcome, and every text is a
/// sentence of its form.
fn sentences<'a>(texts: &[&'a str], plane: Plane) -> Option<Vec<Read<'a>>> {
    let (outcome, steps) = texts.split_last()?;
    if plane != Plane::Directory || *outcome != OUTCOME {
        return None;
    }
    if steps.is_empty() || steps.len() % 3 != 0 {
        return None;
    }
    steps
        .chunks(3)
        .map(|step| {
            let [new, event, change] = step else {
                return None;
            };
            Some(Read {
                new: new_parameter(new)?,
                event: Parser {
                    pieces: change_pieces(event)?,
                    at: 0,
                }
                .event()?,
                change: Parser {
                    pieces: change_pieces(change)?,
                    at: 0,
                }
                .changing()?,
            })
        })
        .collect()
}

/// Whether the names are columns of the table, each once.
fn columns_each_once(names: &[&str], table: &str, facts: &Facts) -> bool {
    let distinct: BTreeSet<&str> = names.iter().copied().collect();
    distinct.len() == names.len()
        && facts
            .columns
            .get(table)
            .is_some_and(|columns| names.iter().all(|name| columns.contains(*name)))
}

/// Rule 2.
fn names_of_a_step_are_sound(step: &Read<'_>, record: &str, facts: &Facts) -> bool {
    let event = &step.event;
    let every_column_of_the_record = event.into == record
        && columns_each_once(&event.names, record, facts)
        && facts
            .columns
            .get(record)
            .is_some_and(|columns| columns.len() == event.names.len())
        && event.items.len() == event.names.len();
    let every_item_stands_where_it_may =
        event.names.iter().zip(&event.items).all(|(name, item)| {
            matches!(item, Item::Type) == (*name == "event_type")
                && matches!(item, Item::Detail) == (*name == "detail")
        });
    let the_table_read_is_no_record =
        facts.columns.contains_key(event.from) && !AUDIT_RECORDS.contains(&event.from);
    let the_alias_is_free = !facts.columns.contains_key(event.alias)
        && !KEY_WORDS.contains(&event.alias.to_ascii_lowercase().as_str());

    let mut written: Vec<&ColumnReference<'_>> = event
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Reference(reference) => Some(reference),
            _ => None,
        })
        .collect();
    references(&event.condition, &mut written);
    let every_reference_names_a_column = written.iter().all(|reference| {
        reference.alias == Some(event.alias)
            && facts
                .columns
                .get(event.from)
                .is_some_and(|columns| columns.contains(reference.column))
    });

    let (table, names, values, guard) = match &step.change {
        Changing::Update {
            table,
            sets,
            key,
            guard,
            ..
        } => {
            if !facts
                .columns
                .get(*table)
                .is_some_and(|columns| columns.contains(*key))
            {
                return false;
            }
            (*table, sets.clone(), sets.len(), guard)
        }
        Changing::Insert {
            table,
            names,
            values,
            guard,
        } => (*table, names.clone(), *values, guard),
    };
    let the_change_is_sound = !AUDIT_RECORDS.contains(&table)
        && columns_each_once(&names, table, facts)
        && names.len() == values;
    let every_guard_reads_the_record =
        guard.table == record && event.guard.as_ref().is_none_or(|g| g.table == record);

    every_column_of_the_record
        && every_item_stands_where_it_may
        && the_table_read_is_no_record
        && the_alias_is_free
        && every_reference_names_a_column
        && the_change_is_sound
        && every_guard_reads_the_record
}

/// The key column and the key parameter of an event: the first test of its
/// condition, when it has the form `alias.column = parameter`.
fn event_key<'a>(event: &Event<'a>) -> Option<(&'a str, &'a str)> {
    match event.condition.first()? {
        Test::Compare(Value::Reference(left), '=', Value::Parameter(number))
            if left.alias == Some(event.alias) =>
        {
            Some((left.column, number))
        }
        _ => None,
    }
}

/// Rule 3.
fn a_step_is_keyed(step: &Read<'_>, facts: &Facts) -> bool {
    let is_key = |table: &str, column: &str| {
        facts
            .keys
            .get(table)
            .is_some_and(|keys| keys.contains(column))
    };
    let event = event_key(&step.event).is_some_and(|(column, _)| is_key(step.event.from, column));
    let change = match &step.change {
        Changing::Update {
            table, sets, key, ..
        } => is_key(table, key) && !sets.contains(key),
        Changing::Insert { .. } => true,
    };
    event && change
}

/// The parameter an event inserts into the column of this name.
fn inserted<'a>(event: &Event<'a>, column: &str) -> Option<&'a str> {
    let at = event.names.iter().position(|name| *name == column)?;
    match event.items.get(at)? {
        Item::Parameter(number) => Some(number),
        _ => None,
    }
}

/// Rule 4.
fn the_batch_holds(steps: &[Read<'_>]) -> bool {
    let mut events = BTreeSet::new();
    steps.iter().enumerate().all(|(position, step)| {
        let Some(event) = inserted(&step.event, "event_id") else {
            return false;
        };
        let Some((key, parameter)) = event_key(&step.event) else {
            return false;
        };
        let waits = if position == 0 {
            step.event.guard.is_none() && event == "3" && parameter == "1"
        } else {
            step.event.guard.as_ref().is_some_and(|g| g.event == "3")
        };
        let change = match &step.change {
            Changing::Update {
                table,
                key: changed,
                parameter: compared,
                guard,
                ..
            } => {
                *table == step.event.from
                    && *changed == key
                    && *compared == parameter
                    && guard.event == event
            }
            Changing::Insert { guard, .. } => guard.event == event,
        };
        step.new == event
            && events.insert(event)
            && inserted(&step.event, "occurred_at") == Some("2")
            && inserted(&step.event, "request_reference") == Some("4")
            && waits
            && change
    })
}

/// Judges the texts of a change, in the order in which they are run.
fn read_change(texts: &[&str], plane: Plane, facts: &Facts) -> Result<(), ChangeRule> {
    let steps = sentences(texts, plane).ok_or(ChangeRule::Grammar)?;
    let record = audit_record(plane).ok_or(ChangeRule::Grammar)?;
    if !steps
        .iter()
        .all(|step| names_of_a_step_are_sound(step, record, facts))
    {
        return Err(ChangeRule::Names);
    }
    if !steps.iter().all(|step| a_step_is_keyed(step, facts)) {
        return Err(ChangeRule::Key);
    }
    if !the_batch_holds(&steps) {
        return Err(ChangeRule::Batch);
    }
    Ok(())
}

/// The texts a change gives to the database that runs it.
fn run_texts(change: &Change) -> Vec<String> {
    change.texts().map(|(sql, _)| sql.to_owned()).collect()
}

fn judge(texts: &[String], plane: Plane, facts: &Facts) -> Result<(), ChangeRule> {
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    read_change(&texts, plane, facts)
}

#[test]
fn every_change_of_the_catalogue_passes() {
    let facts = facts();
    for change in sample_changes() {
        assert_eq!(
            judge(&run_texts(&change), change.plane(), &facts),
            Ok(()),
            "{}",
            change.name()
        );
    }
}

#[test]
fn the_reader_of_reading_statements_does_not_know_the_type_of_an_event() {
    let sql = "SELECT event_id AS event_id FROM directory_audit_event WHERE event_id = ?1 AND \
               event_type = 'session.ended'";
    assert_eq!(read(sql, "event_id", &schema()), Err(Rule::Grammar));
}

#[test]
fn a_key_is_a_primary_key_or_a_unique_column_by_itself() {
    let keys = facts().keys;
    let of = |table: &str| -> Vec<&str> { keys[table].iter().map(String::as_str).collect() };
    assert_eq!(of("session"), ["session_id", "token_digest"]);
    assert_eq!(of("app_user"), ["user_id"]);
    // The primary key of a membership has two columns, so neither is a key.
    assert!(of("membership").is_empty());
}

// --- what the reader refuses, and for which rule --------------------------

/// The guard of the event of the first step.
const G3: &str = "EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3)";

/// The texts of `session_end`, and those of `session_start`, by position.
const END_NEW: usize = 0;
const E: usize = 1;
const C: usize = 2;
const OUT: usize = 3;
const START_NEW: usize = 0;
const E1: usize = 1;
const C1: usize = 2;
const START_NEW2: usize = 3;
const E2: usize = 4;
const C2: usize = 5;

#[derive(Debug, Clone, Copy)]
enum Of {
    End,
    Start,
}

/// One change to one text.
#[derive(Debug, Clone)]
enum Edit {
    /// The one place where the first stands is written as the second.
    Swap(&'static str, &'static str),
    /// The text is this one.
    Text(String),
    /// The text ends with this as well.
    Append(String),
    /// The text ends before this.
    Cut(&'static str),
}

use Edit::{Append, Cut, Swap, Text};

/// An example: the rule it is refused for, the change, and the edits.
type Example = (ChangeRule, Of, Vec<(usize, Edit)>);

fn edited(text: &str, edit: &Edit) -> String {
    match edit {
        Swap(from, to) => {
            assert_eq!(text.matches(from).count(), 1, "{from:?} in {text:?}");
            text.replace(from, to)
        }
        Text(new) => new.clone(),
        Append(more) => format!("{text}{more}"),
        Cut(from) => {
            let (kept, _) = text
                .split_once(from)
                .unwrap_or_else(|| panic!("{from:?} in {text:?}"));
            kept.to_owned()
        }
    }
}

/// The texts of the two changes: of signing out, and of signing in with a
/// session.
fn real_texts(of: Of) -> Vec<String> {
    let change = match of {
        Of::End => session_end(&sample_end()),
        Of::Start => session_start(&sample_start(true)),
    };
    run_texts(&change)
}

fn refused(rule: ChangeRule, examples: &[Example]) {
    let facts = facts();
    for (expected, of, edits) in examples {
        assert_eq!(*expected, rule);
        let mut texts = real_texts(*of);
        for (at, edit) in edits {
            texts[*at] = edited(&texts[*at], edit);
        }
        assert_eq!(
            judge(&texts, Plane::Directory, &facts),
            Err(rule),
            "{of:?} {edits:?}\n{texts:#?}"
        );
    }
}

/// An example of one edit.
fn one(rule: ChangeRule, of: Of, at: usize, edit: Edit) -> Example {
    (rule, of, vec![(at, edit)])
}

#[test]
fn what_is_not_a_sentence_of_its_form_is_refused_for_grammar() {
    use ChangeRule::Grammar;
    let c = |edit| one(Grammar, Of::End, C, edit);
    let e = |edit| one(Grammar, Of::End, E, edit);
    let out = |edit| one(Grammar, Of::End, OUT, edit);
    let new = |edit| one(Grammar, Of::End, END_NEW, edit);
    let change = |text: &str| c(Text(text.replace("G3", G3)));
    let and_guard = " AND EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3)";
    let mut examples = vec![
        // The statement that changes.
        c(Swap(and_guard, "")),
        c(Swap("AND EXISTS", "OR EXISTS")),
        c(Swap(
            and_guard,
            " AND (EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3) OR ?2 IS NULL)",
        )),
        c(Swap("AND EXISTS", "AND NOT EXISTS")),
        c(Append(" OR ?1 IS NULL".to_owned())),
        c(Append(" AND ended_at IS NULL".to_owned())),
        c(Swap("token_digest = ?1 AND ", "")),
        c(Swap("token_digest = ?1", "token_digest > ?1")),
        c(Swap("token_digest = ?1", "token_digest = token_digest")),
        c(Swap("token_digest = ?1", "?1 = ?1")),
        c(Swap("token_digest = ?1", "token_digest IN ('a', 'b')")),
        c(Swap("event_id = ?3", "event_id = ?3 OR ?3 IS NULL")),
        c(Swap("event_id = ?3", "event_id > ?3")),
        c(Swap("event_id = ?3", "event_id = event_id")),
        c(Swap("event_id = ?3", "request_reference = ?3")),
        c(Swap(
            "FROM directory_audit_event",
            "FROM directory_audit_event AS e",
        )),
        c(Swap(G3, "EXISTS (SELECT 1)")),
        c(Swap("EXISTS (", "NOT EXISTS (")),
        c(Swap("UPDATE session", "UPDATE OR REPLACE session")),
        c(Swap("UPDATE session", "UPDATE session AS s")),
        c(Swap(
            " WHERE token_digest",
            " FROM app_user AS u WHERE token_digest",
        )),
        c(Swap("ended_at = ?2", "ended_at = started_at")),
        c(Swap("ended_at = ?2", "ended_at = (SELECT 1)")),
        c(Append(" RETURNING session_id".to_owned())),
        c(Append("; DELETE FROM session".to_owned())),
        c(Text(real_texts(Of::End)[C].to_lowercase())),
        // Other statements that change.
        change("DELETE FROM session WHERE token_digest = ?1 AND G3"),
        change("REPLACE INTO session (session_id) SELECT ?5 WHERE G3"),
        change("INSERT OR REPLACE INTO session (session_id) SELECT ?5 WHERE G3"),
        change("INSERT INTO session (session_id) VALUES (?5)"),
        change("INSERT INTO session (session_id) SELECT ?5"),
        change(
            "INSERT INTO session (session_id) SELECT ?5 WHERE G3 ON CONFLICT (session_id) \
             DO NOTHING",
        ),
        change("INSERT INTO session (session_id) SELECT s.session_id FROM session AS s WHERE G3"),
        change("INSERT INTO session SELECT ?5 WHERE G3"),
        // The event.
        e(Swap("INSERT INTO", "INSERT OR REPLACE INTO")),
        e(Swap("INSERT INTO", "REPLACE INTO")),
        e(Append(
            " ON CONFLICT (event_id) DO UPDATE SET detail = '{}'".to_owned(),
        )),
        e(Append(" ON CONFLICT DO NOTHING".to_owned())),
        e(Cut(" FROM session")),
        e(Cut(" WHERE")),
        e(Swap(
            " AS s WHERE",
            " AS s JOIN app_user AS u ON u.user_id = s.user_id WHERE",
        )),
        e(Swap(" AS s WHERE", " AS s, app_user AS u WHERE")),
        e(Swap("FROM session AS s", "FROM session s")),
        e(Swap("SELECT ?3,", "SELECT DISTINCT ?3,")),
        e(Swap("s.user_id,", "(SELECT user_id FROM app_user),")),
        e(Swap(
            "json_object('reason', 'signed_out')",
            "'{\"reason\":\"signed_out\"}'",
        )),
        e(Swap(
            "json_object('reason', 'signed_out')",
            "json_object('reason', s.token_digest)",
        )),
        e(Swap(
            "json_object('reason', 'signed_out')",
            "json_object(?1, 'signed_out')",
        )),
        e(Swap(
            "json_object('reason', 'signed_out')",
            "json_group_array(s.token_digest)",
        )),
        e(Swap("'session.ended'", "'session ended'")),
        e(Append(" UNION SELECT ?3".to_owned())),
        e(Append(" LIMIT ?5".to_owned())),
        e(Swap(
            "WHERE s.token_digest",
            "WHERE EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3) AND \
             s.token_digest",
        )),
        e(Append(format!(" AND {G3} AND s.ended_at IS NULL"))),
        one(
            Grammar,
            Of::Start,
            E2,
            Swap(
                "(s.session_id > ?5 OR ?5 > s.session_id)",
                "s.session_id <> ?5",
            ),
        ),
        // The outcome.
        out(Text("SELECT 1 AS applied".to_owned())),
        out(Swap("?3", "?1")),
        out(Swap("SELECT EXISTS", "SELECT NOT EXISTS")),
        out(Swap("AS applied", "AS done")),
        // "The identifier is new".
        new(Swap("INSERT INTO", "INSERT OR IGNORE INTO")),
        new(Append(" AND e.occurred_at = ?2".to_owned())),
        new(Swap("e.event_id = ?3", "e.event_id > ?3")),
        new(Swap("FROM directory_audit_event AS e", "FROM session AS e")),
        new(Text(real_texts(Of::End)[E].clone())),
    ];
    // Not in the handoff's list: a parameter that begins with zero.
    examples.push(new(Swap("e.event_id = ?3", "e.event_id = ?03")));
    refused(Grammar, &examples);
}

#[test]
fn a_list_that_is_no_steps_and_an_outcome_is_refused_for_grammar() {
    let facts = facts();
    let texts = real_texts(Of::End);
    let grammar = Err(ChangeRule::Grammar);
    // No step at all, one text too few, one too many, and no text.
    assert_eq!(judge(&texts[OUT..], Plane::Directory, &facts), grammar);
    assert_eq!(judge(&texts[E..], Plane::Directory, &facts), grammar);
    let mut too_many = texts.clone();
    too_many.insert(OUT, texts[C].clone());
    assert_eq!(judge(&too_many, Plane::Directory, &facts), grammar);
    assert_eq!(judge(&[], Plane::Directory, &facts), grammar);
    // The data plane has no audit record, so it has no change.
    assert_eq!(judge(&texts, Plane::Data, &facts), grammar);
}

#[test]
fn what_names_something_wrongly_is_refused_for_names() {
    use ChangeRule::Names;
    let c = |edit| one(Names, Of::End, C, edit);
    let e = |edit| one(Names, Of::End, E, edit);
    let change = |text: &str| c(Text(text.replace("G3", G3)));
    let examples = vec![
        e(Swap(
            "INSERT INTO directory_audit_event",
            "INSERT INTO session",
        )),
        (
            Names,
            Of::End,
            vec![
                (E, Swap("request_reference, detail)", "detail)")),
                (E, Swap("?4, json_object", "json_object")),
            ],
        ),
        e(Swap("FROM session AS s", "FROM directory_audit_event AS s")),
        e(Swap("s.user_id", "s.token_digest_x")),
        e(Swap("s.user_id", "u.user_id")),
        e(Swap("s.user_id", "user_id")),
        e(Swap(
            "'session.ended', s.user_id",
            "s.user_id, 'session.ended'",
        )),
        e(Swap("s.ended_at IS NULL", "s.ended IS NULL")),
        change("UPDATE directory_audit_event SET occurred_at = ?2 WHERE event_id = ?1 AND G3"),
        change("INSERT INTO directory_audit_event (event_id) SELECT ?1 WHERE G3"),
        c(Swap("ended_at = ?2", "ended = ?2")),
        c(Swap("ended_at = ?2,", "ended_at = ?2, ended_at = ?2,")),
        c(Swap("UPDATE session", "UPDATE sessions")),
        c(Swap("FROM directory_audit_event", "FROM session")),
        change("INSERT INTO session (session_id, user_id) SELECT ?5 WHERE G3"),
        // Not in the handoff's list: an alias that is a table or a key word,
        // and a key of an update that is no column.
        e(Text(
            real_texts(Of::End)[E]
                .replace("s.", "app_user.")
                .replace("AS s ", "AS app_user "),
        )),
        (
            Names,
            Of::Start,
            vec![(
                E1,
                Text(
                    real_texts(Of::Start)[E1]
                        .replace("u.", "where.")
                        .replace("AS u ", "AS where "),
                ),
            )],
        ),
        c(Swap("WHERE token_digest", "WHERE token")),
        // Nor these. In each, one thing is wrong, and nothing else of the
        // reader would refuse it.
        // Where a type and an object may stand, each way.
        e(Swap("s.user_id", "json_object('a', ?1)")),
        e(Swap("json_object('reason', 'signed_out')", "?5")),
        e(Swap("s.user_id", "'session.ended'")),
        e(Swap("'session.ended'", "?5")),
        // One item more than names, and one fewer.
        e(Swap("'signed_out')", "'signed_out'), ?4")),
        e(Swap(", json_object('reason', 'signed_out')", "")),
        // A column named twice, and one that the record does not have.
        e(Swap("actor_user_id", "target_id")),
        e(Swap("actor_user_id", "actor")),
        // One value more than names.
        change("INSERT INTO session (session_id) SELECT ?5, ?6 WHERE G3"),
        (
            Names,
            Of::End,
            vec![
                (
                    E,
                    Text(
                        "INSERT INTO directory_audit_event (event_id, occurred_at, event_type, \
                         actor_user_id, target_id, request_reference, detail) \
                         SELECT ?3, ?2, 'session.ended', s.actor_user_id, s.target_id, ?4, \
                         json_object('reason', 'signed_out') \
                         FROM directory_audit_event AS s WHERE s.event_id = ?1"
                            .to_owned(),
                    ),
                ),
                (
                    C,
                    Text(format!(
                        "INSERT INTO session (session_id) SELECT ?5 WHERE {G3}"
                    )),
                ),
            ],
        ),
        one(
            Names,
            Of::Start,
            E2,
            Swap("FROM directory_audit_event WHERE", "FROM session WHERE"),
        ),
    ];
    refused(Names, &examples);
}

#[test]
fn what_is_not_keyed_by_a_key_is_refused_for_key() {
    use ChangeRule::Key;
    let c = |edit| one(Key, Of::End, C, edit);
    let e = |edit| one(Key, Of::End, E, edit);
    let key = "s.token_digest = ?1";
    let examples = vec![
        e(Swap(
            "s.token_digest = ?1 AND s.ended_at IS NULL",
            "s.ended_at IS NULL AND s.token_digest = ?1",
        )),
        e(Swap(key, "s.user_id = ?1")),
        e(Swap(key, "s.token_digest > ?1")),
        e(Swap(key, "s.token_digest = s.token_digest")),
        e(Swap(key, "s.token_digest = 'abc'")),
        e(Swap(key, "?1 = s.token_digest")),
        e(Swap(key, "(s.token_digest = ?1 OR s.ended_at IS NULL)")),
        c(Swap("token_digest = ?1", "user_id = ?1")),
        c(Swap("token_digest = ?1", "sign_in_method = ?1")),
        c(Swap("ended_at = ?2", "token_digest = ?2")),
    ];
    refused(Key, &examples);
}

#[test]
fn what_does_not_tie_a_step_to_its_event_is_refused_for_batch() {
    use ChangeRule::Batch;
    let end = |at, edit| one(Batch, Of::End, at, edit);
    let start = |at, edit| one(Batch, Of::Start, at, edit);
    let start_texts = real_texts(Of::Start);
    let examples = vec![
        end(END_NEW, Swap("e.event_id = ?3", "e.event_id = ?4")),
        start(START_NEW2, Swap("?9", "?3")),
        (
            Batch,
            Of::Start,
            vec![
                (START_NEW, Text(start_texts[START_NEW2].clone())),
                (START_NEW2, Text(start_texts[START_NEW].clone())),
            ],
        ),
        end(C, Swap("event_id = ?3", "event_id = ?4")),
        end(C, Swap("token_digest = ?1", "token_digest = ?4")),
        end(C, Swap("token_digest = ?1", "session_id = ?1")),
        end(E, Swap("SELECT ?3,", "SELECT ?4,")),
        end(E, Swap("?3, ?2,", "?3, ?4,")),
        end(E, Swap("s.session_id, ?4,", "s.session_id, ?3,")),
        end(E, Swap("SELECT ?3,", "SELECT s.session_id,")),
        (
            Batch,
            Of::End,
            vec![
                (E, Swap("s.token_digest = ?1", "s.token_digest = ?4")),
                (C, Swap("token_digest = ?1", "token_digest = ?4")),
            ],
        ),
        end(E, Append(format!(" AND {G3}"))),
        start(
            E2,
            Swap(
                " AND EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3)",
                "",
            ),
        ),
        start(E2, Swap("event_id = ?3", "event_id = ?9")),
        start(E2, Swap("SELECT ?9,", "SELECT ?3,")),
        start(C2, Swap("event_id = ?9", "event_id = ?3")),
        start(C1, Swap("event_id = ?3", "event_id = ?9")),
        start(C2, Swap("token_digest = ?10", "token_digest = ?6")),
        start(E1, Swap("u.user_id = ?1", "u.user_id = ?5")),
        // Not in the handoff's list. A first event that is not that of `?3`,
        // although the whole step agrees on its identifier: the outcome asks
        // for `?3`, and an applied change would be reported as none.
        (
            Batch,
            Of::End,
            vec![
                (END_NEW, Swap("e.event_id = ?3", "e.event_id = ?9")),
                (E, Swap("SELECT ?3,", "SELECT ?9,")),
                (C, Swap("event_id = ?3", "event_id = ?9")),
            ],
        ),
        // Two events of one identifier, in a step that agrees with itself.
        (
            Batch,
            Of::Start,
            vec![
                (START_NEW2, Swap("?9", "?3")),
                (E2, Swap("SELECT ?9,", "SELECT ?3,")),
                (C2, Swap("event_id = ?9", "event_id = ?3")),
            ],
        ),
        // A change of another table than the one its event was decided on.
        (
            Batch,
            Of::End,
            vec![
                (
                    E,
                    Swap("s.user_id, s.session_id", "s.tenant_id, s.tenant_id"),
                ),
                (
                    E,
                    Swap(
                        "session AS s WHERE s.token_digest = ?1 AND s.ended_at IS NULL \
                         AND s.expires_at > ?2",
                        "tenant_space AS s WHERE s.tenant_id = ?1",
                    ),
                ),
                (
                    C,
                    Text(format!(
                        "UPDATE tenant SET status = 'suspended' WHERE tenant_id = ?1 AND {G3}"
                    )),
                ),
            ],
        ),
    ];
    refused(Batch, &examples);
}
