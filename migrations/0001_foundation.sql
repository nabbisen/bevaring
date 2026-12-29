-- Bevaring schema, migration 0001: the foundation.
--
-- Every table belongs to one plane, named in the comment above it:
--
--   directory  the control plane: tenants, users, memberships
--   reference  fixed vocabularies shared by all tenants
--   data       the records of a tenant
--
-- Rules for the data plane (docs/src/design/tenancy.md), checked by tests:
--   1. the primary key starts with tenant_id;
--   2. a foreign key to another data table is composite and includes
--      tenant_id, so a row cannot reference a row of another tenant;
--   3. every index starts with tenant_id;
--   4. a data table references no directory table, so that the two planes
--      can be placed in different databases.
--
-- Times are INTEGER milliseconds since the Unix epoch, in UTC.

-- plane: directory
CREATE TABLE tenant (
    tenant_id      TEXT    NOT NULL PRIMARY KEY,
    -- The rule of a slug, as the domain defines it: 3 to 40 characters;
    -- lowercase letters, digits and hyphens; starts with a letter; no two
    -- hyphens in a row; does not end with a hyphen. A test compares this
    -- constraint with the domain's own rule.
    --
    -- Two hyphens in a row are written `[-][-]`: a pattern that held them
    -- as they are would look like the start of a comment to a tool that
    -- splits statements without reading string literals.
    slug           TEXT    NOT NULL UNIQUE CHECK (
                       length(slug) BETWEEN 3 AND 40
                       AND slug GLOB '[a-z]*'
                       AND slug NOT GLOB '*[^a-z0-9-]*'
                       AND slug NOT GLOB '*[-][-]*'
                       AND slug NOT GLOB '*-'),
    display_name   TEXT    NOT NULL CHECK (length(display_name) BETWEEN 1 AND 200),
    default_locale TEXT    NOT NULL CHECK (default_locale IN ('en', 'ja')),
    status         TEXT    NOT NULL CHECK (status IN ('active', 'suspended')),
    created_at     INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- plane: directory
CREATE TABLE app_user (
    user_id      TEXT    NOT NULL PRIMARY KEY,
    display_name TEXT    NOT NULL CHECK (length(display_name) BETWEEN 1 AND 200),
    status       TEXT    NOT NULL CHECK (status IN ('active', 'inactive')),
    created_at   INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- plane: directory
CREATE TABLE membership (
    tenant_id     TEXT    NOT NULL REFERENCES tenant (tenant_id),
    user_id       TEXT    NOT NULL REFERENCES app_user (user_id),
    role          TEXT    NOT NULL CHECK (role IN (
                      'csm', 'cs_manager', 'integration_operator', 'tenant_admin', 'read_only')),
    account_scope TEXT    NOT NULL CHECK (account_scope IN ('all', 'assigned')),
    status        TEXT    NOT NULL CHECK (status IN ('active', 'inactive')),
    created_at    INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX membership_by_user ON membership (user_id, tenant_id);

-- plane: reference
CREATE TABLE source_kind (
    kind TEXT NOT NULL PRIMARY KEY
) STRICT, WITHOUT ROWID;

INSERT INTO source_kind (kind) VALUES ('demonstration');

-- plane: reference
CREATE TABLE touchpoint_kind (
    kind TEXT NOT NULL PRIMARY KEY
) STRICT, WITHOUT ROWID;

INSERT INTO touchpoint_kind (kind) VALUES
    ('support_ticket_opened'),
    ('support_ticket_resolved'),
    ('meeting'),
    ('usage_observation');

-- plane: data
-- The space of one tenant in this database. Every other data table hangs
-- from it. When tenants are placed in several databases, this table lists
-- the tenants that live in this one.
CREATE TABLE tenant_space (
    tenant_id  TEXT    NOT NULL PRIMARY KEY,
    created_at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- plane: data
-- owner_user_id names a user of the directory. It is not a foreign key,
-- because the directory may live in another database.
CREATE TABLE account (
    tenant_id     TEXT    NOT NULL REFERENCES tenant_space (tenant_id),
    account_id    TEXT    NOT NULL,
    name          TEXT    NOT NULL CHECK (length(name) BETWEEN 1 AND 200),
    owner_user_id TEXT,
    created_at    INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, account_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX account_by_name ON account (tenant_id, name, account_id);
CREATE INDEX account_by_owner ON account (tenant_id, owner_user_id, name, account_id);

-- plane: data
CREATE TABLE source (
    tenant_id        TEXT    NOT NULL REFERENCES tenant_space (tenant_id),
    source_id        TEXT    NOT NULL,
    kind             TEXT    NOT NULL REFERENCES source_kind (kind),
    display_name     TEXT    NOT NULL CHECK (length(display_name) BETWEEN 1 AND 200),
    last_received_at INTEGER,
    created_at       INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, source_id)
) STRICT, WITHOUT ROWID;

-- plane: data
-- account_id is NULL while the ticket is linked to no account.
CREATE TABLE support_ticket (
    tenant_id    TEXT    NOT NULL,
    ticket_id    TEXT    NOT NULL,
    account_id   TEXT,
    source_id    TEXT    NOT NULL,
    external_ref TEXT    NOT NULL CHECK (length(external_ref) BETWEEN 1 AND 200),
    subject      TEXT    NOT NULL CHECK (length(subject) <= 500),
    priority     TEXT    NOT NULL CHECK (priority IN ('low', 'normal', 'high', 'urgent')),
    opened_at    INTEGER NOT NULL,
    resolved_at  INTEGER CHECK (resolved_at IS NULL OR resolved_at >= opened_at),
    received_at  INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, ticket_id),
    UNIQUE (tenant_id, source_id, external_ref),
    FOREIGN KEY (tenant_id, account_id) REFERENCES account (tenant_id, account_id),
    FOREIGN KEY (tenant_id, source_id) REFERENCES source (tenant_id, source_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX support_ticket_by_account ON support_ticket (tenant_id, account_id, opened_at);

-- plane: data
-- account_id is NULL while the touchpoint is linked to no account.
CREATE TABLE touchpoint (
    tenant_id     TEXT    NOT NULL,
    touchpoint_id TEXT    NOT NULL,
    account_id    TEXT,
    source_id     TEXT    NOT NULL,
    kind          TEXT    NOT NULL REFERENCES touchpoint_kind (kind),
    occurred_at   INTEGER NOT NULL,
    received_at   INTEGER NOT NULL,
    summary       TEXT    NOT NULL CHECK (length(summary) <= 500),
    ticket_id     TEXT,
    PRIMARY KEY (tenant_id, touchpoint_id),
    FOREIGN KEY (tenant_id, account_id) REFERENCES account (tenant_id, account_id),
    FOREIGN KEY (tenant_id, source_id) REFERENCES source (tenant_id, source_id),
    FOREIGN KEY (tenant_id, ticket_id) REFERENCES support_ticket (tenant_id, ticket_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX touchpoint_by_account ON touchpoint (tenant_id, account_id, occurred_at);
