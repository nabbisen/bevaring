//! The statement catalogue.
//!
//! Every SQL statement of Bevaring is a constant of this module, and a
//! [`Query`] (a statement with its parameters) can be built only by the
//! functions of this module. A statement belongs to one plane:
//!
//! - a **directory** statement reads the control plane and never names a
//!   table of the data plane;
//! - a **data** statement reads the records of one tenant. Its
//!   query is built from a [`TenantScope`], its first parameter `?1` is
//!   that scope's tenant, and every table it names is restricted by it.
//!
//! A statement only reads. A text that changes something is part of a
//! [`Change`], another type, which is applied as one atomic batch with its
//! audit event and can never be run as a query
//! (`docs/src/adr/0015-a-change-and-its-audit-event-are-one-batch.md`).
//!
//! Result columns are always named with `AS`, because rows are read by
//! column name and SQLite leaves the name of an unnamed column unspecified.
//!
//! The tests of this module hold the catalogue to these rules by reading
//! it. The tests of [`crate::store`] run every data statement against two
//! tenants, and every statement and change of the directory with and
//! without other people.

use core::fmt::Display;

use bevaring_backend::ports::{Replacement, SessionEnd, SessionStart};
use bevaring_core::access::TenantScope;
use bevaring_core::id::{AccountId, UserId};
use bevaring_core::session::TokenDigest;
use bevaring_core::time::Timestamp;

#[cfg(test)]
mod tests;

/// The plane a statement belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plane {
    /// The control plane: tenants, users, memberships.
    Directory,
    /// The records of one tenant.
    Data,
}

/// A named SQL statement.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Statement {
    pub(crate) name: &'static str,
    pub(crate) plane: Plane,
    pub(crate) sql: &'static str,
}

/// A value bound to a parameter of a statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Param {
    /// SQL `NULL`.
    Null,
    /// A text.
    Text(String),
    /// An integer.
    Integer(i64),
}

impl Param {
    fn text(value: impl Display) -> Self {
        Self::Text(value.to_string())
    }
}

/// The largest magnitude of an integer that a JavaScript number, through
/// which D1 receives parameters, represents exactly: 2^53 - 1.
pub const MAX_EXACT_INTEGER: i64 = 9_007_199_254_740_991;

/// An integer as a floating-point number, when the conversion is exact.
#[must_use]
pub fn exact_f64(value: i64) -> Option<f64> {
    // Within this range the conversion loses nothing.
    (-MAX_EXACT_INTEGER..=MAX_EXACT_INTEGER)
        .contains(&value)
        .then_some(value as f64)
}

/// A statement of the catalogue with its parameters, ready to run.
///
/// A query cannot be built outside this module. A query of the data plane
/// is built from a [`TenantScope`], which is the proof that the caller was
/// authorized for the tenant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    statement: &'static Statement,
    parameters: Vec<Param>,
}

impl Query {
    fn directory(statement: &'static Statement, parameters: Vec<Param>) -> Self {
        Self {
            statement,
            parameters,
        }
    }

    /// The one place where the tenant parameter is bound.
    fn data(statement: &'static Statement, scope: &TenantScope, rest: Vec<Param>) -> Self {
        let mut parameters = Vec::with_capacity(rest.len().saturating_add(1));
        parameters.push(Param::text(scope.tenant_id()));
        parameters.extend(rest);
        Self {
            statement,
            parameters,
        }
    }

    /// The name of the statement, for logs and error messages.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.statement.name
    }

    /// The plane the statement belongs to.
    #[must_use]
    pub const fn plane(&self) -> Plane {
        self.statement.plane
    }

    /// The SQL text.
    #[must_use]
    pub const fn sql(&self) -> &'static str {
        self.statement.sql
    }

    /// The parameters, in the order `?1`, `?2`, and so on.
    #[must_use]
    pub fn parameters(&self) -> &[Param] {
        &self.parameters
    }
}

/// The account scope as a parameter: the owner whose accounts are visible,
/// or `NULL` when all accounts of the tenant are.
fn owner(scope: &TenantScope) -> Param {
    scope
        .account_owner_filter()
        .map_or(Param::Null, Param::text)
}

