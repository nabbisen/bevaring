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

from . import book, capabilities, contrast, dependencies, files, hygiene, layout, links, rfcs, sql, versions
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

    def test_migration_names(self) -> None:
        self.assertTrue(sql.MIGRATION_NAME.match("0001_foundation.sql"))
        self.assertIsNone(sql.MIGRATION_NAME.match("1_foundation.sql"))
        self.assertIsNone(sql.MIGRATION_NAME.match("0001-Foundation.sql"))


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

    def test_a_pinned_workflow_passes(self) -> None:
        content = f"- uses: actions/checkout@{self.COMMIT} # v1\n  with:\n    node-version: \"1.2.3\"\n"
        self.assertEqual(versions.workflow_findings(content, "1.2.3"), [])

    def test_a_tag_or_a_short_hash_is_not_a_pin(self) -> None:
        for reference in ("v7", "main", self.COMMIT[:12]):
            content = f"- uses: actions/checkout@{reference}\n  node-version: 1.2.3\n"
            self.assertEqual(len(versions.workflow_findings(content, "1.2.3")), 1, reference)

    def test_another_node_version_is_found(self) -> None:
        self.assertEqual(len(versions.workflow_findings("node-version: 1.2.4\n", "1.2.3")), 1)
        self.assertEqual(len(versions.workflow_findings("steps: []\n", "1.2.3")), 1)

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
        self.assertEqual(len(findings), 10)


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
