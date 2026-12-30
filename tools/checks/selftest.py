"""Tests of the policy checks themselves.

A check that cannot fail protects nothing. These tests feed each pattern
the violation it exists for, and the nearest thing that is allowed.

    python3 -B -m unittest tools/checks/selftest.py     (the policy gate runs them)
"""

from __future__ import annotations

import tempfile
import unittest
from contextlib import contextmanager
from pathlib import Path
from unittest import mock

from . import book, capabilities, contrast, dependencies, files, hygiene, layout, links, printing, rfcs, sql, versions, workflows
from .files import without_comments


def address(*parts: int) -> str:
    """An address, put together here so that this file contains none."""
    return ".".join(str(part) for part in parts)


def mailbox(local: str, domain: str) -> str:
    """A mailbox, put together here so that this file contains none."""
    return f"{local}@{domain}"


@contextmanager
def tree(files: dict[str, str]):
    """A directory that holds the given files, removed afterwards."""
    with tempfile.TemporaryDirectory() as name:
        root = Path(name).resolve()
        for path, content in files.items():
            target = root / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(content, encoding="utf-8")
        yield root


class Files(unittest.TestCase):
    def test_test_code_is_known_by_its_place_in_the_repository(self) -> None:
        for name in (
            "crates/core/src/access/tests.rs",
            "crates/ui/src/test_support.rs",
            "crates/platform-cloudflare/src/store/tests/schema.rs",
            "crates/core/tests/properties.rs",
        ):
            self.assertTrue(files.is_test_name(name), name)
        for name in (
            "crates/core/src/access.rs",
            "crates/gateway/src/auth.rs",
            "crates/core/src/contests.rs",
            "crates/core/src/tests_of_nothing/model.rs",
        ):
            self.assertFalse(files.is_test_name(name), name)

    def test_the_sources_of_the_crates_are_known_by_their_place(self) -> None:
        self.assertTrue(files.is_crate_source("crates/core/src/access.rs"))
        for name in ("tools/crates/x.rs", "crates/core/Cargo.toml", "docs/crates/a.rs", "crates.rs"):
            self.assertFalse(files.is_crate_source(name), name)

    def test_where_the_working_copy_lies_changes_nothing(self) -> None:
        # A working copy below directories with telling names: nothing in
        # it becomes test code, a crate or a private file because of them.
        elsewhere = Path("/work") / "tests" / "crates" / hygiene.PRIVATE_DIRECTORY / "copy"
        product = elsewhere / "crates" / "gateway" / "src" / "auth.rs"
        tool = elsewhere / "tools" / "gate.rs"
        with mock.patch.object(files, "ROOT", elsewhere):
            self.assertFalse(files.is_test_code(product))
            self.assertTrue(files.is_test_code(elsewhere / "crates" / "gateway" / "src" / "auth" / "tests.rs"))
            self.assertTrue(files.is_crate_source(files.relative(product)))
            self.assertFalse(files.is_crate_source(files.relative(tool)))
            self.assertFalse(hygiene.in_private_directory(files.relative(product)))


class Layout(unittest.TestCase):
    def test_an_inline_test_module_is_found(self) -> None:
        self.assertTrue(layout.INLINE_TEST_MODULE.search("#[cfg(test)]\nmod tests {\n"))
        self.assertTrue(layout.INLINE_TEST_MODULE.search("#[cfg(test)]\npub(crate) mod helpers {"))

    def test_a_declared_test_module_is_allowed(self) -> None:
        self.assertIsNone(layout.INLINE_TEST_MODULE.search("#[cfg(test)]\nmod tests;\n"))

    def test_a_test_function_is_found(self) -> None:
        self.assertTrue(layout.TEST_ATTRIBUTE.search("    #[test]\n    fn works() {}"))
        self.assertTrue(layout.PROPERTY_TESTS.search("proptest! {\n"))
        self.assertIsNone(layout.TEST_ATTRIBUTE.search("#[cfg(test)]\nmod tests;"))