// --- directory -----------------------------------------------------------

const USER_ACTIVE: Statement = Statement {
    name: "user_active",
    plane: Plane::Directory,
    sql: "SELECT user_id AS user_id, display_name AS display_name \
          FROM app_user \
          WHERE user_id = ?1 AND status = 'active'",
};

/// An active user.
#[must_use]
pub fn user_active(user: UserId) -> Query {
    Query::directory(&USER_ACTIVE, vec![Param::text(user)])
}

const MEMBERSHIPS_ACTIVE: Statement = Statement {
    name: "memberships_active",
    plane: Plane::Directory,
    sql: "SELECT t.tenant_id AS tenant_id, t.slug AS slug, t.display_name AS display_name, \
                 m.role AS role, m.account_scope AS account_scope \
          FROM membership AS m \
          JOIN tenant AS t ON t.tenant_id = m.tenant_id \
          WHERE m.user_id = ?1 AND m.status = 'active' AND t.status = 'active' \
          ORDER BY t.slug",
};

/// The active memberships of a user in active tenants, by tenant slug.
#[must_use]
pub fn memberships_active(user: UserId) -> Query {
    Query::directory(&MEMBERSHIPS_ACTIVE, vec![Param::text(user)])
}

const SESSION_USER: Statement = Statement {
    name: "session_user",
    plane: Plane::Directory,
    sql: "SELECT s.user_id AS user_id \
          FROM session AS s \
          JOIN app_user AS u ON u.user_id = s.user_id \
          WHERE s.token_digest = ?1 AND s.ended_at IS NULL AND s.expires_at > ?2 \
            AND u.status = 'active'",
};

/// The user of the session with this token digest, when the session lives
/// at `at` and its user is active.
#[must_use]
pub fn session_user(digest: &TokenDigest, at: Timestamp) -> Query {
    Query::directory(
        &SESSION_USER,
        vec![Param::text(digest), Param::Integer(at.unix_millis())],
    )
}

// --- data ----------------------------------------------------------------

const ACCOUNT_LIST: Statement = Statement {
    name: "account_list",
    plane: Plane::Data,
    sql: "SELECT account_id AS account_id, name AS name, owner_user_id AS owner_user_id \
          FROM account \
          WHERE tenant_id = ?1 AND (?2 IS NULL OR owner_user_id = ?2) \
          ORDER BY name, account_id",
};

/// The accounts in scope, by name and then by identifier.
#[must_use]
pub fn account_list(scope: &TenantScope) -> Query {
    Query::data(&ACCOUNT_LIST, scope, vec![owner(scope)])
}

const ACCOUNT_FIND: Statement = Statement {
    name: "account_find",
    plane: Plane::Data,
    sql: "SELECT account_id AS account_id, name AS name, owner_user_id AS owner_user_id \
          FROM account \
          WHERE tenant_id = ?1 AND (?2 IS NULL OR owner_user_id = ?2) AND account_id = ?3",
};

/// One account in scope.
#[must_use]
pub fn account_find(scope: &TenantScope, account: AccountId) -> Query {
    Query::data(
        &ACCOUNT_FIND,
        scope,
        vec![owner(scope), Param::text(account)],
    )
}

const SOURCE_LIST: Statement = Statement {
    name: "source_list",
    plane: Plane::Data,
    sql: "SELECT source_id AS source_id, kind AS kind, display_name AS display_name, \
                 last_received_at AS last_received_at \
          FROM source \
          WHERE tenant_id = ?1 \
          ORDER BY display_name, source_id",
};

/// The sources of the tenant, by display name and then by identifier.
#[must_use]
pub fn source_list(scope: &TenantScope) -> Query {
    Query::data(&SOURCE_LIST, scope, Vec::new())
}

