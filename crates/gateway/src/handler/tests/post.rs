//! Sign-in, and every other `POST`.

use core::cell::{Cell, RefCell};

use bevaring_backend::ports::{ChangeStamp, Replacement, SessionEnd};
use bevaring_core::access::TenantScope;
use bevaring_core::session::SignInMethod;

use super::*;

const SIGN_IN: &str = "http://localhost:8787/auth/development";

/// The token a sign-in of these tests makes, as a cookie writes it.
fn new_token_written() -> String {
    "77".repeat(SessionToken::BYTES)
}

/// The form of sign-in as a browser sends it.
fn key_form() -> Vec<u8> {
    format!("key={KEY}").into_bytes()
}

/// A body of exactly `length` bytes: a form with the key, and a second field
/// that fills the rest.
fn filled(key: &str, length: usize) -> Vec<u8> {
    let mut body = format!("key={key}&x=").into_bytes();
    body.resize(length, b'a');
    body
}

/// What the change of a [`Watched`] store comes to.
#[derive(Debug, Clone, Copy)]
enum Answer {
    /// What the store in memory says.
    AsMemory,
    /// The change takes place, and then the store reports a failure.
    ApplyThenFail,
    /// The store reports a record it cannot read.
    Unreadable,
}

/// A store that remembers the sign-ins it is asked to start, and counts what
/// is read of it as a directory.
#[derive(Debug)]
struct Watched {
    memory: MemoryStore,
    answer: Answer,
    asked: RefCell<Vec<SessionStart>>,
    read: Cell<u32>,
}

impl Watched {
    fn new(memory: MemoryStore, answer: Answer) -> Self {
        Self {
            memory,
            answer,
            asked: RefCell::new(Vec::new()),
            read: Cell::new(0),
        }
    }
}

impl Directory for Watched {
    async fn principal(&self, user: UserId) -> Result<Option<Principal>, PortError> {
        self.read.set(self.read.get() + 1);
        self.memory.principal(user).await
    }

    async fn session_user(
        &self,
        digest: &TokenDigest,
        at: Timestamp,
    ) -> Result<Option<UserId>, PortError> {
        self.read.set(self.read.get() + 1);
        self.memory.session_user(digest, at).await
    }
}

impl DirectoryChanges for Watched {
    async fn start_session(&self, start: &SessionStart) -> Result<ChangeOutcome, PortError> {
        self.asked.borrow_mut().push(start.clone());
        match self.answer {
            Answer::AsMemory => self.memory.start_session(start).await,
            Answer::ApplyThenFail => {
                let outcome = self.memory.start_session(start).await?;
                assert_eq!(outcome, ChangeOutcome::Applied);
                Err(PortError::Unavailable("the answer was lost".to_owned()))
            }
            Answer::Unreadable => Err(PortError::InvalidRecord("no outcome".to_owned())),
        }
    }

    async fn end_session(&self, end: &SessionEnd) -> Result<ChangeOutcome, PortError> {
        self.memory.end_session(end).await
    }
}

/// Serves a `POST` with a store that has only what a `POST` asks of one.
fn serve_post<S>(
    store: &S,
    config: &Config,
    request: http::request::Builder,
    body: &[u8],
) -> Handled
where
    S: Directory + DirectoryChanges,
{
    let parts = parts(request);
    let request = PageRequest::from_parts(&parts);
    match admit(config, &request, "ref-1") {
        Admission::Refused(handled) => *handled,
        Admission::Post(post) => block_on(handle_post(
            config,
            store,
            post,
            body,
            new_session(),
            now(),
            post_reference(),
        )),
        Admission::Read(_) => panic!("a POST is admitted to be read"),
    }
}

/// Asserts the answer of a `POST` that signed nobody in: no cookie, no way on.
fn assert_refused(handled: &Handled, status: u16, outcome: &str, route: &str, case: &str) {
    assert_eq!(handled.record.status, status, "{case}");
    assert_eq!(handled.response.status().as_u16(), status, "{case}");
    assert_eq!(handled.record.outcome, outcome, "{case}");
    assert_eq!(handled.record.route, route, "{case}");
    assert_eq!(handled.record.method, "POST", "{case}");
    assert_eq!(header(handled, "set-cookie"), None, "{case}");
    assert_eq!(header(handled, "location"), None, "{case}");
    assert_eq!(header(handled, "cache-control"), Some("no-store"), "{case}");
    assert!(
        texts(handled, "body > section.environment:first-child").len() == 1,
        "{case}"
    );
    assert!(!handled.response.body().contains(KEY), "{case}");
    assert!(!handled.record.to_string().contains(KEY), "{case}");
}

