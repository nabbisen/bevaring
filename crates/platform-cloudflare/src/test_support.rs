//! Helpers shared by the tests of this crate: the schema on SQLite, a
//! database that runs queries of the catalogue, and a world of two tenants.

use std::collections::BTreeMap;
use std::path::PathBuf;

use bevaring_backend::ports::PortError;
use bevaring_backend::testing::{MemoryStore, TenantData};
use bevaring_core::access::{AccountScope, Membership, Principal, Role, TenantRef, TenantScope};
use bevaring_core::account::Account;
use bevaring_core::evidence::{
    Priority, Source, SourceKind, SupportTicket, Touchpoint, TouchpointKind,
};
use bevaring_core::id::{AccountId, SourceId, TenantId, TicketId, TouchpointId, UserId};
use bevaring_core::session::TokenDigest;
use bevaring_core::time::Timestamp;
use bevaring_core::uuid::Uuid;
use rusqlite::types::{Value as SqlValue, ValueRef};
use rusqlite::{Connection, params};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::sql::{Change, Param, Query};
use crate::store::{ChangeDatabase, Database};

/// The migration files in the order they are applied: file name and text.
pub(crate) fn migrations() -> Vec<(String, String)> {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../migrations");
    let mut files: Vec<(String, String)> = std::fs::read_dir(&directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "sql"))
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(&path).unwrap())
        })
        .collect();
    files.sort();
    assert!(
        !files.is_empty(),
        "no migration found in {}",
        directory.display()
    );
    files
}

/// The plane of every table, read from the `-- plane:` comment that
/// precedes its `CREATE TABLE`.
pub(crate) fn table_planes() -> BTreeMap<String, String> {
    let mut planes = BTreeMap::new();
    for (file, text) in migrations() {
        let mut plane: Option<String> = None;
        for line in text.lines().map(str::trim) {
            if let Some(name) = line.strip_prefix("-- plane:") {
                plane = Some(name.trim().to_owned());
            } else if let Some(rest) = line.strip_prefix("CREATE TABLE ") {
                let table: String = rest
                    .chars()
                    .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
                    .collect();
                let plane = plane
                    .take()
                    .unwrap_or_else(|| panic!("{file}: table {table} has no `-- plane:` comment"));
                assert!(
                    ["directory", "reference", "data"].contains(&plane.as_str()),
                    "{file}: table {table} has the unknown plane {plane:?}"
                );
                planes.insert(table, plane);
            } else if !line.starts_with("--") && !line.is_empty() {
                plane = None;
            }
        }
    }
    planes
}

/// The tables of one plane.
pub(crate) fn tables_of(plane: &str) -> Vec<String> {
    table_planes()
        .into_iter()
        .filter(|(_, p)| p == plane)
        .map(|(table, _)| table)
        .collect()
}