const TICKET_HIGH_PRIORITY: Statement = Statement {
    name: "ticket_high_priority",
    plane: Plane::Data,
    sql: "SELECT k.ticket_id AS ticket_id, k.account_id AS account_id, \
                 k.source_id AS source_id, k.external_ref AS external_ref, \
                 k.subject AS subject, k.priority AS priority, k.opened_at AS opened_at, \
                 k.resolved_at AS resolved_at, k.received_at AS received_at \
          FROM support_ticket AS k \
          JOIN account AS a ON a.tenant_id = k.tenant_id AND a.account_id = k.account_id \
          WHERE k.tenant_id = ?1 AND (?2 IS NULL OR a.owner_user_id = ?2) \
            AND k.priority IN ('high', 'urgent') \
            AND (k.resolved_at IS NULL OR k.resolved_at > ?3) \
          ORDER BY k.opened_at, k.ticket_id",
};

/// The high-priority tickets, linked to an account in scope, that were not
/// yet resolved at `since`, by opening time and then by identifier.
#[must_use]
pub fn ticket_high_priority(scope: &TenantScope, since: Timestamp) -> Query {
    Query::data(
        &TICKET_HIGH_PRIORITY,
        scope,
        vec![owner(scope), Param::Integer(since.unix_millis())],
    )
}

const TICKET_HIGH_PRIORITY_OF_ACCOUNT: Statement = Statement {
    name: "ticket_high_priority_of_account",
    plane: Plane::Data,
    sql: "SELECT k.ticket_id AS ticket_id, k.account_id AS account_id, \
                 k.source_id AS source_id, k.external_ref AS external_ref, \
                 k.subject AS subject, k.priority AS priority, k.opened_at AS opened_at, \
                 k.resolved_at AS resolved_at, k.received_at AS received_at \
          FROM support_ticket AS k \
          JOIN account AS a ON a.tenant_id = k.tenant_id AND a.account_id = k.account_id \
          WHERE k.tenant_id = ?1 AND (?2 IS NULL OR a.owner_user_id = ?2) \
            AND k.priority IN ('high', 'urgent') \
            AND (k.resolved_at IS NULL OR k.resolved_at > ?3) \
            AND k.account_id = ?4 \
          ORDER BY k.opened_at, k.ticket_id",
};

/// The same as [`ticket_high_priority`], for one account.
#[must_use]
pub fn ticket_high_priority_of_account(
    scope: &TenantScope,
    account: AccountId,
    since: Timestamp,
) -> Query {
    Query::data(
        &TICKET_HIGH_PRIORITY_OF_ACCOUNT,
        scope,
        vec![
            owner(scope),
            Param::Integer(since.unix_millis()),
            Param::text(account),
        ],
    )
}

const TOUCHPOINT_OF_ACCOUNT: Statement = Statement {
    name: "touchpoint_of_account",
    plane: Plane::Data,
    sql: "SELECT p.touchpoint_id AS touchpoint_id, p.account_id AS account_id, \
                 p.source_id AS source_id, p.kind AS kind, p.occurred_at AS occurred_at, \
                 p.received_at AS received_at, p.summary AS summary, p.ticket_id AS ticket_id \
          FROM touchpoint AS p \
          JOIN account AS a ON a.tenant_id = p.tenant_id AND a.account_id = p.account_id \
          WHERE p.tenant_id = ?1 AND (?2 IS NULL OR a.owner_user_id = ?2) AND p.account_id = ?3 \
          ORDER BY p.occurred_at DESC, p.touchpoint_id DESC \
          LIMIT ?4",
};

/// The most recent touchpoints of one account in scope, newest first, at
/// most `limit` of them.
#[must_use]
pub fn touchpoint_of_account(scope: &TenantScope, account: AccountId, limit: u32) -> Query {
    Query::data(
        &TOUCHPOINT_OF_ACCOUNT,
        scope,
        vec![
            owner(scope),
            Param::text(account),
            Param::Integer(i64::from(limit)),
        ],
    )
}

const TICKET_UNLINKED_COUNT: Statement = Statement {
    name: "ticket_unlinked_count",
    plane: Plane::Data,
    sql: "SELECT COUNT(*) AS n \
          FROM support_ticket \
          WHERE tenant_id = ?1 AND account_id IS NULL",
};

/// The number of tickets of the tenant that are linked to no account.
#[must_use]
pub fn ticket_unlinked_count(scope: &TenantScope) -> Query {
    Query::data(&TICKET_UNLINKED_COUNT, scope, Vec::new())
}