// --- the link --------------------------------------------------------------

#[test]
fn the_link_offers_to_sign_in_and_changes_nothing() {
    let store = store();
    let before = format!("{store:?}");
    let config = config(MANAGER);
    let uri = format!("{SIGN_IN}?key={KEY}");
    let handled = serve_with(&store, &config, Request::get(&uri));
    assert_eq!(handled.response.status(), StatusCode::OK);
    assert_eq!(texts(&handled, "h1"), ["Sign in to this demonstration"]);
    assert_eq!(
        texts(&handled, "main p"),
        ["You will be signed in as Mika Manager."]
    );
    assert_eq!(texts(&handled, "main form button"), ["Sign in"]);
    assert!(texts(&handled, "header .who").is_empty());
    assert_eq!(header(&handled, "set-cookie"), None);
    assert_eq!(handled.record.route, "/auth/development");
    assert_eq!(handled.record.outcome, "ok");
    assert!(!handled.record.to_string().contains(KEY));

    // The page is the same for a browser that is signed in already, and for
    // one that is signed in as somebody else.
    for user in [MANAGER, OUTSIDER] {
        let again = serve_with(&store, &config, signed_in_as(user, Request::get(&uri)));
        assert_eq!(again.response.body(), handled.response.body(), "{user}");
    }
    let head = serve_with(&store, &config, Request::head(&uri));
    assert_eq!(head.response.status(), StatusCode::OK);
    assert_eq!(head.response.headers(), handled.response.headers());
    assert!(head.response.body().is_empty());
    assert_eq!(head.record.route, "/auth/development");

    // Nothing was changed by any of it.
    assert_eq!(format!("{store:?}"), before);
}

#[test]
fn the_language_links_of_the_offer_lead_to_the_offer_in_that_language() {
    let store = store();
    let config = config(MANAGER);
    let english = serve_with(
        &store,
        &config,
        Request::get(format!("{SIGN_IN}?key={KEY}")),
    );
    let html = Html::parse_document(english.response.body());
    let selector = Selector::parse("nav.languages a[lang='ja']").unwrap();
    let href = html
        .select(&selector)
        .next()
        .unwrap()
        .value()
        .attr("href")
        .unwrap()
        .to_owned();
    let japanese = serve_with(
        &store,
        &config,
        Request::get(format!("http://localhost:8787{href}")),
    );
    assert_eq!(japanese.response.status(), StatusCode::OK);
    assert_eq!(texts(&japanese, "h1"), ["このデモ環境にサインイン"]);
    assert_eq!(
        texts(&japanese, "main p"),
        ["Mika Manager としてサインインします。"]
    );
    assert!(headers(&japanese, "set-cookie")[0].starts_with("bevaring_locale=ja;"));
}

#[test]
fn the_link_of_a_user_who_is_not_active_says_so_and_offers_nothing() {
    let handled = serve_with(
        &store(),
        &config(0xdead),
        Request::get(format!("{SIGN_IN}?key={KEY}")),
    );
    assert_eq!(handled.response.status(), StatusCode::FORBIDDEN);
    assert!(
        handled
            .response
            .body()
            .contains("is not an active user in this database")
    );
    assert!(texts(&handled, "main form").is_empty());
    assert_eq!(handled.record.outcome, "unauthenticated");
    assert_eq!(handled.record.route, "/auth/development");
}