/// An empty in-memory database with every migration applied and foreign
/// keys enforced, as D1 enforces them.
pub(crate) fn open() -> Connection {
    let connection = Connection::open_in_memory().unwrap();
    connection
        .pragma_update(None, "foreign_keys", true)
        .unwrap();
    for (name, text) in migrations() {
        connection
            .execute_batch(&text)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
    connection
}

/// A SQLite database that runs queries of the catalogue and delivers rows
/// as D1 does: as objects keyed by column name.
pub(crate) struct Sqlite {
    pub(crate) connection: Connection,
}

/// Runs one text with its values and delivers its rows as D1 does: as
/// objects keyed by column name.
pub(crate) fn run(
    connection: &Connection,
    name: &str,
    sql: &str,
    parameters: &[Param],
) -> rusqlite::Result<Vec<Value>> {
    let mut statement = connection.prepare(sql)?;
    let names: Vec<String> = statement.column_names().map(str::to_owned).collect();
    let parameters = parameters.iter().map(|parameter| match parameter {
        Param::Null => SqlValue::Null,
        Param::Text(text) => SqlValue::Text(text.clone()),
        Param::Integer(value) => SqlValue::Integer(*value),
    });
    let mut rows = statement.query(rusqlite::params_from_iter(parameters))?;
    let mut result = Vec::new();
    while let Some(row) = rows.next()? {
        let mut object = serde_json::Map::new();
        for (index, column) in names.iter().enumerate() {
            let value = match row.get_ref(index)? {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(integer) => Value::from(integer),
                ValueRef::Real(real) => Value::from(real),
                ValueRef::Text(text) => Value::from(String::from_utf8(text.to_vec()).unwrap()),
                ValueRef::Blob(_) => panic!("{name}: column {column} is a blob"),
            };
            assert!(
                object.insert(column.clone(), value).is_none(),
                "{name}: two result columns are named {column}"
            );
        }
        result.push(Value::Object(object));
    }
    Ok(result)
}

/// The rows of a statement, read into their row type.
pub(crate) fn typed<R: DeserializeOwned>(
    name: &str,
    rows: Vec<Value>,
) -> Result<Vec<R>, PortError> {
    rows.into_iter()
        .map(|row| {
            serde_json::from_value(row)
                .map_err(|error| PortError::InvalidRecord(format!("{name}: {error}")))
        })
        .collect()
}

impl Sqlite {
    /// The rows of a query as JSON objects.
    pub(crate) fn json_rows(&self, query: &Query) -> Vec<Value> {
        run(
            &self.connection,
            query.name(),
            query.sql(),
            query.parameters(),
        )
        .unwrap_or_else(|error| panic!("{}: {error}", query.name()))
    }

    /// The texts of a change, one after the other, and the rows of the last.
    fn texts_of(&self, change: &Change) -> rusqlite::Result<Vec<Value>> {
        let mut rows = Vec::new();
        for (sql, parameters) in change.texts() {
            rows = run(&self.connection, change.name(), sql, parameters)?;
        }
        Ok(rows)
    }
}

impl Database for Sqlite {
    async fn rows<R: DeserializeOwned>(&self, query: &Query) -> Result<Vec<R>, PortError> {
        typed(query.name(), self.json_rows(query))
    }
}

impl ChangeDatabase for Sqlite {
    async fn apply<R: DeserializeOwned>(&self, change: &Change) -> Result<Vec<R>, PortError> {
        let failed =
            |error: rusqlite::Error| PortError::Unavailable(format!("{}: {error}", change.name()));
        // A savepoint is a transaction when no other is open, and one inside
        // another when a test opened one around the change.
        self.connection
            .execute_batch("SAVEPOINT change")
            .map_err(failed)?;
        let rows = self.texts_of(change);
        let end = if rows.is_ok() {
            "RELEASE change"
        } else {
            "ROLLBACK TO change; RELEASE change"
        };
        self.connection.execute_batch(end).map_err(failed)?;
        typed(change.name(), rows.map_err(failed)?)
    }
}

impl Database for &Sqlite {
    async fn rows<R: DeserializeOwned>(&self, query: &Query) -> Result<Vec<R>, PortError> {
        Sqlite::rows(self, query).await
    }
}

impl ChangeDatabase for &Sqlite {
    async fn apply<R: DeserializeOwned>(&self, change: &Change) -> Result<Vec<R>, PortError> {
        Sqlite::apply(self, change).await
    }
}

// --- generated sequences ---------------------------------------------------

/// A fixed linear congruential sequence: the same numbers in every run.
pub(crate) struct Sequence(u64);

impl Sequence {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// A number below `bound`, which is not zero.
    pub(crate) fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap() % bound
    }

    pub(crate) fn chance(&mut self, of: usize) -> bool {
        self.below(of) == 0
    }
}

/// The identifier of a kind with a number.
pub(crate) fn numbered<T: core::str::FromStr>(kind: u32, number: u64) -> T
where
    T::Err: core::fmt::Debug,
{
    format!("{kind:08x}-0000-7000-8000-{number:012x}")
        .parse()
        .unwrap()
}

