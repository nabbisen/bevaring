-- Bevaring schema, migration 0002: sessions and the audit record of the
-- control plane.
--
-- The planes and the rules of migration 0001 hold here as well.
--
-- An audit event is never changed, removed or replaced. No statement of
-- the catalogue does it, and the three triggers below refuse it. They stop
-- a mistake of the application, and not a person with the database's own
-- console.

-- plane: reference
CREATE TABLE sign_in_method (
    method TEXT NOT NULL PRIMARY KEY
) STRICT, WITHOUT ROWID;

INSERT INTO sign_in_method (method) VALUES ('development');

-- plane: reference
CREATE TABLE session_end_reason (
    reason TEXT NOT NULL PRIMARY KEY
) STRICT, WITHOUT ROWID;

INSERT INTO session_end_reason (reason) VALUES
    ('signed_out'),
    ('replaced');

-- plane: reference
CREATE TABLE directory_event_type (
    event_type TEXT NOT NULL PRIMARY KEY
) STRICT, WITHOUT ROWID;

INSERT INTO directory_event_type (event_type) VALUES
    ('session.started'),
    ('session.ended');

-- plane: directory
-- A session of one person. The session token itself is stored nowhere:
-- token_digest is what a request is looked up by. A session whose
-- lifetime has passed is not marked; ended_at and end_reason are set
-- together, when the session is ended before that.
CREATE TABLE session (
    session_id     TEXT    NOT NULL PRIMARY KEY,
    -- 64 characters and 64 bytes: the functions for text stop at a zero
    -- byte, and the length in bytes does not.
    token_digest   TEXT    NOT NULL UNIQUE CHECK (
                       length(token_digest) = 64
                       AND length(CAST(token_digest AS BLOB)) = 64
                       AND token_digest NOT GLOB '*[^0-9a-f]*'),
    user_id        TEXT    NOT NULL REFERENCES app_user (user_id),
    sign_in_method TEXT    NOT NULL REFERENCES sign_in_method (method),
    started_at     INTEGER NOT NULL,
    expires_at     INTEGER NOT NULL,
    ended_at       INTEGER,
    end_reason     TEXT    REFERENCES session_end_reason (reason),
    CHECK (expires_at > started_at),
    CHECK ((ended_at IS NULL) = (end_reason IS NULL)),
    CHECK (ended_at IS NULL OR ended_at < expires_at)
) STRICT, WITHOUT ROWID;

-- plane: directory
-- The audit record of the control plane. No column but event_type is a
-- foreign key: an event outlives the person and the thing it names.
-- detail is a JSON object with no white space between its parts, as
-- json() writes it, and nothing after it.
CREATE TABLE directory_audit_event (
    event_id          TEXT    NOT NULL PRIMARY KEY,
    occurred_at       INTEGER NOT NULL,
    event_type        TEXT    NOT NULL REFERENCES directory_event_type (event_type),
    actor_user_id     TEXT    NOT NULL,
    target_id         TEXT    NOT NULL,
    request_reference TEXT    NOT NULL,
    detail            TEXT    NOT NULL CHECK (
                          json_valid(detail) AND json_type(detail) = 'object'
                          AND detail = json(detail))
) STRICT, WITHOUT ROWID;

CREATE TRIGGER directory_audit_event_is_not_changed
BEFORE UPDATE ON directory_audit_event
BEGIN
    SELECT RAISE(ABORT, 'an audit event is never changed');
END;

CREATE TRIGGER directory_audit_event_is_not_removed
BEFORE DELETE ON directory_audit_event
BEGIN
    SELECT RAISE(ABORT, 'an audit event is never removed');
END;

-- INSERT OR REPLACE removes a row without running the trigger above.
CREATE TRIGGER directory_audit_event_is_not_replaced
BEFORE INSERT ON directory_audit_event
WHEN EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = NEW.event_id)
BEGIN
    SELECT RAISE(ABORT, 'an audit event is never replaced');
END;