// --- changes -------------------------------------------------------------

/// One step of a change.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Step {
    /// Fails the batch when the identifier of the event is not new.
    pub(crate) new: Bound,
    /// The audit event, inserted under the condition of the change.
    pub(crate) event: Bound,
    /// The statement that changes, where the event exists.
    pub(crate) change: Bound,
}

/// A text with the number of parameters it binds: the highest number it
/// names.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Bound {
    pub(crate) sql: &'static str,
    pub(crate) parameters: usize,
}

/// A named change: its steps, in the order of the batch.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ChangeForm {
    pub(crate) name: &'static str,
    pub(crate) plane: Plane,
    pub(crate) steps: &'static [Step],
}

/// A change of the catalogue with its parameters, ready to be applied.
///
/// Like a [`Query`], it can be built only by the functions of this module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    form: &'static ChangeForm,
    parameters: Vec<Param>,
}

impl Change {
    /// The name of the change, for logs and error messages.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.form.name
    }

    /// The plane the change belongs to.
    #[must_use]
    pub const fn plane(&self) -> Plane {
        self.form.plane
    }

    /// The texts of the batch, in the order they are run: for every step
    /// its three texts, and at the end the outcome, a single row whose
    /// `applied` is 1 or 0. Each comes with the parameters it binds, the
    /// first ones of the change.
    pub fn texts(&self) -> impl Iterator<Item = (&'static str, &[Param])> {
        self.form
            .steps
            .iter()
            .flat_map(|step| [&step.new, &step.event, &step.change])
            .chain(outcome(self.form.plane))
            .map(|text| {
                // A number larger than the list is a defect, and the empty
                // list makes the database refuse the text.
                let bound = self.parameters.get(..text.parameters).unwrap_or_default();
                (text.sql, bound)
            })
    }
}

/// The last text of every change of a plane. The data plane has no audit
/// record yet, so it has no change.
const fn outcome(plane: Plane) -> Option<&'static Bound> {
    match plane {
        Plane::Directory => Some(&DIRECTORY_OUTCOME),
        Plane::Data => None,
    }
}

const DIRECTORY_OUTCOME: Bound = Bound {
    sql: "SELECT EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3) AS applied",
    parameters: 3,
};

/// Fails the batch when the event `?3` exists already.
const NEW_EVENT: Bound = Bound {
    sql: "INSERT INTO directory_audit_event (event_id, occurred_at, event_type, actor_user_id, \
          target_id, request_reference, detail) \
          SELECT e.event_id, e.occurred_at, e.event_type, e.actor_user_id, e.target_id, \
                 e.request_reference, e.detail \
          FROM directory_audit_event AS e \
          WHERE e.event_id = ?3",
    parameters: 3,
};

/// Fails the batch when the event `?9` exists already.
const NEW_REPLACEMENT_EVENT: Bound = Bound {
    sql: "INSERT INTO directory_audit_event (event_id, occurred_at, event_type, actor_user_id, \
          target_id, request_reference, detail) \
          SELECT e.event_id, e.occurred_at, e.event_type, e.actor_user_id, e.target_id, \
                 e.request_reference, e.detail \
          FROM directory_audit_event AS e \
          WHERE e.event_id = ?9",
    parameters: 9,
};

/// `?1` the token digest, `?2` the instant, `?3` the event, `?4` the
/// reference.
const SESSION_END: ChangeForm = ChangeForm {
    name: "session_end",
    plane: Plane::Directory,
    steps: &[Step {
        new: NEW_EVENT,
        event: Bound {
            sql: "INSERT INTO directory_audit_event (event_id, occurred_at, event_type, \
                  actor_user_id, target_id, request_reference, detail) \
                  SELECT ?3, ?2, 'session.ended', s.user_id, s.session_id, ?4, \
                         json_object('reason', 'signed_out') \
                  FROM session AS s \
                  WHERE s.token_digest = ?1 AND s.ended_at IS NULL AND s.expires_at > ?2",
            parameters: 4,
        },
        change: Bound {
            sql: "UPDATE session SET ended_at = ?2, end_reason = 'signed_out' \
                  WHERE token_digest = ?1 \
                  AND EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3)",
            parameters: 3,
        },
    }],
};