/// The token digest with a number.
pub(crate) fn digest_of(number: u64) -> TokenDigest {
    format!("{number:064x}").parse().unwrap()
}

// --- loading records -------------------------------------------------------

pub(crate) fn insert_tenant(connection: &Connection, tenant: &TenantRef, status: &str) {
    connection
        .execute(
            "INSERT INTO tenant (tenant_id, slug, display_name, default_locale, status, created_at) \
             VALUES (?1, ?2, ?3, 'en', ?4, 0)",
            params![tenant.id.to_string(), tenant.slug.as_str(), tenant.display_name, status],
        )
        .unwrap();
}

pub(crate) fn insert_user(connection: &Connection, user: UserId, name: &str, status: &str) {
    connection
        .execute(
            "INSERT INTO app_user (user_id, display_name, status, created_at) VALUES (?1, ?2, ?3, 0)",
            params![user.to_string(), name, status],
        )
        .unwrap();
}

pub(crate) fn insert_membership(
    connection: &Connection,
    tenant: TenantId,
    user: UserId,
    role: &str,
    account_scope: &str,
    status: &str,
) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO membership (tenant_id, user_id, role, account_scope, status, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, 0)",
        params![
            tenant.to_string(),
            user.to_string(),
            role,
            account_scope,
            status
        ],
    )
}

pub(crate) fn insert_tenant_space(connection: &Connection, tenant: TenantId) {
    connection
        .execute(
            "INSERT INTO tenant_space (tenant_id, created_at) VALUES (?1, 0)",
            params![tenant.to_string()],
        )
        .unwrap();
}

pub(crate) fn insert_account(
    connection: &Connection,
    tenant: TenantId,
    account: &Account,
) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO account (tenant_id, account_id, name, owner_user_id, created_at) \
         VALUES (?1, ?2, ?3, ?4, 0)",
        params![
            tenant.to_string(),
            account.id.to_string(),
            account.name,
            account.owner.map(|owner| owner.to_string())
        ],
    )
}

pub(crate) fn insert_source(
    connection: &Connection,
    tenant: TenantId,
    source: &Source,
) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO source (tenant_id, source_id, kind, display_name, last_received_at, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, 0)",
        params![
            tenant.to_string(),
            source.id.to_string(),
            source.kind.key(),
            source.display_name,
            source.last_received_at.map(Timestamp::unix_millis)
        ],
    )
}

pub(crate) fn insert_ticket(
    connection: &Connection,
    tenant: TenantId,
    ticket: &SupportTicket,
) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO support_ticket (tenant_id, ticket_id, account_id, source_id, external_ref, \
                                     subject, priority, opened_at, resolved_at, received_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            tenant.to_string(),
            ticket.id.to_string(),
            ticket.account.map(|account| account.to_string()),
            ticket.source.to_string(),
            ticket.external_ref,
            ticket.subject,
            ticket.priority.key(),
            ticket.opened_at.unix_millis(),
            ticket.resolved_at.map(Timestamp::unix_millis),
            ticket.received_at.unix_millis()
        ],
    )
}

pub(crate) fn insert_touchpoint(
    connection: &Connection,
    tenant: TenantId,
    touchpoint: &Touchpoint,
) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO touchpoint (tenant_id, touchpoint_id, account_id, source_id, kind, \
                                 occurred_at, received_at, summary, ticket_id) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            tenant.to_string(),
            touchpoint.id.to_string(),
            touchpoint.account.map(|account| account.to_string()),
            touchpoint.source.to_string(),
            touchpoint.kind.key(),
            touchpoint.occurred_at.unix_millis(),
            touchpoint.received_at.unix_millis(),
            touchpoint.summary,
            touchpoint.ticket.map(|ticket| ticket.to_string())
        ],
    )
}