class Sql(unittest.TestCase):
    def test_statements_are_found(self) -> None:
        for line in (
            'let q = "SELECT name FROM account";',
            '"INSERT INTO account (name) VALUES (?1)"',
            '"UPDATE account SET name = ?1"',
            '"DELETE FROM account WHERE tenant_id = ?1"',
            '"CREATE TABLE x (y)"',
            '"PRAGMA foreign_keys = ON"',
        ):
            self.assertTrue(sql.SQL_TEXT.search(line), line)

    def test_ordinary_code_is_not_sql(self) -> None:
        for line in (
            "let selected = select(&html);",
            "fn update(&mut self) {}",
            "// Updates the set of accounts.",
            'const DELETE: &str = "delete";',
        ):
            self.assertIsNone(sql.SQL_TEXT.search(without_comments(line)), line)

    BINDER = "crates/platform-cloudflare/src/d1.rs"
    ELSEWHERE = "crates/gateway/src/entry.rs"

    # The mentions of a way to the database, and the nearest that is none.
    MENTIONS = (
        "D1Database",
        "D1DatabaseSession",
        "worker::D1Database",
        "env.d1(NAME)",
        "Env::d1(&env, NAME)",
        "let open = Env::d1;",
        "context.d1(NAME)",
        "use worker::d1::D1Result;",
        "env.get_binding(NAME)",
        "env.get_binding::<T>(NAME)",
        'worker::query!(&db, "x")',
        'query!(db, "x")',
        "use worker::query;",
        "use worker::{console_log, query as statement};",
    )
    NO_MENTIONS = (
        "D1",
        "D1Store",
        "use bevaring_platform_cloudflare::d1::{D1, D1Store};",
        "crate::d1::D1",
        "pub mod d1;",
        "// the `query!` in a comment",
        "let a = 1; // env.d1(NAME) and D1Database",
        "if query != other {}",
    )

    def test_a_mention_of_a_way_to_the_database_is_found(self) -> None:
        for line in self.MENTIONS:
            found = sql.source_findings(self.ELSEWHERE, line + "\n")
            self.assertTrue(any("way to the database" in finding for finding in found), line)
        for line in self.NO_MENTIONS:
            self.assertEqual(sql.source_findings(self.ELSEWHERE, line + "\n"), [], line)

    def test_the_binder_may_mention_every_way(self) -> None:
        source = "\n".join(self.MENTIONS).replace('"x"', "x")
        self.assertEqual(sql.source_findings(self.BINDER, source), [])

    def test_a_mention_keeps_its_line(self) -> None:
        source = "use crate::d1::D1;\n\nfn f(env: &Env) {\n    env.d1(NAME);\n}\n"
        (finding,) = sql.source_findings(self.ELSEWHERE, source)
        self.assertTrue(finding.startswith(f"{self.ELSEWHERE}:4: `d1`"), finding)

    # The texts of handoff 003-01, each as the content of a Rust file.
    LITERALS_FOUND = (
        'let q = "select name from account";',
        'const S: &str = "select a AS a \\\n   from account \\\n   where tenant_id = ?1";',
        '"Insert Into account (name) VALUES (?1)"',
        '"insert or ignore into account (name) values (?1)"',
        '"delete\n from account"',
        '"update account\n set name = ?1"',
        '"update or replace account set name = ?1"',
        '"update main.account set name = ?1"',
        '"update account as a set name = ?1"',
        '"create unique index i on t (a)"',
        '"drop trigger t"',
        '"pragma foreign_keys = on"',
        'let c = \'"\'; let q = "select a from t";',
        'let c = \'\\"\'; let q = "select a from t";',
        'r#"select "name" from account"#',
        'r"select a from t"',
        'fn f(x: &\'static str, y: Formatter<\'_>) { let q = "select a from t"; }',
        'let a = "x // y"; let q = "select a from t";',
        'let a = 1; // it\'s "quoted\nlet q = "select a from t";',
        '"Select a file from the list."',
    )
    LITERALS_NOT_FOUND = (
        'let selected = select(&html);',
        'fn update(&mut self) {}',
        'const DELETE: &str = "delete";',
        'self.update(); self.set(1);',
        'let chosen = select(&html); let from = 1;',
        'let a = select(&html, "a"); let b = String::from("x");',
        '"could not update the account"',
        '"selected from"',
        '// "select a from t"',
    )

    def test_a_text_literal_that_reads_as_sql_is_found(self) -> None:
        for source in self.LITERALS_FOUND:
            found = sql.source_findings(self.ELSEWHERE, source + "\n")
            self.assertTrue(any("text literal reads as SQL" in finding for finding in found), source)
        for source in self.LITERALS_NOT_FOUND:
            self.assertEqual(sql.source_findings(self.ELSEWHERE, source + "\n"), [], source)

    def test_the_catalogue_holds_sql(self) -> None:
        self.assertEqual(sql.source_findings(sql.CATALOGUE, 'const S: &str = "SELECT a FROM t";\n'), [])

    def test_a_block_comment_is_found_and_a_comment_sign_in_a_text_is_none(self) -> None:
        (finding,) = sql.source_findings(self.ELSEWHERE, "let a = 1; /* hidden */\n")
        self.assertIn("block comment", finding)
        for source in ('let a = "/*";', "// a /* in a line comment", 'let a = r"/*";', "let a = '/'; let b = '*';"):
            self.assertEqual(sql.source_findings(self.ELSEWHERE, source + "\n"), [], source)

    def test_a_text_literal_that_does_not_end_is_found(self) -> None:
        for source in ('let a = "never closed;', 'let a = r#"never closed";'):
            (finding,) = sql.source_findings(self.ELSEWHERE, source + "\n")
            self.assertIn("does not end", finding)

    def test_migration_names(self) -> None:
        self.assertTrue(sql.MIGRATION_NAME.match("0001_foundation.sql"))
        self.assertIsNone(sql.MIGRATION_NAME.match("1_foundation.sql"))
        self.assertIsNone(sql.MIGRATION_NAME.match("0001-Foundation.sql"))

    FIRST = b"CREATE TABLE a (b TEXT) STRICT;\n"
    SECOND = b"CREATE TABLE c (d TEXT) STRICT;\n"

    def released(self, present: dict[str, bytes], released: dict[str, object]) -> list[str]:
        return sql.released_findings(present, released)

    def test_released_migrations_that_are_unchanged_pass(self) -> None:
        present = {"0001_first.sql": self.FIRST, "0002_second.sql": self.SECOND}
        self.assertEqual(self.released(present, {}), [])
        self.assertEqual(self.released(present, {"0001_first.sql": sql.checksum(self.FIRST)}), [])
        both = {"0001_first.sql": sql.checksum(self.FIRST), "0002_second.sql": sql.checksum(self.SECOND)}
        self.assertEqual(self.released(present, both), [])

    def test_a_changed_released_migration_is_found(self) -> None:
        released = {"0001_first.sql": sql.checksum(self.FIRST)}
        for changed in (self.FIRST + b"-- a remark\n", self.FIRST.replace(b"\n", b"\r\n"), b""):
            findings = self.released({"0001_first.sql": changed}, released)
            self.assertEqual(len(findings), 1, changed)
            self.assertIn("was changed", findings[0])

    def test_a_removed_or_renamed_released_migration_is_found(self) -> None:
        released = {"0001_first.sql": sql.checksum(self.FIRST)}
        for present in ({}, {"0001_start.sql": self.FIRST}):
            findings = self.released(present, released)
            self.assertEqual(len(findings), 1, present)
            self.assertIn("missing or was renamed", findings[0])

    def test_a_migration_in_front_of_a_released_one_is_found(self) -> None:
        present = {"0001_first.sql": self.FIRST, "0002_second.sql": self.SECOND}
        findings = self.released(present, {"0002_second.sql": sql.checksum(self.SECOND)})
        self.assertEqual(len(findings), 1)
        self.assertIn("comes before the released 0002_second.sql", findings[0])

    def test_a_checksum_that_is_none_is_found(self) -> None:
        present = {"0001_first.sql": self.FIRST}
        for wrong in ("", "abc", sql.checksum(self.FIRST).upper(), sql.checksum(self.FIRST) + "0", 1):
            findings = self.released(present, {"0001_first.sql": wrong})
            self.assertEqual(len(findings), 1, wrong)
            self.assertIn("is not a SHA-256", findings[0])

    def test_a_list_of_released_migrations_that_cannot_be_read_is_a_finding(self) -> None:
        entry = f'"0001_first.sql" = "{sql.checksum(self.FIRST)}"\n'
        with tree({sql.RELEASED: f"[released]\n{entry}"}) as root:
            self.assertEqual(sql.released_migrations(root), ({"0001_first.sql": sql.checksum(self.FIRST)}, []))
        with tree({sql.RELEASED: "[released]\n"}) as root:
            self.assertEqual(sql.released_migrations(root), ({}, []))
        for content in (None, "", entry, "[released\n", 'released = "none"\n'):
            with tree({} if content is None else {sql.RELEASED: content}) as root:
                released, findings = sql.released_migrations(root)
                self.assertEqual(released, {}, content)
                self.assertEqual(len(findings), 1, content)


# The access module, reduced to what the check reads.
ACCESS_MODULE = """
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Principal {
    user: UserId,
    memberships: Vec<Membership>,
}

impl Principal {
    #[must_use]
    pub fn from_directory(
        user: UserId,
        memberships: Vec<Membership>,
    ) -> Self {
        Self {
            user,
            memberships,
        }
    }

    pub fn scope_for(&self, slug: &TenantSlug) -> Result<TenantScope, AccessError> {
        self.memberships
            .iter()
            .find(|membership| membership.tenant.slug == *slug)
            .map(|membership| TenantScope {
                tenant: membership.tenant.clone(),
            })
            .ok_or(AccessError::NoMembership)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantScope {
    tenant: TenantRef,
}

impl TenantScope {
    pub const fn tenant(&self) -> &TenantRef {
        &self.tenant
    }
}
"""