/// Ends a session that lives, with the reason `signed_out`.
#[must_use]
pub fn session_end(end: &SessionEnd) -> Change {
    Change {
        form: &SESSION_END,
        parameters: vec![
            Param::text(&end.digest),
            Param::Integer(end.stamp.at.unix_millis()),
            Param::text(end.stamp.event),
            Param::text(end.stamp.reference),
        ],
    }
}

/// `?1` the user, `?2` the instant, `?3` the event of the start, `?4` the
/// reference, `?5` the session, `?6` its token digest, `?7` its end, `?8`
/// the method of sign-in, `?9` the event of the replacement, `?10` the
/// token digest the request came with. `?9` and `?10` are `NULL` when the
/// request came with none.
const SESSION_START: ChangeForm = ChangeForm {
    name: "session_start",
    plane: Plane::Directory,
    steps: &[
        Step {
            new: NEW_EVENT,
            event: Bound {
                sql: "INSERT INTO directory_audit_event (event_id, occurred_at, event_type, \
                      actor_user_id, target_id, request_reference, detail) \
                      SELECT ?3, ?2, 'session.started', u.user_id, ?5, ?4, \
                             json_object('method', ?8) \
                      FROM app_user AS u \
                      WHERE u.user_id = ?1 AND u.status = 'active'",
                parameters: 8,
            },
            change: Bound {
                sql: "INSERT INTO session (session_id, token_digest, user_id, sign_in_method, \
                      started_at, expires_at) \
                      SELECT ?5, ?6, ?1, ?8, ?2, ?7 \
                      WHERE EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3)",
                parameters: 8,
            },
        },
        Step {
            new: NEW_REPLACEMENT_EVENT,
            event: Bound {
                sql: "INSERT INTO directory_audit_event (event_id, occurred_at, event_type, \
                      actor_user_id, target_id, request_reference, detail) \
                      SELECT ?9, ?2, 'session.ended', ?1, s.session_id, ?4, \
                             json_object('reason', 'replaced') \
                      FROM session AS s \
                      WHERE s.token_digest = ?10 AND s.ended_at IS NULL AND s.expires_at > ?2 \
                      AND (s.session_id > ?5 OR ?5 > s.session_id) \
                      AND EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3)",
                parameters: 10,
            },
            change: Bound {
                sql: "UPDATE session SET ended_at = ?2, end_reason = 'replaced' \
                      WHERE token_digest = ?10 \
                      AND EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?9)",
                parameters: 10,
            },
        },
    ],
};

/// Starts a session for a user who is active, and ends the session that the
/// request came with.
#[must_use]
pub fn session_start(start: &SessionStart) -> Change {
    let (event, digest) = match &start.replaces {
        Some(Replacement { digest, event }) => (Param::text(event), Param::text(digest)),
        None => (Param::Null, Param::Null),
    };
    Change {
        form: &SESSION_START,
        parameters: vec![
            Param::text(start.user),
            Param::Integer(start.stamp.at.unix_millis()),
            Param::text(start.stamp.event),
            Param::text(start.stamp.reference),
            Param::text(start.session),
            Param::text(&start.digest),
            Param::Integer(start.expires_at.unix_millis()),
            Param::Text(start.method.key().to_owned()),
            event,
            digest,
        ],
    }
}

/// Every statement of the catalogue.
#[cfg(test)]
pub(crate) const ALL: [&Statement; 10] = [
    &USER_ACTIVE,
    &MEMBERSHIPS_ACTIVE,
    &SESSION_USER,
    &ACCOUNT_LIST,
    &ACCOUNT_FIND,
    &SOURCE_LIST,
    &TICKET_HIGH_PRIORITY,
    &TICKET_HIGH_PRIORITY_OF_ACCOUNT,
    &TOUCHPOINT_OF_ACCOUNT,
    &TICKET_UNLINKED_COUNT,
];

/// Every change of the catalogue.
#[cfg(test)]
pub(crate) const ALL_CHANGES: [&ChangeForm; 2] = [&SESSION_START, &SESSION_END];