/// Writes the records of one tenant into the data plane.
pub(crate) fn load(connection: &Connection, tenant: TenantId, data: &TenantData) {
    insert_tenant_space(connection, tenant);
    for source in &data.sources {
        insert_source(connection, tenant, source).unwrap();
    }
    for account in &data.accounts {
        insert_account(connection, tenant, account).unwrap();
    }
    for ticket in &data.tickets {
        insert_ticket(connection, tenant, ticket).unwrap();
    }
    for touchpoint in &data.touchpoints {
        insert_touchpoint(connection, tenant, touchpoint).unwrap();
    }
}

// --- a world of two tenants ------------------------------------------------

/// The instant the world is described relative to.
pub(crate) const NOW: i64 = 1_800_000_000_000;

const DAY: i64 = 86_400_000;

/// An instant a number of days before [`NOW`].
pub(crate) fn ago(days: i64) -> Timestamp {
    Timestamp::from_unix_millis(NOW - days * DAY)
}

/// Identifiers of tenant alpha start with `aaaaaaaa`, those of beta with
/// `bbbbbbbb`, and those that exist in **both** tenants with `cccccccc`.
fn uuid(prefix: u32, n: u16) -> Uuid {
    Uuid::from_u128(
        (u128::from(prefix) << 96) | (0x7000_u128 << 64) | (0x8000_u128 << 48) | u128::from(n),
    )
}

const A: u32 = 0xaaaa_aaaa;
const B: u32 = 0xbbbb_bbbb;
const SHARED: u32 = 0xcccc_cccc;

/// The marker every text of tenant beta carries.
pub(crate) const BETA_MARKER: &str = "BETA";
/// The prefix of every identifier that exists in tenant beta only.
pub(crate) const BETA_ID_PREFIX: &str = "bbbbbbbb-";

pub(crate) fn alpha() -> TenantRef {
    TenantRef {
        id: TenantId::from_uuid(uuid(A, 0)),
        slug: "alpha".parse().unwrap(),
        display_name: "Alpha".to_owned(),
    }
}

pub(crate) fn beta() -> TenantRef {
    TenantRef {
        id: TenantId::from_uuid(uuid(B, 0)),
        slug: "beta".parse().unwrap(),
        display_name: "BETA Beta".to_owned(),
    }
}

/// A manager, a member of both tenants.
pub(crate) fn manager() -> UserId {
    UserId::from_uuid(uuid(SHARED, 0x101))
}

/// A customer success manager, a member of both tenants, who owns accounts
/// in both.
pub(crate) fn csm() -> UserId {
    UserId::from_uuid(uuid(SHARED, 0x102))
}

/// Builds a scope the way the application does: through a principal.
pub(crate) fn scope(
    user: UserId,
    tenant: &TenantRef,
    role: Role,
    account_scope: AccountScope,
) -> TenantScope {
    Principal::from_directory(
        user,
        "Person".to_owned(),
        vec![Membership {
            tenant: tenant.clone(),
            role,
            account_scope,
        }],
    )
    .scope_for(&tenant.slug)
    .unwrap()
}

/// The scopes of one tenant that the tests exercise: everything, and the
/// accounts assigned to the customer success manager.
pub(crate) fn scopes(tenant: &TenantRef) -> Vec<TenantScope> {
    vec![
        scope(manager(), tenant, Role::CsManager, AccountScope::All),
        scope(csm(), tenant, Role::Csm, AccountScope::Assigned),
    ]
}

fn account(prefix: u32, n: u16, name: &str, owner: Option<UserId>) -> Account {
    Account {
        id: AccountId::from_uuid(uuid(prefix, n)),
        name: name.to_owned(),
        owner,
    }
}

fn source(prefix: u32, n: u16, name: &str, last_received_at: Option<Timestamp>) -> Source {
    Source {
        id: SourceId::from_uuid(uuid(prefix, n)),
        kind: SourceKind::Demonstration,
        display_name: name.to_owned(),
        last_received_at,
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "a test fixture that names every varied field"
)]
fn ticket(
    prefix: u32,
    n: u16,
    linked: Option<AccountId>,
    source: SourceId,
    subject: &str,
    priority: Priority,
    opened_days_ago: i64,
    resolved_days_ago: Option<i64>,
) -> SupportTicket {
    SupportTicket {
        id: TicketId::from_uuid(uuid(prefix, n)),
        account: linked,
        source,
        external_ref: format!("REF-{n}"),
        subject: subject.to_owned(),
        priority,
        opened_at: ago(opened_days_ago),
        resolved_at: resolved_days_ago.map(ago),
        received_at: ago(opened_days_ago),
    }
}