class Capabilities(unittest.TestCase):
    CALL = "    Ok(Principal::from_directory(user, name, memberships))\n"

    def sources(self, **others: str) -> dict[str, str]:
        return {capabilities.ACCESS: ACCESS_MODULE, capabilities.CALLER: self.CALL, **others}

    def test_one_definition_and_one_call_pass(self) -> None:
        self.assertEqual(capabilities.use_findings(self.sources()), [])
        self.assertEqual(capabilities.module_findings(ACCESS_MODULE), [])
        self.assertEqual(
            capabilities.use_findings(self.sources(**{"crates/ui/src/home.rs": "fn directory() {}\n"})), []
        )

    def test_a_principal_built_anywhere_else_is_found_in_every_spelling(self) -> None:
        for spelling in (
            "let who = Principal::from_directory(user, name, Vec::new());",
            "let who = <Principal>::from_directory(user, name, Vec::new());",
            "let who = P::from_directory(user, name, Vec::new());",
            "let who = Principal::from_directory\n    (user, name, Vec::new());",
            "let make = Principal::from_directory;",
            "use bevaring_core::access::Principal as P; fn f() { P :: from_directory (a, b, c); }",
        ):
            found = capabilities.use_findings(self.sources(**{"crates/gateway/src/auth.rs": spelling}))
            self.assertEqual(len(found), 1, spelling)
            self.assertIn("crates/gateway/src/auth.rs", found[0])

    def test_a_second_call_in_the_adapter_and_a_call_in_the_module_are_found(self) -> None:
        twice = self.sources(**{capabilities.CALLER: self.CALL * 2})
        self.assertEqual(len(capabilities.use_findings(twice)), 1)
        inside = ACCESS_MODULE + "fn anyone() -> Principal { Principal::from_directory(a, b) }\n"
        self.assertEqual(len(capabilities.use_findings(self.sources(**{capabilities.ACCESS: inside}))), 1)
        missing = {capabilities.ACCESS: ACCESS_MODULE}
        self.assertEqual(len(capabilities.use_findings(missing)), 1)

    def test_a_second_way_to_make_a_capability_is_found(self) -> None:
        second_constructor = ACCESS_MODULE.replace(
            "impl TenantScope {",
            "impl TenantScope {\n    pub fn anywhere(tenant: TenantRef) -> Self {\n        Self { tenant }\n    }\n",
        )
        by_name = ACCESS_MODULE + "pub fn forge(tenant: TenantRef) -> TenantScope {\n    TenantScope { tenant }\n}\n"
        by_trait = ACCESS_MODULE + (
            "impl From<TenantRef> for TenantScope {\n    fn from(tenant: TenantRef) -> Self {\n        Self { tenant }\n    }\n}\n"
        )
        second_principal = ACCESS_MODULE.replace(
            "    pub fn scope_for",
            "    pub fn nobody() -> Self {\n        Self { user: UserId::nil(), memberships: Vec::new() }\n    }\n\n    pub fn scope_for",
        )
        for changed in (second_constructor, by_name, by_trait, second_principal):
            self.assertNotEqual(changed, ACCESS_MODULE)
            found = capabilities.module_findings(changed)
            self.assertEqual(len(found), 1, changed)
            self.assertIn("built in 2 places", found[0])

    def test_a_derived_constructor_and_a_public_field_are_found(self) -> None:
        derived = ACCESS_MODULE.replace(
            "#[derive(Debug, Clone, PartialEq, Eq)]\npub struct TenantScope",
            "#[derive(Debug, Clone, Default, PartialEq, Eq)]\n#[derive(serde::Deserialize)]\npub struct TenantScope",
        )
        found = capabilities.module_findings(derived)
        self.assertEqual(len(found), 1, found)
        self.assertIn("Default, serde::Deserialize", found[0])

        for field in ("    pub tenant: TenantRef,", "    pub(crate) tenant: TenantRef,"):
            public = ACCESS_MODULE.replace("    tenant: TenantRef,", field)
            self.assertNotEqual(public, ACCESS_MODULE)
            found = capabilities.module_findings(public)
            self.assertEqual(len(found), 1, found)
            self.assertIn("public field", found[0])

        tuple_struct = ACCESS_MODULE.replace(
            "pub struct TenantScope {\n    tenant: TenantRef,\n}", "pub struct TenantScope(pub TenantRef);"
        )
        self.assertNotEqual(tuple_struct, ACCESS_MODULE)
        self.assertTrue(any("named, private fields" in finding for finding in capabilities.module_findings(tuple_struct)))

    def test_a_module_without_the_capabilities_is_found(self) -> None:
        self.assertEqual(len(capabilities.module_findings("")), 2)

    def test_reading_a_capability_is_not_building_one(self) -> None:
        reading = ACCESS_MODULE + (
            "pub struct Session {\n    scope: TenantScope,\n}\n\n"
            "impl Session {\n    pub const fn scope(&self) -> &TenantScope {\n        &self.scope\n    }\n"
            "    pub fn principal(&self)\n    -> Principal {\n        self.principal.clone()\n    }\n}\n"
        )
        self.assertEqual(capabilities.module_findings(reading), [])