#[test]
fn the_link_of_a_directory_that_cannot_answer_is_an_outage() {
    let mut store = store();
    store.set_unavailable(true);
    let handled = serve_with(
        &store,
        &config(MANAGER),
        Request::get(format!("{SIGN_IN}?key={KEY}")),
    );
    assert_eq!(handled.response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(texts(&handled, "main .reference"), ["Reference: ref-1"]);
    assert_eq!(handled.record.outcome, "unavailable");
    assert_eq!(handled.record.route, "/auth/development");
}

#[test]
fn the_link_is_answered_at_a_loopback_host_and_a_configured_environment_only() {
    for (config, host) in [
        (config(MANAGER), "bevaring.example"),
        (config(MANAGER), "192.0.2.10:8787"),
        (config_without_sign_in("local"), "localhost:8787"),
        (config_without_sign_in("production"), "localhost:8787"),
    ] {
        let uri = format!("http://{host}/auth/development?key={KEY}");
        let handled = serve_with(&store(), &config, Request::get(&uri));
        assert_eq!(handled.response.status(), StatusCode::FORBIDDEN, "{uri}");
        assert_eq!(handled.record.outcome, "unauthenticated", "{uri}");
        assert_eq!(handled.record.route, "unmatched", "{uri}");
        assert!(texts(&handled, "main form").is_empty(), "{uri}");
        assert!(!handled.response.body().contains(KEY), "{uri}");
    }
}

#[test]
fn the_first_key_of_an_address_counts() {
    let store = store();
    let config = config(MANAGER);
    for (query, status) in [
        (format!("key={KEY}&key=wrong"), StatusCode::OK),
        (format!("key=wrong&key={KEY}"), StatusCode::FORBIDDEN),
        (format!("x=1&key={KEY}"), StatusCode::OK),
        // The name of a parameter is read the way a form writes it.
        (format!("%6bey={KEY}"), StatusCode::OK),
        (format!("KEY={KEY}"), StatusCode::FORBIDDEN),
        (format!("key={KEY}%20"), StatusCode::FORBIDDEN),
        (format!("key=%20{KEY}"), StatusCode::FORBIDDEN),
        (String::new(), StatusCode::FORBIDDEN),
    ] {
        let uri = format!("{SIGN_IN}?{query}");
        let handled = serve_with(&store, &config, Request::get(&uri));
        assert_eq!(handled.response.status(), status, "{query}");
    }
}

#[test]
fn the_address_of_sign_in_without_the_key_is_no_page_for_a_person_who_is_signed_in() {
    let store = store();
    let config = config(MANAGER);
    for uri in [SIGN_IN.to_owned(), format!("{SIGN_IN}?key=guess")] {
        for request in [Request::get(&uri), Request::head(&uri), form_post(&uri)] {
            let handled = serve_with(&store, &config, signed_in(request));
            assert_eq!(handled.response.status(), StatusCode::NOT_FOUND, "{uri}");
            assert_eq!(handled.record.outcome, "not_found", "{uri}");
            assert_eq!(handled.record.route, "unmatched", "{uri}");
        }
    }
    // The address is exact: a key at another address is nothing.
    for path in ["/auth/development/", "/auth", "/auth/development/x"] {
        let uri = format!("http://localhost:8787{path}?key={KEY}");
        let handled = serve_with(&store, &config, Request::get(&uri));
        assert_not_signed_in(&handled, path);
    }
}

// --- the button -------------------------------------------------------------

#[test]
fn the_form_with_the_key_starts_a_session_and_sets_its_cookie() {
    let store = Watched::new(store(), Answer::AsMemory);
    let config = config(MANAGER);
    let handled = serve_post(&store, &config, form_post(SIGN_IN), &key_form());
    assert_eq!(handled.response.status(), StatusCode::SEE_OTHER);
    assert_eq!(header(&handled, "location"), Some("/"));
    let pair = format!("bevaring_session_8787={}", new_token_written());
    assert_eq!(
        headers(&handled, "set-cookie"),
        [format!("{pair}; Path=/; HttpOnly; SameSite=Lax").as_str()]
    );
    assert_eq!(texts(&handled, "h1"), ["Signed in"]);
    assert_eq!(texts(&handled, "main a"), ["Continue to the start page"]);
    assert_eq!(handled.record.method, "POST");
    assert_eq!(handled.record.route, "/auth/development");
    assert_eq!(handled.record.outcome, "signed_in");
    assert_eq!(handled.record.status, 303);

    // The token is in the cookie and nowhere else, and the key is nowhere.
    for secret in [new_token_written().as_str(), KEY] {
        assert!(!handled.response.body().contains(secret));
        assert!(!handled.record.to_string().contains(secret));
        assert!(!format!("{handled:?}").contains(secret));
    }

    // What was asked: once, of the development user of the configuration.
    let token = new_session().token;
    assert_eq!(
        *store.asked.borrow(),
        [SessionStart {
            user: UserId::from_uuid(Uuid::from_u128(MANAGER)),
            method: SignInMethod::Development,
            session: new_session().session,
            digest: digest_of(token),
            expires_at: now().plus(SESSION_LIFETIME),
            stamp: ChangeStamp {
                at: now(),
                event: new_session().started,
                reference: post_reference(),
            },
            replaces: None,
        }]
    );
    // The log entry and the audit record name the request alike.
    assert_eq!(handled.record.reference, post_reference().to_string());

    // The cookie is what signs the browser in.
    let page = serve_with(
        &store.memory,
        &config,
        Request::get("http://localhost:8787/").header("cookie", &pair),
    );
    assert_eq!(page.response.status(), StatusCode::OK);
    assert_eq!(texts(&page, "header .who"), ["Signed in as Mika Manager"]);
    assert_eq!(header(&page, "set-cookie"), None);

    // The language the address of the form asks for is the language of the
    // answer.
    let japanese = serve_post(
        &Watched::new(self::store(), Answer::AsMemory),
        &config,
        form_post(&format!("{SIGN_IN}?lang=ja")),
        &key_form(),
    );
    assert_eq!(texts(&japanese, "h1"), ["サインインしました"]);
}

#[test]
fn each_server_of_a_host_has_a_cookie_of_its_own() {
    let store = store();
    let config = config(MANAGER);
    for (uri, name) in [
        (
            "http://localhost:8788/auth/development",
            "bevaring_session_8788",
        ),
        ("http://127.0.0.1/auth/development", "bevaring_session"),
    ] {
        let store = self::store();
        let handled = serve_body(&store, &config, form_post(uri), &key_form());
        assert_eq!(
            header(&handled, "set-cookie").unwrap(),
            format!(
                "{name}={}; Path=/; HttpOnly; SameSite=Lax",
                new_token_written()
            ),
            "{uri}"
        );
    }
    // A browser sends both cookies to both; each server reads its own.
    let both = format!(
        "bevaring_session_8787={}; bevaring_session_8788={}",
        written(MANAGER),
        written(CSM)
    );
    for (port, name) in [(8787, "Mika Manager"), (8788, "Chika Csm")] {
        let page = serve_with(
            &store,
            &config,
            Request::get(format!("http://localhost:{port}/")).header("cookie", &both),
        );
        assert_eq!(
            texts(&page, "header .who"),
            [format!("Signed in as {name}")]
        );
    }
}

#[test]
fn a_sign_in_replaces_the_session_of_the_cookie_of_its_port() {
    let config = config(MANAGER);
    let open = |store: &Watched, token: &str| {
        serve_with(
            &store.memory,
            &config,
            Request::get("http://localhost:8787/")
                .header("cookie", format!("bevaring_session_8787={token}")),
        )
        .response
        .status()
    };

    let store = Watched::new(store(), Answer::AsMemory);
    let handled = serve_post(
        &store,
        &config,
        signed_in_as(CSM, form_post(SIGN_IN)),
        &key_form(),
    );
    assert_eq!(handled.record.outcome, "signed_in");
    assert_eq!(
        store.asked.borrow()[0].replaces,
        Some(Replacement {
            digest: digest_of(token_of(CSM)),
            event: new_session().ended,
        })
    );
    // The old cookie opens nothing, and the new one does.
    assert_eq!(open(&store, &written(CSM)), StatusCode::FORBIDDEN);
    assert_eq!(open(&store, &new_token_written()), StatusCode::OK);

    // Whether the session of a token lives is not asked before.
    let mut memory = self::store();
    memory.end_session_of(&digest_of(token_of(CSM)));
    let store = Watched::new(memory, Answer::AsMemory);
    let handled = serve_post(
        &store,
        &config,
        signed_in_as(CSM, form_post(SIGN_IN)),
        &key_form(),
    );
    assert_eq!(handled.record.outcome, "signed_in");
    assert!(store.asked.borrow()[0].replaces.is_some());

    // A cookie that is no token, and the cookie of another port, name no
    // session.
    for cookie in [
        format!("bevaring_session_8787={KEY}"),
        format!("bevaring_session_8788={}", written(CSM)),
    ] {
        let store = Watched::new(self::store(), Answer::AsMemory);
        let handled = serve_post(
            &store,
            &config,
            form_post(SIGN_IN).header("cookie", &cookie),
            &key_form(),
        );
        assert_eq!(handled.record.outcome, "signed_in", "{cookie}");
        assert_eq!(store.asked.borrow()[0].replaces, None, "{cookie}");
    }
}

#[test]
fn a_user_who_is_not_active_is_told_so_and_gets_no_cookie() {
    let store = Watched::new(store(), Answer::AsMemory);
    let handled = serve_post(&store, &config(0xdead), form_post(SIGN_IN), &key_form());
    assert_refused(
        &handled,
        403,
        "unauthenticated",
        "/auth/development",
        "not active",
    );
    assert!(
        handled
            .response
            .body()
            .contains("is not an active user in this database")
    );
    // The change was asked, once: nothing was read before it.
    assert_eq!(store.asked.borrow().len(), 1);
}

#[test]
fn a_change_that_may_or_may_not_have_happened_sets_no_cookie() {
    for answer in [Answer::ApplyThenFail, Answer::Unreadable] {
        let store = Watched::new(store(), answer);
        let handled = serve_post(
            &store,
            &config(MANAGER),
            signed_in_as(CSM, form_post(SIGN_IN)),
            &key_form(),
        );
        let case = format!("{answer:?}");
        assert_refused(&handled, 503, "unconfirmed", "/auth/development", &case);
        assert_eq!(
            texts(&handled, "main .reference"),
            [format!("Reference: {}", post_reference())],
            "{case}"
        );
        assert!(handled.record.is_failure(), "{case}");
        assert!(handled.record.detail.is_some(), "{case}");
        assert_eq!(store.asked.borrow().len(), 1, "{case}");
    }
}

#[test]
fn sign_in_reads_nothing_of_the_directory_before_or_after_its_change() {
    for (answer, user) in [
        (Answer::AsMemory, MANAGER),
        (Answer::AsMemory, 0xdead),
        (Answer::ApplyThenFail, MANAGER),
        (Answer::Unreadable, MANAGER),
    ] {
        let store = Watched::new(store(), answer);
        serve_post(
            &store,
            &config(user),
            signed_in_as(CSM, form_post(SIGN_IN)),
            &key_form(),
        );
        let case = format!("{answer:?} {user:#x}");
        assert_eq!(store.asked.borrow().len(), 1, "{case}");
        assert_eq!(store.read.get(), 0, "{case}");
    }
}

#[test]
fn a_sign_in_of_a_directory_that_cannot_answer_has_an_unknown_outcome() {
    let mut store = store();
    store.set_unavailable(true);
    let handled = serve_body(&store, &config(MANAGER), form_post(SIGN_IN), &key_form());
    assert_refused(
        &handled,
        503,
        "unconfirmed",
        "/auth/development",
        "failing directory",
    );
}

// --- the order of the checks -------------------------------------------------

/// The header fields of a request, by name and value.
type Fields<'a> = &'a [(&'a str, &'a str)];

/// A `POST` with these header fields and no others.
fn bare_post(uri: &str, fields: &[(&str, &str)]) -> http::request::Builder {
    fields
        .iter()
        .fold(Request::post(uri), |request, (name, value)| {
            request.header(*name, *value)
        })
}

const FORM: (&str, &str) = ("content-type", "application/x-www-form-urlencoded");
const CROSS: (&str, &str) = ("sec-fetch-site", "cross-site");
const PLAIN: (&str, &str) = ("content-type", "text/plain");

#[test]
fn a_post_is_refused_by_its_head_before_anything_else_is_looked_at() {
    // Nothing is read for any of these: the store fails if it is asked.
    let mut store = store();
    store.set_unavailable(true);
    let config = config(MANAGER);
    let key = key_form();
    // Each with the key and a session, which change nothing of the answer.
    let refused: &[(Fields<'_>, u16, &str)] = &[
        (&[FORM, CROSS], 403, "cross_site"),
        (&[FORM, ("sec-fetch-site", "same-site")], 403, "cross_site"),
        (&[FORM, ("sec-fetch-site", "none")], 403, "cross_site"),
        (&[PLAIN], 415, "unsupported_media_type"),
        (&[], 415, "unsupported_media_type"),
        (&[FORM, ("content-length", "16385")], 413, "too_large"),
        (
            &[FORM, ("content-length", "99999999999999999999999")],
            413,
            "too_large",
        ),
        (&[FORM, ("content-length", "x")], 400, "bad_request"),
        // Each check is answered before the next.
        (&[PLAIN, CROSS], 403, "cross_site"),
        (
            &[PLAIN, ("content-length", "16385")],
            415,
            "unsupported_media_type",
        ),
    ];
    for (fields, status, outcome) in refused {
        let case = format!("{fields:?}");
        let parts = parts(signed_in(bare_post(SIGN_IN, fields)));
        let request = PageRequest::from_parts(&parts);
        // Admitting is enough: no body is asked for.
        let Admission::Refused(handled) = admit(&config, &request, "ref-1") else {
            panic!("{case} is admitted");
        };
        assert_refused(&handled, *status, outcome, "unmatched", &case);
        assert!(texts(&handled, "header .who").is_empty(), "{case}");
        assert_eq!(header(&handled, "allow"), None, "{case}");
    }
    // A method that is not answered comes before the site of the request.
    let handled = serve_body(
        &store,
        &config,
        Request::put(SIGN_IN).header(CROSS.0, CROSS.1),
        &key,
    );
    assert_eq!(handled.response.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[test]
fn the_head_of_a_post_admits_a_form_of_a_length_within_the_limit() {
    let config = config(MANAGER);
    for fields in [
        &[FORM][..],
        &[FORM, ("sec-fetch-site", "same-origin")],
        &[FORM, ("content-length", "0")],
        &[FORM, ("content-length", "16384")],
        &[FORM, ("content-length", "000000016384")],
        &[(
            "content-type",
            "Application/X-WWW-Form-URLEncoded; charset=utf-8",
        )],
    ] {
        let parts = parts(bare_post(SIGN_IN, fields));
        let request = PageRequest::from_parts(&parts);
        assert!(
            matches!(admit(&config, &request, "ref-1"), Admission::Post(_)),
            "{fields:?}"
        );
    }
    for request in [Request::get(SIGN_IN), Request::head(SIGN_IN)] {
        // A `GET` or a `HEAD` that states a body is answered without it.
        let parts = parts(
            request
                .header(CROSS.0, CROSS.1)
                .header("content-length", "x"),
        );
        let request = PageRequest::from_parts(&parts);
        assert!(matches!(
            admit(&config, &request, "ref-1"),
            Admission::Read(_)
        ));
    }
}

#[test]
fn the_body_is_judged_by_its_count_and_grammar_and_then_by_who_asks() {
    let config = config(MANAGER);
    let guess = "x".repeat(KEY.len());
    let cases: &[(&str, Vec<u8>, u16, &str)] = &[
        // By count, whatever was stated.
        (SIGN_IN, filled(KEY, 16_385), 413, "too_large"),
        (SIGN_IN, filled(&guess, 16_385), 413, "too_large"),
        // Too large comes before no form.
        (SIGN_IN, vec![b'&'; 16_385], 413, "too_large"),
        // No form, also where nobody is asking and where the key is in it.
        (SIGN_IN, b"&".to_vec(), 400, "bad_request"),
        (
            SIGN_IN,
            format!("key={KEY}&").into_bytes(),
            400,
            "bad_request",
        ),
        (
            SIGN_IN,
            format!("key={KEY}&key={KEY}").into_bytes(),
            400,
            "bad_request",
        ),
        (
            "http://localhost:8787/t/alpha/accounts",
            b"a".to_vec(),
            400,
            "bad_request",
        ),
        // A form of the whole limit is read: without the key it is nobody's.
        (SIGN_IN, filled(&guess, 16_384), 403, "unauthenticated"),
        // Without the key nothing is learned of the address.
        (SIGN_IN, Vec::new(), 403, "unauthenticated"),
        (SIGN_IN, b"key=guess&x=1".to_vec(), 403, "unauthenticated"),
        (SIGN_IN, b"Key=1".to_vec(), 403, "unauthenticated"),
    ];
    for (uri, body, status, outcome) in cases {
        let case = format!("{uri} {} bytes", body.len());
        let store = Watched::new(store(), Answer::AsMemory);
        let handled = serve_post(
            &store,
            &config,
            form_post(uri).header("content-length", "5"),
            body,
        );
        assert_refused(&handled, *status, outcome, "unmatched", &case);
        assert!(store.asked.borrow().is_empty(), "{case}");
    }
    // A stated length that is no number is answered by the head, before the
    // body is counted.
    let store = Watched::new(self::store(), Answer::AsMemory);
    let handled = serve_post(
        &store,
        &config,
        form_post(SIGN_IN).header("content-length", "x"),
        &filled(KEY, 16_385),
    );
    assert_refused(&handled, 400, "bad_request", "unmatched", "stated");

    // The key in the address of a `POST` is not read.
    let store = Watched::new(self::store(), Answer::AsMemory);
    let handled = serve_post(
        &store,
        &config,
        form_post(&format!("{SIGN_IN}?key={KEY}")),
        b"",
    );
    assert_refused(
        &handled,
        403,
        "unauthenticated",
        "unmatched",
        "in the address",
    );

    // With the key, a second field is refused, and the refusal says where.
    for body in [format!("key={KEY}&x=1").into_bytes(), filled(KEY, 16_384)] {
        let store = Watched::new(self::store(), Answer::AsMemory);
        let handled = serve_post(&store, &config, form_post(SIGN_IN), &body);
        assert_refused(
            &handled,
            400,
            "bad_request",
            "/auth/development",
            "a second field",
        );
        assert!(store.asked.borrow().is_empty());
    }
}

#[test]
fn the_rules_of_sign_in_hold_for_a_loopback_host_and_a_configured_environment_only() {
    for (config, uri) in [
        (config(MANAGER), "http://bevaring.example/auth/development"),
        (config(MANAGER), "http://192.0.2.10:8787/auth/development"),
        (config_without_sign_in("local"), SIGN_IN),
        (config_without_sign_in("production"), SIGN_IN),
    ] {
        let store = Watched::new(store(), Answer::AsMemory);
        let handled = serve_post(&store, &config, form_post(uri), &key_form());
        assert_refused(&handled, 403, "unauthenticated", "unmatched", uri);
        assert!(store.asked.borrow().is_empty(), "{uri}");
    }
}

#[test]
fn a_post_to_a_page_is_refused_by_its_method_and_to_no_page_is_not_found() {
    let store = store();
    let config = config(MANAGER);
    for (path, route) in [
        ("/", "/"),
        ("/t/alpha/accounts", "/t/{tenant}/accounts"),
        // Whether the tenant is the person's is not asked of a `POST`.
        ("/t/beta/accounts", "/t/{tenant}/accounts"),
    ] {
        let uri = format!("http://localhost:8787{path}");
        let handled = serve_body(&store, &config, signed_in(form_post(&uri)), &key_form());
        assert_refused(&handled, 405, "method_not_allowed", route, path);
        assert_eq!(header(&handled, "allow"), Some("GET, HEAD"), "{path}");
        assert_eq!(
            texts(&handled, "header .who"),
            ["Signed in as Mika Manager"],
            "{path}"
        );
        // The address of a `POST` is no page: the language links lead to the
        // start page.
        assert!(
            handled.response.body().contains("href=\"/?lang=ja\""),
            "{path}"
        );

        // Nobody is told nothing of what is a page.
        let nobody = serve_with(&store, &config, form_post(&uri));
        assert_refused(&nobody, 403, "unauthenticated", "unmatched", path);
    }
    let handled = serve_with(
        &store,
        &config,
        signed_in(form_post("http://localhost:8787/nothing")),
    );
    assert_refused(&handled, 404, "not_found", "unmatched", "/nothing");
    assert_eq!(header(&handled, "allow"), None);
}

#[test]
fn a_post_asks_the_directory_who_is_asking_and_no_more() {
    let mut store = store();
    store.set_unavailable(true);
    let config = config(MANAGER);
    let uri = "http://localhost:8787/";
    let handled = serve_with(&store, &config, signed_in(form_post(uri)));
    assert_refused(
        &handled,
        503,
        "unavailable",
        "unmatched",
        "failing directory",
    );
    // Without a well-formed cookie nothing is looked up.
    let handled = serve_with(&store, &config, form_post(uri));
    assert_refused(&handled, 403, "unauthenticated", "unmatched", "no cookie");
}

#[test]
fn a_body_that_cannot_be_read_and_a_token_that_cannot_be_made_change_nothing() {
    let config = config(MANAGER);
    let parts = parts(form_post(SIGN_IN));
    let request = PageRequest::from_parts(&parts);
    let Admission::Post(post) = admit(&config, &request, "ref-7") else {
        panic!("the head is refused");
    };
    let unreadable = unreadable_body(&config, post, "ref-7");
    assert_refused(&unreadable, 400, "bad_request", "unmatched", "unreadable");
    assert!(!unreadable.record.is_failure());

    let failed = random_source_failed(
        &config,
        post,
        "ref-7",
        "the random source of the runtime failed".to_owned(),
    );
    assert_refused(&failed, 500, "error", "unmatched", "no random");
    assert_eq!(texts(&failed, "main .reference"), ["Reference: ref-7"]);
    assert_eq!(
        failed.record.detail.as_deref(),
        Some("the random source of the runtime failed")
    );
}

#[test]
fn the_log_entry_of_a_post_holds_no_value_of_the_request() {
    let store = store();
    let config = config(MANAGER);
    let requests = [
        (form_post(SIGN_IN), key_form()),
        (
            form_post(SIGN_IN),
            format!("key={KEY}&field=value").into_bytes(),
        ),
        (form_post(SIGN_IN), b"field=value".to_vec()),
        (
            bare_post(SIGN_IN, &[("content-type", "text/quux")]),
            Vec::new(),
        ),
        (
            signed_in(form_post("http://localhost:8787/t/alpha/accounts")),
            b"field=value".to_vec(),
        ),
    ];
    for (request, body) in requests {
        let line = serve_body(&store, &config, request, &body)
            .record
            .to_string();
        for value in [
            KEY,
            "field",
            "value",
            "quux",
            "alpha",
            "localhost",
            &written(MANAGER),
            &new_token_written(),
        ] {
            assert!(!line.contains(value), "{value}: {line}");
        }
    }
}

// --- reading changes nothing -------------------------------------------------

#[test]
fn no_get_or_head_request_changes_anything() {
    let store = store();
    let before = format!("{store:?}");
    let config = config(MANAGER);
    for path in [
        "/".to_owned(),
        "/t/alpha/accounts".to_owned(),
        account_path("alpha", KITA),
        "/nothing".to_owned(),
        "/auth/development".to_owned(),
        format!("/auth/development?key={KEY}"),
    ] {
        let uri = format!("http://localhost:8787{path}");
        for request in [Request::get(&uri), Request::head(&uri)] {
            serve_with(&store, &config, signed_in(request));
        }
        serve_with(&store, &config, Request::get(&uri));
        assert_eq!(format!("{store:?}"), before, "{path}");
    }
}

/// A store that can be read and has no port that changes anything. Its
/// directory may hold a record of a user that cannot be read.
struct ReadingOnly {
    memory: MemoryStore,
    unreadable_user: bool,
}

impl Directory for ReadingOnly {
    async fn principal(&self, user: UserId) -> Result<Option<Principal>, PortError> {
        if self.unreadable_user {
            return Err(PortError::InvalidRecord("an unknown status".to_owned()));
        }
        self.memory.principal(user).await
    }

    async fn session_user(
        &self,
        digest: &TokenDigest,
        at: Timestamp,
    ) -> Result<Option<UserId>, PortError> {
        self.memory.session_user(digest, at).await
    }
}

impl AccountStore for ReadingOnly {
    async fn list(&self, scope: &TenantScope) -> Result<Vec<Account>, PortError> {
        self.memory.list(scope).await
    }

    async fn find(
        &self,
        scope: &TenantScope,
        account: AccountId,
    ) -> Result<Option<Account>, PortError> {
        self.memory.find(scope, account).await
    }
}

impl EvidenceStore for ReadingOnly {
    async fn sources(&self, scope: &TenantScope) -> Result<Vec<Source>, PortError> {
        self.memory.sources(scope).await
    }

    async fn high_priority_tickets(
        &self,
        scope: &TenantScope,
        since: Timestamp,
    ) -> Result<Vec<SupportTicket>, PortError> {
        self.memory.high_priority_tickets(scope, since).await
    }

    async fn high_priority_tickets_of(
        &self,
        scope: &TenantScope,
        account: AccountId,
        since: Timestamp,
    ) -> Result<Vec<SupportTicket>, PortError> {
        self.memory
            .high_priority_tickets_of(scope, account, since)
            .await
    }

    async fn touchpoints_of(
        &self,
        scope: &TenantScope,
        account: AccountId,
        limit: u32,
    ) -> Result<Vec<Touchpoint>, PortError> {
        self.memory.touchpoints_of(scope, account, limit).await
    }

    async fn unlinked_ticket_count(&self, scope: &TenantScope) -> Result<u32, PortError> {
        self.memory.unlinked_ticket_count(scope).await
    }
}

#[test]
fn a_store_that_cannot_change_anything_answers_get_and_head() {
    let store = ReadingOnly {
        memory: store(),
        unreadable_user: false,
    };
    let config = config(MANAGER);
    for uri in [
        format!("http://localhost:8787/auth/development?key={KEY}"),
        "http://localhost:8787/".to_owned(),
        "http://localhost:8787/t/alpha/accounts".to_owned(),
        format!("http://localhost:8787{}", account_path("alpha", KITA)),
    ] {
        let parts = parts(signed_in(Request::get(&uri)));
        let request = PageRequest::from_parts(&parts);
        let Admission::Read(read) = admit(&config, &request, "ref-1") else {
            panic!("a GET is not admitted as one");
        };
        let handled = block_on(handle(&config, &store, read, now(), "ref-1"));
        assert_eq!(handled.response.status(), StatusCode::OK, "{uri}");
    }
}

#[test]
fn the_link_of_a_record_that_cannot_be_read_is_an_error() {
    let store = ReadingOnly {
        memory: store(),
        unreadable_user: true,
    };
    let config = config(MANAGER);
    let parts = parts(Request::get(format!("{SIGN_IN}?key={KEY}")));
    let request = PageRequest::from_parts(&parts);
    let Admission::Read(read) = admit(&config, &request, "ref-1") else {
        panic!("a GET is not admitted as one");
    };
    let handled = block_on(handle(&config, &store, read, now(), "ref-1"));
    assert_eq!(handled.response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(handled.record.outcome, "error");
    assert_eq!(handled.record.route, "/auth/development");
    assert_eq!(texts(&handled, "main .reference"), ["Reference: ref-1"]);
}