fn touchpoint(
    prefix: u32,
    n: u16,
    linked: Option<AccountId>,
    source: SourceId,
    summary: &str,
    days_ago: i64,
) -> Touchpoint {
    Touchpoint {
        id: TouchpointId::from_uuid(uuid(prefix, n)),
        account: linked,
        source,
        kind: TouchpointKind::Meeting,
        occurred_at: ago(days_ago),
        received_at: ago(days_ago),
        summary: summary.to_owned(),
        ticket: None,
    }
}

/// The records of tenant alpha.
///
/// Three ordinary accounts, and one whose identifier also exists in beta.
pub(crate) fn alpha_data() -> TenantData {
    let src = SourceId::from_uuid(uuid(SHARED, 0x500));
    let kita = AccountId::from_uuid(uuid(A, 0x1));
    let aozora = AccountId::from_uuid(uuid(A, 0x2));
    let both = AccountId::from_uuid(uuid(SHARED, 0x9));
    TenantData {
        accounts: vec![
            account(A, 0x1, "Kita Robotics", Some(csm())),
            account(A, 0x2, "Aozora Logistics", Some(manager())),
            account(A, 0x3, "Minato Retail", None),
            account(SHARED, 0x9, "Sakura Shared", Some(csm())),
        ],
        sources: vec![
            source(SHARED, 0x500, "Alpha support desk", Some(ago(1))),
            source(A, 0x501, "Alpha archive", None),
        ],
        tickets: vec![
            ticket(
                A,
                0x11,
                Some(kita),
                src,
                "Login fails",
                Priority::High,
                40,
                None,
            ),
            ticket(
                A,
                0x12,
                Some(kita),
                src,
                "Export is slow",
                Priority::Urgent,
                10,
                None,
            ),
            ticket(
                A,
                0x13,
                Some(kita),
                src,
                "Sync stopped",
                Priority::High,
                6,
                None,
            ),
            ticket(
                A,
                0x14,
                Some(kita),
                src,
                "Invoice wrong",
                Priority::High,
                2,
                None,
            ),
            ticket(
                A,
                0x15,
                Some(kita),
                src,
                "Question",
                Priority::Normal,
                2,
                None,
            ),
            ticket(
                A,
                0x16,
                Some(kita),
                src,
                "Old outage",
                Priority::Urgent,
                60,
                Some(30),
            ),
            ticket(
                A,
                0x17,
                Some(kita),
                src,
                "Recent outage",
                Priority::Urgent,
                20,
                Some(3),
            ),
            ticket(
                A,
                0x18,
                Some(aozora),
                src,
                "Report broken",
                Priority::High,
                30,
                None,
            ),
            ticket(
                A,
                0x19,
                None,
                src,
                "Unknown sender",
                Priority::Urgent,
                3,
                None,
            ),
            ticket(
                SHARED,
                0x20,
                Some(both),
                src,
                "Shared account issue",
                Priority::High,
                5,
                None,
            ),
        ],
        touchpoints: vec![
            touchpoint(A, 0x31, Some(kita), src, "Quarterly review", 10),
            touchpoint(A, 0x32, Some(kita), src, "Escalation call", 2),
            touchpoint(A, 0x33, Some(aozora), src, "Onboarding", 5),
            touchpoint(A, 0x34, None, src, "Unmatched meeting", 1),
            touchpoint(SHARED, 0x35, Some(both), src, "Shared account meeting", 4),
        ],
    }
}