class Hygiene(unittest.TestCase):
    def test_home_paths_are_found(self) -> None:
        for line in ("/home" + "/someone/project", "/Users" + "/someone/project", "C:" + r"\Users\someone"):
            self.assertTrue(hygiene.HOME_PATH.search(line), line)
        self.assertIsNone(hygiene.HOME_PATH.search("the home page of /users"))

    def test_only_documentation_addresses_are_allowed(self) -> None:
        for allowed in ("127.0.0.1", "127.8.9.10", "0.0.0.0", "192.0.2.10", "198.51.100.127", "203.0.113.1"):
            self.assertTrue(hygiene.is_documentation_address(allowed), allowed)
        for parts in ((10, 0, 0, 1), (192, 168, 1, 10), (172, 16, 0, 1), (8, 8, 8, 8), (100, 64, 0, 1), (169, 254, 1, 1)):
            self.assertFalse(hygiene.is_documentation_address(address(*parts)), parts)

    def test_addresses_are_found_and_versions_are_not(self) -> None:
        first, second = address(10, 1, 2, 3), address(192, 168, 0, 7)
        found = [match.group(0) for match in hygiene.IPV4.finditer(f"host {first} and http://{second}:80/")]
        self.assertEqual(found, [first, second])
        for line in ('version = "1.2.3"', "wasm-bindgen 0.2.131", "1.20261217.1", "v1.2.3.4.5", "999.1.2.3"):
            flagged = [
                match.group(0)
                for match in hygiene.IPV4.finditer(line)
                if not hygiene.is_documentation_address(match.group(0))
            ]
            self.assertEqual(flagged, [], line)

    # Three groups of a unique local address, made up. Every address that
    # must be found is put together here, so that this file holds none.
    GROUPS = ":".join(["fd5e", "91c4", "2a7b"])
    DOCUMENTED = "2001:db8::1"
    DOCUMENTED_IN_FULL = "2001:db8:0:0:0:0:0:1"

    def test_ipv6_addresses_are_found(self) -> None:
        g = self.GROUPS
        eight = f"{g}:" + "1:2:3:4:5"
        short = f"{g}::1"
        link_local = "fe80::" + ":".join(["a1b2", "c3d4", "e5f6", "789"])
        for line, expected in (
            (f"host {eight} up", eight),
            (short, short),
            (short.upper(), short.upper()),
            (link_local, link_local),
            (f"[{short}]:443", short),
            (f"{short}.443", short),
            (f"at {short}.", short),
            (f"at {short}...", short),
            (f"{short}: the router", short),
            # The `6` of the word belongs to the run, and the largest address is taken.
            ("inet6:" + short, "6:" + short),
            ("inet6:" + eight, eight),
            ("iface:" + eight, eight),
            (f"{eight}:eth0", eight),
            (f"{short}%eth0", short),
            (f"addr={short},", short),
        ):
            self.assertIn(expected, hygiene.foreign_addresses(line), line)

    def test_forms_with_an_address_that_cannot_be_taken_apart_are_found(self) -> None:
        for line in (
            # The check knows no address that ends in an IPv4 address.
            "::ffff:" + address(192, 0, 2, 1),
            "::ffff:" + address(127, 0, 0, 1),
            # A word that ends in a digit, without a space: where the
            # address begins cannot be told.
            "inet6:" + self.DOCUMENTED,
            "inet6:" + self.DOCUMENTED_IN_FULL,
            # A ninth group: one of the two parts of eight is not in the range.
            self.DOCUMENTED_IN_FULL + ":" + "9",
        ):
            self.assertNotEqual(hygiene.foreign_addresses(line), [], line)

    def test_what_is_no_address_of_a_machine_passes(self) -> None:
        for line in (
            self.DOCUMENTED,
            self.DOCUMENTED_IN_FULL,
            "0:0:0:0:0:0:0:1",
            "std::fmt::Display",
            "core::net::Ipv6Addr::LOCALHOST",
            "crate::d1::D1",
            "a::b",
            "a::b::c",
            "face::bad::add",
            "12:30:45",
            "1:2:3:4",
            "2026-12-30T03:59:52Z",
            "link " + ":".join(["3c", "7c", "3f", "12", "ab", "9e"]) + " up",
            "items[1::2]",
            "items[::2]",
            f"[{self.DOCUMENTED}]:443",
            f"src: {self.DOCUMENTED}",
        ):
            self.assertEqual(hygiene.foreign_addresses(line), [], line)

    def test_an_address_with_two_colons_is_not_found(self) -> None:
        # A limit that RFC 003 states: it cannot be told from a path.
        self.assertEqual(hygiene.foreign_addresses("fe80::" + "1"), [])

    def test_an_address_written_without_colons_is_not_found(self) -> None:
        # A limit that RFC 003 states, as a name for a reverse lookup is.
        name = ".".join(reversed(self.GROUPS.replace(":", ""))) + ".ip6.arpa"
        self.assertEqual(hygiene.foreign_addresses(name), [])

    def test_six_groups_and_an_ipv4_address_are_not_found(self) -> None:
        # A limit that RFC 003 states: the run ends at the first dot, and
        # seven groups without `::` are no address.
        mixed = f"{self.GROUPS}:" + "1:2:3:" + address(192, 0, 2, 1)
        self.assertEqual(hygiene.foreign_addresses(mixed), [])

    def test_hardware_addresses_are_found(self) -> None:
        self.assertTrue(hygiene.MAC.search("link " + ":".join(["3c", "7c", "3f", "12", "ab", "9e"]) + " up"))
        self.assertIsNone(hygiene.MAC.search("at 12:30:45 UTC"))
        self.assertIsNone(hygiene.MAC.search("2001:db8:85a3:0:0:8a2e:370:7334"))

    def test_only_reserved_mailboxes_are_allowed(self) -> None:
        real = mailbox("someone", "real-company.io")
        found = [match.group(0) for match in hygiene.EMAIL.finditer(f"write to {real} or a@b.example")]
        self.assertEqual(found, [real, "a@b.example"])
        self.assertFalse(hygiene.is_reserved_mailbox(real))
        # A name that only ends like a reserved one is not reserved.
        self.assertFalse(hygiene.is_reserved_mailbox(mailbox("someone", "notexample.com")))
        self.assertFalse(hygiene.is_reserved_mailbox(mailbox("someone", "example.com.real-company.io")))
        for address in ("a@b.example", "a@example.com", "a@mail.example.org", "a@x.invalid", "a@x.test"):
            self.assertTrue(hygiene.is_reserved_mailbox(address), address)
        for line in ("worker-build@0.10.0", "actions/checkout@3d3c42e5", "node_modules/@scope/name", "wrangler@4.177.0"):
            self.assertEqual(hygiene.EMAIL.findall(line), [], line)

    def test_credentials_are_found(self) -> None:
        samples = {
            "a private key": "-----BEGIN OPENSSH " + "PRIVATE KEY-----",
            "a GitHub token": "ghp_" + "a" * 36,
            "an AWS access key": "AKIA" + "A" * 16,
            "a Slack token": "xoxb-" + "1" * 12,
        }
        for what, sample in samples.items():
            self.assertTrue(hygiene.CREDENTIALS[what].search(sample), what)

    def test_secret_files_are_found(self) -> None:
        for name in (".env", ".env.local", "crates/x/.dev.vars", "a/credentials.json", "keys/id_ed25519"):
            self.assertTrue(hygiene.SECRET_FILES.search(name), name)
        for name in ("docs/environment.md", "tools/dev.py", ".envrc.example.md"):
            self.assertIsNone(hygiene.SECRET_FILES.search(name), name)

    def test_the_private_directory_is_not_spelled_out_here(self) -> None:
        self.assertEqual(hygiene.PRIVATE_DIRECTORY.count("-"), 1)
        self.assertTrue(hygiene.PRIVATE_DIRECTORY.startswith(".git"))

    def test_a_module_that_names_a_place_of_the_machine_is_found(self) -> None:
        home = Path("/home" + "/someone")
        copy = home / "work" / "bevaring"
        places = {"the home directory": home, "the working copy": copy}
        registry = f"{home}/.cargo/registry/src/index/http-1.6.0/src/uri/authority.rs".encode()
        own = f"{copy}/crates/gateway/src/auth.rs".encode()
        self.assertEqual(hygiene.machine_places(b"\0asm" + registry + b"\0", places), ["the home directory"])
        self.assertEqual(
            hygiene.machine_places(b"\0asm" + own + b"\0", places), ["the home directory", "the working copy"]
        )
        # Trimmed paths, a name that only begins like the place, and a
        # place that is the root of the file system are no finding.
        trimmed = b"\0asm/cargo/registry/25cd/http-1.6.0/src/lib.rs\0crates/gateway/src/auth.rs\0/rustc/4fe8/library"
        self.assertEqual(hygiene.machine_places(trimmed, places), [])
        self.assertEqual(hygiene.machine_places(f"{home}-else/x.rs".encode(), places), [])
        self.assertEqual(hygiene.machine_places(b"/cargo/registry/x.rs", {"the root": Path("/")}), [])

    def test_a_file_of_the_private_directory_is_found_wherever_it_lies(self) -> None:
        private = hygiene.PRIVATE_DIRECTORY
        for name in (f"{private}/tasks/note.md", f"docs/{private}/note.md"):
            self.assertTrue(hygiene.in_private_directory(name), name)
        for name in ("docs/src/introduction.md", f"docs/{private}-not/note.md", f"docs/x{private}/note.md"):
            self.assertFalse(hygiene.in_private_directory(name), name)


