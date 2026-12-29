use super::*;

fn tenant(slug: &str, id: &str) -> TenantRef {
    TenantRef {
        id: id.parse().unwrap(),
        slug: slug.parse().unwrap(),
        display_name: slug.to_owned(),
    }
}

const USER: &str = "019b0c5e-0000-7000-8000-000000000001";
const TENANT_A: &str = "019b0c5e-0000-7000-8000-00000000000a";
const TENANT_B: &str = "019b0c5e-0000-7000-8000-00000000000b";

fn principal(memberships: Vec<Membership>) -> Principal {
    Principal::from_directory(USER.parse().unwrap(), "Test Person".to_owned(), memberships)
}

fn member(slug: &str, id: &str, role: Role, account_scope: AccountScope) -> Membership {
    Membership {
        tenant: tenant(slug, id),
        role,
        account_scope,
    }
}

#[test]
fn a_scope_exists_only_for_a_tenant_the_principal_belongs_to() {
    let principal = principal(vec![member(
        "alpha",
        TENANT_A,
        Role::Csm,
        AccountScope::Assigned,
    )]);

    let scope = principal.scope_for(&"alpha".parse().unwrap()).unwrap();
    assert_eq!(scope.tenant_id(), TENANT_A.parse().unwrap());
    assert_eq!(scope.user(), principal.user());
    assert_eq!(scope.role(), Role::Csm);

    // Another tenant and a tenant that does not exist give the same answer.
    assert_eq!(
        principal.scope_for(&"beta".parse().unwrap()),
        Err(AccessError::NoMembership)
    );
    assert_eq!(
        principal.scope_for(&"missing".parse().unwrap()),
        Err(AccessError::NoMembership)
    );
}

#[test]
fn a_principal_without_memberships_reaches_no_tenant() {
    let principal = principal(Vec::new());
    assert_eq!(
        principal.scope_for(&"alpha".parse().unwrap()),
        Err(AccessError::NoMembership)
    );
}

#[test]
fn each_membership_gives_its_own_role_and_scope() {
    let principal = principal(vec![
        member("alpha", TENANT_A, Role::Csm, AccountScope::Assigned),
        member("beta", TENANT_B, Role::TenantAdmin, AccountScope::All),
    ]);
    let alpha = principal.scope_for(&"alpha".parse().unwrap()).unwrap();
    let beta = principal.scope_for(&"beta".parse().unwrap()).unwrap();

    assert!(alpha.permits(Permission::AccountRead));
    assert_eq!(alpha.account_owner_filter(), Some(principal.user()));

    // Being an administrator of beta grants nothing in alpha, and no
    // content access in beta either.
    assert_eq!(beta.tenant_id(), TENANT_B.parse().unwrap());
    assert!(!beta.permits(Permission::AccountRead));
    assert_eq!(beta.account_owner_filter(), None);
}

#[test]
fn the_role_matrix_is_exactly_this() {
    let content = [
        Permission::AccountRead,
        Permission::EvidenceRead,
        Permission::SignalRead,
    ];
    for role in Role::ALL {
        let expected: &[Permission] = match role {
            Role::Csm | Role::CsManager | Role::ReadOnly => &content,
            Role::IntegrationOperator | Role::TenantAdmin => &[],
        };
        assert_eq!(role.permissions(), expected, "{role:?}");
    }
}

#[test]
fn require_names_the_missing_permission() {
    let principal = principal(vec![member(
        "alpha",
        TENANT_A,
        Role::IntegrationOperator,
        AccountScope::All,
    )]);
    let scope = principal.scope_for(&"alpha".parse().unwrap()).unwrap();
    for permission in Permission::ALL {
        assert_eq!(
            scope.require(permission),
            Err(AccessError::PermissionDenied { permission })
        );
    }

    let reader = principal_with(Role::ReadOnly);
    for permission in Permission::ALL {
        assert_eq!(reader.require(permission), Ok(()));
    }
}

fn principal_with(role: Role) -> TenantScope {
    principal(vec![member("alpha", TENANT_A, role, AccountScope::All)])
        .scope_for(&"alpha".parse().unwrap())
        .unwrap()
}

#[test]
fn stored_names_round_trip_and_unknown_names_are_refused() {
    for role in Role::ALL {
        assert_eq!(Role::from_key(role.key()), Some(role));
    }
    for scope in AccountScope::ALL {
        assert_eq!(AccountScope::from_key(scope.key()), Some(scope));
    }
    for key in ["", "admin", "CSM", "csm ", "owner", "ALL"] {
        assert_eq!(Role::from_key(key), None, "{key:?}");
        assert_eq!(AccountScope::from_key(key), None, "{key:?}");
    }
}

#[test]
fn permission_names_are_unique_and_stable() {
    let keys: Vec<&str> = Permission::ALL
        .iter()
        .map(|permission| permission.key())
        .collect();
    assert_eq!(keys, ["account.read", "evidence.read", "signal.read"]);
}