/// The records of tenant beta. Every text carries [`BETA_MARKER`].
///
/// Beta reuses identifiers of alpha on purpose: an account, a source, a
/// ticket and a touchpoint exist in both tenants with the same identifier
/// and different content. The same user owns accounts in both.
pub(crate) fn beta_data() -> TenantData {
    let src = SourceId::from_uuid(uuid(SHARED, 0x500));
    let hinode = AccountId::from_uuid(uuid(B, 0x1));
    let both = AccountId::from_uuid(uuid(SHARED, 0x9));
    TenantData {
        accounts: vec![
            account(B, 0x1, "BETA Hinode Foods", Some(csm())),
            account(B, 0x2, "BETA Yamabuki Trading", None),
            account(SHARED, 0x9, "BETA Shared", Some(csm())),
        ],
        sources: vec![source(SHARED, 0x500, "BETA support desk", Some(ago(9)))],
        tickets: vec![
            ticket(
                B,
                0x11,
                Some(hinode),
                src,
                "BETA one",
                Priority::High,
                5,
                None,
            ),
            ticket(
                B,
                0x12,
                Some(hinode),
                src,
                "BETA two",
                Priority::Urgent,
                4,
                None,
            ),
            ticket(
                B,
                0x13,
                Some(both),
                src,
                "BETA on shared",
                Priority::High,
                3,
                None,
            ),
            ticket(
                B,
                0x14,
                None,
                src,
                "BETA unlinked one",
                Priority::High,
                3,
                None,
            ),
            ticket(
                B,
                0x15,
                None,
                src,
                "BETA unlinked two",
                Priority::High,
                2,
                None,
            ),
            ticket(
                SHARED,
                0x20,
                Some(both),
                src,
                "BETA same ticket id",
                Priority::Urgent,
                1,
                None,
            ),
        ],
        touchpoints: vec![
            touchpoint(B, 0x31, Some(hinode), src, "BETA meeting", 1),
            touchpoint(B, 0x32, Some(both), src, "BETA shared meeting", 2),
            touchpoint(SHARED, 0x35, Some(both), src, "BETA same touchpoint id", 3),
        ],
    }
}

/// Every account identifier of both tenants, for probing.
pub(crate) fn every_account() -> Vec<AccountId> {
    let mut ids: Vec<AccountId> = alpha_data()
        .accounts
        .into_iter()
        .chain(beta_data().accounts)
        .map(|account| account.id)
        .collect();
    ids.push(AccountId::from_uuid(uuid(A, 0xfff)));
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Which tenants a world holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tenants {
    /// Alpha only.
    Alpha,
    /// Beta only.
    Beta,
    /// Both.
    Both,
}

/// The same records in SQLite and in the in-memory store.
pub(crate) struct World {
    pub(crate) sqlite: Sqlite,
    pub(crate) memory: MemoryStore,
}

/// Builds a world, with its directory and the records of the chosen tenants.
pub(crate) fn world(tenants: Tenants) -> World {
    let connection = open();
    let mut memory = MemoryStore::new();

    insert_tenant(&connection, &alpha(), "active");
    insert_tenant(&connection, &beta(), "active");
    insert_user(&connection, manager(), "Manager", "active");
    insert_user(&connection, csm(), "Customer success manager", "active");
    for tenant in [alpha(), beta()] {
        insert_membership(
            &connection,
            tenant.id,
            manager(),
            "cs_manager",
            "all",
            "active",
        )
        .unwrap();
        insert_membership(&connection, tenant.id, csm(), "csm", "assigned", "active").unwrap();
    }

    if matches!(tenants, Tenants::Alpha | Tenants::Both) {
        load(&connection, alpha().id, &alpha_data());
        *memory.tenant_mut(alpha().id) = alpha_data();
    }
    if matches!(tenants, Tenants::Beta | Tenants::Both) {
        load(&connection, beta().id, &beta_data());
        *memory.tenant_mut(beta().id) = beta_data();
    }
    World {
        sqlite: Sqlite { connection },
        memory,
    }
}