class Contrast(unittest.TestCase):
    def test_known_ratios(self) -> None:
        self.assertAlmostEqual(contrast.ratio("#000000", "#ffffff"), 21.0, places=2)
        self.assertAlmostEqual(contrast.ratio("#ffffff", "#ffffff"), 1.0, places=2)
        # The lightest grey that still reaches 4.5 to 1 on white.
        self.assertGreaterEqual(contrast.ratio("#767676", "#ffffff"), 4.5)
        self.assertLess(contrast.ratio("#777777", "#ffffff"), 4.5)

    def test_variables_are_read_per_scheme(self) -> None:
        css = ":root {\n  --bg: #ffffff;\n  --fg: #000000;\n}\n"
        self.assertEqual(contrast.variables(css, ":root {"), {"bg": "#ffffff", "fg": "#000000"})

    def test_variables_are_read_from_the_rule_and_not_from_a_comment(self) -> None:
        css = "/* :root { --fg: #000000; } */\n:root {\n  --fg: #777777;\n}\n"
        self.assertEqual(contrast.variables(css, ":root {"), {"fg": "#777777"})

    @staticmethod
    def two_blocks() -> str:
        """The two blocks of the colour schemes, as the stylesheet of today has them."""
        css = contrast.STYLESHEET.read_text(encoding="utf-8")
        start = css.index("\n:root {")
        end = css.index("\n*,")
        return css[start:end]

    # The examples of handoff 003-01, each with the first rule that refuses it.
    REFUSED = (
        (1, '@import "other.css";'),
        (1, '@supports (color: red) { .x { margin: 0; } }'),
        (1, '.x { margin: 0; & .y { margin: 0; } }'),
        (1, '.x { border-color: r\\65 d; }'),
        (1, '.x::before { content: "\\""; }'),
        (1, '.x::before { content: "/*"; } .y { border-color: red; } .z::before { content: "*/"; }'),
        (1, "/* it's */ .y { border-color: red; } /* it's */"),
        (2, '.x { --mine: #777777; }'),
        (1, '.x::before { content: "a\n; } .y { border-color: red; } .z::before { content: "b"; } .w::before { content: "c\n; }'),
        (2, ':root { --fg: #000000; }'),
        (2, '@media (prefers-color-scheme: dark) { :root { --fg: #ffffff; } }'),
        (2, ':root { --fg: black; }'),
        (2, ':root { color: var(--fg); }'),
        (2, '.x { border-color: var(--missing); }'),
        (2, '.x { border-color: var(--fg, red); }'),
        (2, '.x { border-color: var( --fg ); }'),
        (3, '.x { border-color: red; }'),
        (3, '.x { border-color: White; }'),
        (3, '.x { border-color: #777; }'),
        (3, '.x { border-color: rgb(0 0 0); }'),
        (3, '.x { border: 1px solid rgba(0,0,0,.5); }'),
        (3, '.x { outline-color: hsl(0 0% 50%); }'),
        (3, '.x { border-color: oklch(0.5 0.1 20); }'),
        (3, '.x { border-color: color-mix(in srgb, var(--fg), var(--bg)); }'),
        (3, '.x { border-color: light-dark(var(--fg), var(--bg)); }'),
        (3, '.x { background-image: linear-gradient(var(--bg), var(--fg)); }'),
        (3, '.x { background-image: url(x.png); }'),
        (3, '.x { box-shadow: 0 0 2px black; }'),
        (3, '.x { border-color: -webkit-link; }'),
        (3, '.x { border-color: -apple-system-red; }'),
        (4, '.x { border-color: GrayText; }'),
        (4, '.x { border-color: WindowText; }'),
        (5, '.x { color: var(--muted) !important; }'),
        (5, '.x { background: var(--raised-bg) none; }'),
        (5, '.x { background-color: unset; }'),
        (5, '.x { color: transparent; }'),
        (5, '.x { color: var(--fg); background: currentColor; }'),
        (5, '.x { color: var(--stale-fg); background: var(--stale-bg); background-color: var(--raised-bg); }'),
        (5, '.x { color: var(--muted); background: var(--raised-bg); }'),
        (6, '.x { Color: var(--muted); }'),
        (6, '.x { opacity: 0.3; }'),
        (6, '.x { mix-blend-mode: difference; }'),
        (6, '.x { filter: none; }'),
        (6, '.x { all: initial; }'),
        (6, '.x { -webkit-text-fill-color: var(--muted); }'),
    )
    PASSES = (
        '.x { color: var(--fg); border: 1px solid currentColor; background: transparent; }',
        '.x { color: var(--stale-fg); background: var(--stale-bg); }',
        '.x { width: calc(100% - 2rem); margin: -0.5rem; white-space: nowrap; font-family: -apple-system, system-ui, sans-serif; }',
        '.x::before { content: "red #fff rgb("; }',
        '@media (forced-colors: active) { .x { border-color: CanvasText; } }',
        '@media print { .x { background: none; color: inherit; } }',
    )

    def test_the_stylesheet_and_its_two_blocks_pass(self) -> None:
        self.assertEqual(contrast.judge(contrast.STYLESHEET.read_text(encoding="utf-8")), [])
        self.assertEqual(contrast.judge(self.two_blocks()), [])
        self.assertIn("@media (prefers-color-scheme: dark)", self.two_blocks())

    def test_each_example_is_refused_by_its_rule(self) -> None:
        for number, example in self.REFUSED:
            found = contrast.judge(self.two_blocks() + example + "\n")
            self.assertTrue(found, example)
            self.assertEqual(min(rule for rule, _, _ in found), number, f"{example}: {found}")

    def test_what_the_rules_allow_passes(self) -> None:
        for example in self.PASSES:
            self.assertEqual(contrast.judge(self.two_blocks() + example + "\n"), [], example)

    def test_what_cannot_be_read_as_a_browser_reads_it_is_refused(self) -> None:
        for example in (
            ".x { margin: 0; /* never closed",
            ".x::before { content: 'never closed; }",
            ".x { margin: 0; } }",
            ".x { margin: 0;",
            ".x { margin }",
            "margin: 0;",
            ".x { width: calc(1px; } .y { margin: 0; }",
            ".x { margin: 0); }",
            # A browser reads the first `url(…)` in one piece, so that the
            # rule after it applies; the check would take it for a comment.
            "url(/*) {} .y { border-color: red; } */) {}",
        ):
            found = contrast.judge(self.two_blocks() + example + "\n")
            self.assertIn(1, [rule for rule, _, _ in found], f"{example}: {found}")

    def test_the_lists_of_colours_are_whole(self) -> None:
        for names, count in ((contrast.NAMED_COLOURS, 148), (contrast.SYSTEM_COLOURS, 42)):
            self.assertEqual(names, sorted(set(names)))
            self.assertEqual(len(names), count)
            self.assertEqual(names, [name.lower() for name in names])


