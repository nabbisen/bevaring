//! One tenant never sees another tenant's rows.
//!
//! The proof is by non-interference: every query of the data plane, run
//! for a tenant, returns exactly the same rows whether or not the other
//! tenant's records exist in the same database. The other tenant reuses
//! identifiers of the first on purpose.

use std::collections::BTreeSet;

use bevaring_core::access::TenantScope;
use serde_json::Value;

use crate::sql::{self, Param, Plane, Query};
use crate::test_support::{
    BETA_ID_PREFIX, BETA_MARKER, Tenants, ago, alpha, beta, every_account, scopes, world,
};

/// Queries of every statement of the data plane, probing with the
/// identifiers of both tenants.
fn probes(scope: &TenantScope) -> Vec<Query> {
    let instants = [ago(100_000), ago(14), ago(-100_000)];
    let mut queries = vec![
        sql::account_list(scope),
        sql::source_list(scope),
        sql::ticket_unlinked_count(scope),
    ];
    for since in instants {
        queries.push(sql::ticket_high_priority(scope, since));
    }
    for account in every_account() {
        queries.push(sql::account_find(scope, account));
        for since in instants {
            queries.push(sql::ticket_high_priority_of_account(scope, account, since));
        }
        for limit in [1, 1000] {
            queries.push(sql::touchpoint_of_account(scope, account, limit));
        }
    }
    queries
}

/// Every text in a set of rows.
fn texts(rows: &[Value]) -> Vec<&str> {
    rows.iter()
        .filter_map(Value::as_object)
        .flat_map(|object| object.values())
        .filter_map(Value::as_str)
        .collect()
}

#[test]
fn the_probes_cover_every_statement_of_the_data_plane() {
    let scope = &scopes(&alpha())[0];
    let probed: BTreeSet<&str> = probes(scope).iter().map(Query::name).collect();
    let all: BTreeSet<&str> = sql::ALL
        .iter()
        .filter(|statement| statement.plane == Plane::Data)
        .map(|statement| statement.name)
        .collect();
    assert_eq!(
        probed, all,
        "a statement of the data plane has no isolation probe"
    );
    for query in probes(scope) {
        assert_eq!(query.plane(), Plane::Data);
        assert_eq!(query.parameters()[0], Param::Text(alpha().id.to_string()));
    }
}

#[test]
fn another_tenant_never_changes_what_a_tenant_sees() {
    let both = world(Tenants::Both);
    for (tenant, alone) in [(alpha(), Tenants::Alpha), (beta(), Tenants::Beta)] {
        let alone = world(alone);
        let mut rows_seen = 0;
        for scope in scopes(&tenant) {
            for query in probes(&scope) {
                let with_other = both.sqlite.json_rows(&query);
                let without_other = alone.sqlite.json_rows(&query);
                assert_eq!(
                    with_other,
                    without_other,
                    "{} for {} with {:?}",
                    query.name(),
                    tenant.slug.as_str(),
                    query.parameters()
                );
                rows_seen += with_other.len();
            }
        }
        // The comparison is not between empty results.
        assert!(
            rows_seen > 40,
            "{}: only {rows_seen} rows compared",
            tenant.slug.as_str()
        );
    }
}

#[test]
fn no_record_of_the_other_tenant_is_returned() {
    let both = world(Tenants::Both);

    for scope in scopes(&alpha()) {
        for query in probes(&scope) {
            let rows = both.sqlite.json_rows(&query);
            for text in texts(&rows) {
                assert!(
                    !text.contains(BETA_MARKER) && !text.starts_with(BETA_ID_PREFIX),
                    "{} returned {text:?} of beta to alpha",
                    query.name()
                );
            }
        }
    }

    // The marker is real: beta's own queries do return it.
    let scope = &scopes(&beta())[0];
    let marked = probes(scope)
        .iter()
        .flat_map(|query| both.sqlite.json_rows(query))
        .filter(|row| {
            texts(core::slice::from_ref(row))
                .iter()
                .any(|t| t.contains(BETA_MARKER))
        })
        .count();
    assert!(marked > 10, "only {marked} rows of beta carry the marker");
}

#[test]
fn a_tenant_without_records_sees_nothing() {
    // Alpha's scope, in a database that holds only beta's records.
    let beta_only = world(Tenants::Beta);
    for scope in scopes(&alpha()) {
        for query in probes(&scope) {
            let rows = beta_only.sqlite.json_rows(&query);
            if query.name() == "ticket_unlinked_count" {
                assert_eq!(rows, [serde_json::json!({ "n": 0 })]);
            } else {
                assert!(rows.is_empty(), "{} returned {rows:?}", query.name());
            }
        }
    }
}

#[test]
fn a_shared_identifier_resolves_to_the_tenants_own_record() {
    // The account, the ticket and the touchpoint whose identifiers exist in
    // both tenants.
    let both = world(Tenants::Both);
    let shared = every_account()
        .into_iter()
        .find(|account| account.to_string().starts_with("cccccccc-"))
        .unwrap();

    let name_of = |tenant| {
        let scope = &scopes(&tenant)[0];
        let rows = both.sqlite.json_rows(&sql::account_find(scope, shared));
        assert_eq!(rows.len(), 1);
        rows[0]["name"].as_str().unwrap().to_owned()
    };
    assert_eq!(name_of(alpha()), "Sakura Shared");
    assert_eq!(name_of(beta()), "BETA Shared");

    let subjects_of = |tenant| -> Vec<String> {
        let scope = &scopes(&tenant)[0];
        both.sqlite
            .json_rows(&sql::ticket_high_priority_of_account(
                scope,
                shared,
                ago(14),
            ))
            .iter()
            .map(|row| row["subject"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(subjects_of(alpha()), ["Shared account issue"]);
    assert_eq!(
        subjects_of(beta()),
        ["BETA on shared", "BETA same ticket id"]
    );

    let summaries_of = |tenant| -> Vec<String> {
        let scope = &scopes(&tenant)[0];
        both.sqlite
            .json_rows(&sql::touchpoint_of_account(scope, shared, 10))
            .iter()
            .map(|row| row["summary"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(summaries_of(alpha()), ["Shared account meeting"]);
    assert_eq!(
        summaries_of(beta()),
        ["BETA shared meeting", "BETA same touchpoint id"]
    );
}
