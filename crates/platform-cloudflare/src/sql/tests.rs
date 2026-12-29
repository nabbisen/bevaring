//! The catalogue, held to its rules by reading it. No database is involved
//! here; the statements run in the tests of `crate::store`.

use std::collections::BTreeSet;

use bevaring_core::access::{AccountScope, Role};

use super::*;
use crate::test_support::{ago, alpha, csm, every_account, manager, scope, tables_of};

/// One query of every builder, for the given scope.
fn sample_queries(scope: &TenantScope) -> Vec<Query> {
    let account = every_account()[0];
    vec![
        user_active(scope.user()),
        memberships_active(scope.user()),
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

/// The tables a statement reads, with the name each is referred to by.
fn table_references(sql: &str) -> Vec<(String, String)> {
    let tokens: Vec<&str> = sql.split_whitespace().collect();
    let mut references = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if *token == "FROM" || *token == "JOIN" {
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
    let names: BTreeSet<&str> = ALL.iter().map(|statement| statement.name).collect();
    assert_eq!(names.len(), ALL.len());
}

#[test]
fn the_list_of_statements_is_complete() {
    let source = include_str!("../sql.rs");
    let declared = source
        .lines()
        .filter(|line| line.contains(": Statement = Statement {"))
        .count();
    assert_eq!(declared, ALL.len(), "a statement is missing from ALL");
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
}

#[test]
fn a_statement_is_one_plain_statement() {
    for statement in ALL {
        let (name, sql) = (statement.name, statement.sql);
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

    for statement in ALL {
        let name = statement.name;
        let (own, other) = match statement.plane {
            Plane::Directory => (&directory, &data),
            Plane::Data => (&data, &directory),
        };
        let used = words(statement.sql);
        let foreign: Vec<&String> = used.intersection(other).collect();
        assert!(
            foreign.is_empty(),
            "{name}: names a table of the other plane: {foreign:?}"
        );

        let references = table_references(statement.sql);
        assert!(!references.is_empty(), "{name}: reads no table");
        for (table, _) in references {
            assert!(
                own.contains(&table) || reference.contains(&table),
                "{name}: {table:?} is not a table of its plane"
            );
        }
    }
}

#[test]
fn a_data_statement_restricts_every_table_by_the_tenant() {
    let mut checked = 0;
    for statement in ALL
        .iter()
        .filter(|statement| statement.plane == Plane::Data)
    {
        let (name, sql) = (statement.name, statement.sql);
        let references = table_references(sql);
        let (first_table, first_alias) = &references[0];
        if first_table == first_alias {
            assert_eq!(references.len(), 1, "{name}: joined tables need aliases");
            assert!(
                sql.contains("WHERE tenant_id = ?1"),
                "{name}: no tenant predicate"
            );
        } else {
            assert!(
                sql.contains(&format!("WHERE {first_alias}.tenant_id = ?1")),
                "{name}: no tenant predicate on {first_table}"
            );
            for (table, alias) in &references[1..] {
                assert!(
                    sql.contains(&format!("ON {alias}.tenant_id = {first_alias}.tenant_id")),
                    "{name}: the join with {table} does not match the tenant"
                );
            }
        }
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
fn a_directory_query_is_keyed_by_the_user() {
    for query in sample_queries(&manager_scope()) {
        if query.plane() == Plane::Directory {
            assert_eq!(
                query.parameters(),
                [Param::Text(manager().to_string())],
                "{}",
                query.name()
            );
            assert!(query.sql().contains("user_id = ?1"), "{}", query.name());
        }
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