class Links(unittest.TestCase):
    def test_anchors_are_derived_like_the_book_derives_them(self) -> None:
        self.assertEqual(links.slug("The first signal"), "the-first-signal")
        self.assertEqual(links.slug("What is protected, and from whom"), "what-is-protected-and-from-whom")
        self.assertEqual(links.slug("Layer 2 — the schema"), "layer-2--the-schema")
        self.assertEqual(links.slug("The `ui` crate"), "the-ui-crate")
        self.assertEqual(links.slug("See [the plan](./plan.md) first"), "see-the-plan-first")

    def test_links_are_found_and_code_is_skipped(self) -> None:
        markdown = "See [a](./a.md#x), ![image](./i.png) and `[not](./n.md)`.\n```\n[no](./no.md)\n```\n"
        self.assertEqual(links.LINK.findall(links.without_code(markdown)), ["./a.md#x"])

    def test_other_sites_are_not_followed(self) -> None:
        for target in ("https://example.com/a", "mailto:a@b.example", "HTTP://example.com"):
            self.assertTrue(links.EXTERNAL.match(target), target)
        self.assertIsNone(links.EXTERNAL.match("./docs/a.md"))

    FORGE = "https://forge.example/owner/name"

    def link_findings(self, target: str) -> list[str]:
        """The findings for a page of the book that links `target`."""
        pages = {
            "docs/src/page.md": f"# Page\n\nSee [it]({target}).\n",
            "docs/src/other.md": "# Other\n\n## A part\n",
            "ROADMAP.md": "# Roadmap\n\n## The order\n",
            "rfcs/done/001-first.md": "# First\n",
        }
        with tree(pages) as root:
            page = root / "docs/src/page.md"
            return links.link_findings(page, page.read_text(encoding="utf-8"), root, self.FORGE)

    def test_the_address_of_the_repository_is_known(self) -> None:
        self.assertTrue(links.repository_address().startswith("https://"))
        self.assertFalse(links.repository_address().endswith("/"))

    def test_a_relative_link_is_followed(self) -> None:
        self.assertEqual(self.link_findings("./other.md#a-part"), [])
        self.assertEqual(len(self.link_findings("./missing.md")), 1)
        self.assertEqual(len(self.link_findings("./other.md#no-such-part")), 1)
        self.assertEqual(len(self.link_findings("../../../outside.md")), 1)

    def test_a_link_into_the_repository_by_its_address_is_followed(self) -> None:
        for target in (
            f"{self.FORGE}/blob/main/ROADMAP.md",
            f"{self.FORGE}/blob/main/ROADMAP.md#the-order",
            f"{self.FORGE}/blob/main/rfcs/done/001-first.md",
            f"{self.FORGE}/blob/main/ROADMAP.md?plain=1",
            f"{self.FORGE}/tree/main/rfcs/done",
        ):
            self.assertEqual(self.link_findings(target), [], target)
        for target, finding in (
            (f"{self.FORGE}/blob/main/rfcs/accepted/001-first.md", "leads to no file"),
            (f"{self.FORGE}/blob/main/ROADMAP.md#the-disorder", "names no heading"),
            (f"{self.FORGE}/tree/main/rfcs/accepted", "leads to no file"),
            (f"{self.FORGE}/blob/main/../outside.md", "leads to no file"),
        ):
            findings = self.link_findings(target)
            self.assertEqual(len(findings), 1, target)
            self.assertIn(finding, findings[0])

    def test_the_other_addresses_of_the_forge_are_another_site(self) -> None:
        for target in (
            self.FORGE,
            f"{self.FORGE}/releases/tag/1.0.0",
            f"{self.FORGE}/blob/1.0.0/missing.md",
            f"{self.FORGE}/actions/workflows/ci.yml",
            "https://forge.example/owner/other/blob/main/missing.md",
        ):
            self.assertIsNone(links.in_repository(target, self.FORGE), target)
            self.assertEqual(self.link_findings(target), [], target)


class Printing(unittest.TestCase):
    def test_a_debug_form_in_a_format_string_is_found(self) -> None:
        for placeholder in ("{:?}", "{request:?}", "{:#?}", "{0:x?}", "{value:>8?}"):
            source = f'fn record() -> String {{\n    format!("got {placeholder}", request)\n}}\n'
            found = printing.findings_of("crates/gateway/src/log.rs", source)
            self.assertEqual(len(found), 1, placeholder)
            self.assertIn("crates/gateway/src/log.rs:2:", found[0])

    def test_what_is_no_debug_form_passes(self) -> None:
        for line in (
            'format!("{value}")',
            'format!("{value:>8}")',
            'format!("what is {}?", value)',
            "let value = { read()? };",
            "Ok(Self { value: text.parse()? })",
            '#[derive(Debug, Clone)]',
            'formatter.write_str("Secret(..)")',
        ):
            self.assertEqual(printing.findings_of("crates/gateway/src/log.rs", line), [], line)

    def test_a_comment_is_no_code(self) -> None:
        source = without_comments('// A `{:?}` here would show the key.\nfn nothing() {}\n')
        self.assertEqual(printing.findings_of("crates/gateway/src/log.rs", source), [])


class Dependencies(unittest.TestCase):
    @staticmethod
    def manifest(crate: str, **tables: dict) -> dict:
        package = {"name": crate} | {key: {"workspace": True} for key in dependencies.INHERITED}
        return {"package": package, "lints": {"workspace": True}} | tables

    def findings(self, crate: str, **tables: dict) -> list[str]:
        return dependencies.manifest_findings("Cargo.toml", self.manifest(crate, **tables))

    def test_the_allowed_direction_passes(self) -> None:
        shared = {"workspace": True}
        self.assertEqual(self.findings("bevaring-backend", dependencies={"bevaring-core": shared}), [])
        # SQLite may be linked into tests.
        self.assertEqual(self.findings("bevaring-backend", **{"dev-dependencies": {"rusqlite": shared}}), [])

    def test_a_dependency_against_the_direction_is_found(self) -> None:
        shared = {"workspace": True}
        self.assertEqual(len(self.findings("bevaring-core", dependencies={"bevaring-backend": shared})), 1)
        self.assertEqual(len(self.findings("bevaring-ui", **{"dev-dependencies": {"bevaring-backend": shared}})), 1)

    def test_a_reserved_crate_is_found_outside_its_users(self) -> None:
        shared = {"workspace": True}
        self.assertEqual(len(self.findings("bevaring-ui", dependencies={"worker": shared})), 1)
        self.assertEqual(len(self.findings("bevaring-ui", dependencies={"http": shared})), 1)
        self.assertEqual(len(self.findings("bevaring-gateway", dependencies={"leptos": shared})), 1)
        self.assertEqual(len(self.findings("bevaring-gateway", dependencies={"rusqlite": shared})), 1)
        # A dependency for one target only is a dependency.
        for_wasm = {"cfg(target_arch = \"wasm32\")": {"dependencies": {"worker": shared}}}
        self.assertEqual(len(self.findings("bevaring-ui", target=for_wasm)), 1)
        self.assertEqual(self.findings("bevaring-gateway", target=for_wasm), [])

    def test_an_inner_crate_uses_only_the_libraries_decided_for_it(self) -> None:
        shared = {"workspace": True}
        self.assertEqual(self.findings("bevaring-core", dependencies={"time": shared, "uuid": shared}), [])
        self.assertEqual(len(self.findings("bevaring-core", dependencies={"tokio": shared})), 1)
        self.assertEqual(len(self.findings("bevaring-backend", dependencies={"serde": shared})), 1)
        self.assertEqual(len(self.findings("bevaring-i18n", dependencies={"thiserror": shared})), 1)
        # An outer crate chooses its libraries itself; tests may use any.
        self.assertEqual(self.findings("bevaring-ui", dependencies={"serde": shared}), [])
        self.assertEqual(self.findings("bevaring-core", **{"dev-dependencies": {"proptest": shared}}), [])

    def test_versions_and_settings_of_its_own_are_found(self) -> None:
        self.assertEqual(len(self.findings("bevaring-core", dependencies={"uuid": "1"})), 1)
        self.assertEqual(len(self.findings("bevaring-core", **{"build-dependencies": {"cc": {"workspace": True}}})), 1)
        manifest = self.manifest("bevaring-core")
        manifest["package"]["edition"] = "2021"
        del manifest["lints"]
        self.assertEqual(len(dependencies.manifest_findings("Cargo.toml", manifest)), 2)

    def test_a_crate_without_a_rule_is_found(self) -> None:
        self.assertEqual(len(self.findings("bevaring-shared")), 1)


class Versions(unittest.TestCase):
    COMMIT = "0123456789abcdef0123456789abcdef01234567"

    def test_the_pinned_node_version_passes(self) -> None:
        for content in ('node-version: "1.2.3"\n', "node-version: 1.2.3\n", "node-version: '1.2.3'\n"):
            self.assertEqual(versions.workflow_findings(versions.WORKFLOW, content, "1.2.3"), [], content)

    def test_another_node_version_is_found(self) -> None:
        for content in ("node-version: 1.2.4\n", 'node-version: "1.2"\n', "node-version: lts/*\n", "steps: []\n"):
            self.assertEqual(len(versions.workflow_findings(versions.WORKFLOW, content, "1.2.3")), 1, content)

    def test_every_workflow_that_states_a_node_version_states_the_pinned_one(self) -> None:
        other = f"{versions.WORKFLOWS}/other.yml"
        self.assertEqual(versions.workflow_findings(other, "steps: []\n", "1.2.3"), [])
        self.assertEqual(versions.workflow_findings(other, "node-version: 1.2.3\n", "1.2.3"), [])
        self.assertEqual(len(versions.workflow_findings(other, "node-version: 1.2.4\n", "1.2.3")), 1)
        two = "node-version: 1.2.3\nnode-version: 1.2.4\n"
        self.assertEqual(len(versions.workflow_findings(other, two, "1.2.3")), 1)

    def test_a_changed_pin_is_found_wherever_it_is_repeated(self) -> None:
        load = versions.load_toml

        def changed(name: str) -> dict:
            data = load(name)
            if name == "tools/versions.toml":
                data["rust"]["toolchain"] = "1.0.0"
                data["cloudflare"] |= {"worker": "0.0.1", "wrangler": "0.0.1", "compatibility-date": "2000-01-01"}
                data["leptos"]["leptos"] = "0.0.1"
                data["node"]["version"] = "0.0.1"
            return data

        with mock.patch.object(versions, "load_toml", changed):
            findings = versions.check()
        for place in (
            "rust-toolchain.toml: channel",
            "Cargo.toml: rust-version",
            "Cargo.toml: worker",
            "Cargo.toml: leptos",
            "Cargo.lock: worker",
            "Cargo.lock: leptos",
            "package.json: wrangler",
            "package-lock.json: wrangler",
            "wrangler.jsonc: compatibility_date",
            f"{versions.WORKFLOW}: node-version",
        ):
            self.assertTrue(any(finding.startswith(place) for finding in findings), place)
        # Nine places outside the workflows, and every workflow that states a version.
        self.assertEqual(len([finding for finding in findings if not finding.startswith(versions.WORKFLOWS)]), 9)


class Workflows(unittest.TestCase):
    COMMIT = "0123456789abcdef0123456789abcdef01234567"
    READ = {"contents": "read"}

    def workflow(self, *, uses: str | None = None, permissions: str = "permissions:\n  contents: read\n", on: str = "push") -> str:
        uses = uses or f"actions/checkout@{self.COMMIT}"
        return (
            f"name: Example\non:\n  {on}:\n\n# What the workflow may touch.\n{permissions}\n"
            f"jobs:\n  job:\n    runs-on: example\n    steps:\n      - name: Check out\n        uses: {uses} # v1.2.3\n"
        )

    def findings(self, content: str, allowed: dict[str, str] | None = READ) -> list[str]:
        return workflows.workflow_findings(".github/workflows/example.yml", content, allowed)

    def test_a_pinned_workflow_with_its_listed_permissions_passes(self) -> None:
        self.assertEqual(self.findings(self.workflow()), [])
        pages = "permissions:\n  contents: read\n  pages: write # to publish\n\n  id-token: write\n"
        allowed = {"contents": "read", "pages": "write", "id-token": "write"}
        self.assertEqual(self.findings(self.workflow(permissions=pages), allowed), [])

    def test_a_tag_a_branch_or_a_short_hash_is_not_a_pin(self) -> None:
        for reference in ("v7", "main", self.COMMIT[:12], self.COMMIT.upper()):
            findings = self.findings(self.workflow(uses=f"actions/checkout@{reference}"))
            self.assertEqual(len(findings), 1, reference)
            self.assertIn("not pinned", findings[0])
        for uses in ("./.github/actions/local", "docker://example/image:1", "actions/checkout"):
            self.assertEqual(len(self.findings(self.workflow(uses=uses))), 1, uses)

    def test_an_action_in_a_comment_is_not_an_action(self) -> None:
        content = self.workflow() + "      # - uses: actions/checkout@v1\n"
        self.assertEqual(self.findings(content), [])

    def test_a_reusable_workflow_is_pinned_too(self) -> None:
        job = f"\n  other:\n    uses: owner/name/.github/workflows/shared.yml@{self.COMMIT}\n"
        self.assertEqual(self.findings(self.workflow() + job), [])
        job = "\n  other:\n    uses: owner/name/.github/workflows/shared.yml@main\n"
        self.assertEqual(len(self.findings(self.workflow() + job)), 1)

    def test_other_permissions_than_the_listed_ones_are_found(self) -> None:
        for permissions in (
            "permissions:\n  contents: write\n",
            "permissions:\n  contents: read\n  pages: write\n",
            "permissions: write-all\n",
            "permissions: read-all\n",
            "permissions: {}\n",
            "permissions:\n  contents: read\n  contents: read\n",
            "permissions:\n  - contents\n",
            "",
        ):
            findings = self.findings(self.workflow(permissions=permissions))
            self.assertEqual(len(findings), 1, permissions)
            self.assertIn("permissions", findings[0])

    def test_a_workflow_that_is_not_listed_is_found(self) -> None:
        findings = self.findings(self.workflow(), None)
        self.assertEqual(len(findings), 1)
        self.assertIn("not in the list of permissions", findings[0])

    def test_permissions_of_a_job_are_found(self) -> None:
        content = self.workflow() + "    permissions:\n      contents: write\n"
        findings = self.findings(content)
        self.assertEqual(len(findings), 1)
        self.assertIn("not for a job", findings[0])

    def test_permissions_stated_twice_are_found(self) -> None:
        content = self.workflow() + "permissions:\n  contents: write\n"
        self.assertEqual(len(self.findings(content)), 1)

    def test_an_event_that_hands_out_the_token_is_found(self) -> None:
        for event in workflows.FORBIDDEN_EVENTS:
            findings = self.findings(self.workflow(on=event))
            self.assertEqual(len(findings), 1, event)
            self.assertIn(event, findings[0])
        self.assertEqual(self.findings(self.workflow(on="pull_request")), [])

    def test_every_file_of_the_directory_is_judged(self) -> None:
        ci = self.workflow()
        with tree({".github/workflows/ci.yml": ci}) as root:
            self.assertEqual(workflows.check(root), [])
        with tree({".github/workflows/ci.yml": ci, ".github/workflows/publish.yaml": ci}) as root:
            findings = workflows.check(root)
            self.assertEqual(len(findings), 1)
            self.assertIn("publish.yaml: the workflow is not in the list", findings[0])
        with tree({".github/workflows/ci.yml": ci, ".github/workflows/notes.txt": "x"}) as root:
            self.assertEqual(len(workflows.check(root)), 1)
        with tree({".github/dependabot.yml": "version: 2\n"}) as root:
            findings = workflows.check(root)
            self.assertEqual(len(findings), 1)
            self.assertIn("ci.yml: the workflow is in the list of permissions and does not exist", findings[0])

    def test_an_action_of_the_repository_is_pinned_too(self) -> None:
        ci = self.workflow()
        action = "runs:\n  using: composite\n  steps:\n    - uses: actions/checkout@v1\n"
        with tree({".github/workflows/ci.yml": ci, ".github/actions/build/action.yml": action}) as root:
            findings = workflows.check(root)
            self.assertEqual(len(findings), 1)
            self.assertIn(".github/actions/build/action.yml", findings[0])


class Book(unittest.TestCase):
    FILES = {
        "docs/src/SUMMARY.md": "[Start](./start.md)\n\n- [Decisions](./adr/index.md)\n  - [One](./adr/0001-one.md)\n",
        "docs/src/start.md": "# Start\n",
        "docs/src/adr/index.md": "- [ADR 0001](0001-one.md)\n",
        "docs/src/adr/0001-one.md": "# ADR 0001: One\n\n**Status.** Accepted\n",
    }

    def findings(self, changes: dict[str, str | None]) -> list[str]:
        files = {path: content for path, content in (self.FILES | changes).items() if content is not None}
        with tree(files) as root:
            return book.check(root)

    def test_a_complete_book_passes(self) -> None:
        self.assertEqual(self.findings({}), [])

    def test_a_page_outside_the_table_of_contents_is_found(self) -> None:
        findings = self.findings({"docs/src/extra/page.md": "# Extra\n"})
        self.assertEqual(findings, ["docs/src/extra/page.md: the page is not in the table of contents"])

    def test_an_entry_without_a_page_is_found(self) -> None:
        self.assertEqual(len(self.findings({"docs/src/start.md": None})), 1)

    def test_a_decision_record_out_of_order_is_found(self) -> None:
        record = "# ADR 0003: Three\n\n**Status.** Accepted\n"
        summary = self.FILES["docs/src/SUMMARY.md"] + "  - [Three](./adr/0003-three.md)\n"
        index = self.FILES["docs/src/adr/index.md"] + "- [ADR 0003](0003-three.md)\n"
        changes = {"docs/src/SUMMARY.md": summary, "docs/src/adr/index.md": index}
        findings = self.findings(changes | {"docs/src/adr/0003-three.md": record})
        self.assertEqual(len(findings), 1)
        self.assertIn("without gaps", findings[0])

    def test_a_decision_record_without_its_marks_is_found(self) -> None:
        for content in (
            "# One\n\n**Status.** Accepted\n",
            "# ADR 0001: One\n",
            "# ADR 0001: One\n\n**Status.** Perhaps\n",
        ):
            self.assertEqual(len(self.findings({"docs/src/adr/0001-one.md": content})), 1, content)
        self.assertEqual(len(self.findings({"docs/src/adr/index.md": "# Decisions\n"})), 1)


class Rfcs(unittest.TestCase):
    FILES = {
        "rfcs/README.md": "- [001](./accepted/001-first.md)\n\nThe next free number is **002**.\n",
        "rfcs/accepted/001-first.md": "# RFC 001\n\n**Status.** Accepted.\n",
        "rfcs/proposed/.gitkeep": "",
        "rfcs/handoffs/001-first/01-part.md": "# Part\n",
    }

    def findings(self, changes: dict[str, str | None]) -> list[str]:
        files = {path: content for path, content in (self.FILES | changes).items() if content is not None}
        with tree(files) as root:
            return rfcs.check(root)

    def test_a_consistent_directory_passes(self) -> None:
        self.assertEqual(self.findings({}), [])

    def test_a_status_that_disagrees_with_the_folder_is_found(self) -> None:
        self.assertEqual(len(self.findings({"rfcs/accepted/001-first.md": "**Status.** Proposed.\n"})), 1)
        self.assertEqual(len(self.findings({"rfcs/accepted/001-first.md": "# No status\n"})), 1)

    def test_an_index_that_disagrees_is_found(self) -> None:
        index = "The next free number is **002**.\n"
        self.assertEqual(len(self.findings({"rfcs/README.md": index})), 1)
        index = self.FILES["rfcs/README.md"] + "- [009](./done/009-gone.md)\n"
        self.assertEqual(len(self.findings({"rfcs/README.md": index})), 1)

    def test_the_next_free_number_is_checked(self) -> None:
        index = self.FILES["rfcs/README.md"].replace("**002**", "**001**")
        self.assertEqual(len(self.findings({"rfcs/README.md": index})), 1)

    def test_a_number_used_twice_is_found(self) -> None:
        index = self.FILES["rfcs/README.md"] + "- [001](./proposed/001-second.md)\n"
        changes = {"rfcs/README.md": index, "rfcs/proposed/001-second.md": "**Status.** Proposed.\n"}
        self.assertEqual(len(self.findings(changes)), 1)

    def test_a_badly_named_file_is_found(self) -> None:
        self.assertEqual(len(self.findings({"rfcs/proposed/notes.md": "**Status.** Proposed.\n"})), 1)

    def test_a_handoff_without_its_rfc_is_found(self) -> None:
        self.assertEqual(len(self.findings({"rfcs/handoffs/007-other/01-part.md": "# Part\n"})), 1)
        proposed = {
            "rfcs/README.md": "- [001](./proposed/001-first.md)\n\nThe next free number is **002**.\n",
            "rfcs/accepted/001-first.md": None,
            "rfcs/proposed/001-first.md": "**Status.** Proposed.\n",
        }
        # Nobody implements a proposed RFC, so it has no handoff yet.
        self.assertEqual(len(self.findings(proposed)), 1)


def run() -> list[str]:
    """Run the tests. Returns the findings, one line per failed test."""
    suite = unittest.defaultTestLoader.loadTestsFromModule(__import__(__name__, fromlist=["x"]))
    result = unittest.TestResult()
    suite.run(result)
    findings = [f"{test.id()}: {trace.strip().splitlines()[-1]}" for test, trace in result.failures + result.errors]
    if result.testsRun == 0:
        findings.append("no self-test ran")
    return findings
