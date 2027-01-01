//! The request pipeline. The order of its checks is in the documentation of
//! the crate.

use bevaring_backend::UseCaseError;
use bevaring_backend::accounts::{account_detail, list_accounts};
use bevaring_backend::ports::{
    AccountStore, ChangeOutcome, Directory, DirectoryChanges, EvidenceStore, PortError,
    SessionStart,
};
use bevaring_core::access::{AccessError, Principal};
use bevaring_core::id::RequestReference;
use bevaring_core::time::Timestamp;
use bevaring_i18n::Locale;
use bevaring_ui::links::{self, Href, SIGN_IN_KEY_PARAMETER, SignInKey};
use bevaring_ui::{
    AccountDetailPage, AccountListPage, AccountListRow, Document, ErrorKind, ErrorPage, Frame,
    HomePage, Place, SignInHelp, SignInPage, SignedInPage,
};
use http::{Method, Response, StatusCode};

use crate::auth::{self, NewSession, authenticate, presenting_the_key};
use crate::config::{Config, ConfigError, DevelopmentSignIn, Environment};
use crate::form::{BODY_LIMIT, Form};
use crate::locale::{self, LocaleDecision};
use crate::log::Record;
use crate::request::{PageRequest, StatedLength, UnreadableRequest};
use crate::response::{self, PAGE_METHODS, Reply, SERVER_METHODS};
use crate::route::{Route, UNMATCHED};
use crate::secret::Secret;

#[cfg(test)]
mod tests;

/// A response, and the log entry of its request.
#[derive(Debug)]
pub struct Handled {
    /// The response.
    pub response: Response<String>,
    /// The log entry.
    pub record: Record,
}

/// What the head of a request allows next.
///
/// Only [`admit`] makes one, so that no request is answered, and no body is
/// read, before the checks of the head.
#[derive(Debug)]
pub enum Admission<'a> {
    /// The request is refused, and this is the answer.
    Refused(Box<Handled>),
    /// A `GET` or a `HEAD`: answer it with [`handle`]. Its body is not read.
    Read(ReadRequest<'a>),
    /// A `POST`: read its body with its count, and answer it with
    /// [`handle_post`].
    Post(PostRequest<'a>),
}

/// A `GET` or a `HEAD` that is admitted.
#[derive(Debug, Clone, Copy)]
pub struct ReadRequest<'a>(&'a PageRequest<'a>);

/// A `POST` whose head is admitted.
#[derive(Debug, Clone, Copy)]
pub struct PostRequest<'a>(&'a PageRequest<'a>);

/// What the pipeline decided, before it becomes a response.
struct Outcome {
    status: StatusCode,
    document: Document,
    route: &'static str,
    label: &'static str,
    detail: Option<String>,
    /// Where the response sends the person on.
    redirect: Option<Href>,
    /// The methods that are accepted where this one was not.
    allow: Option<&'static str>,
    /// The `Set-Cookie` value that signs the browser in.
    sign_in_cookie: Option<Secret<String>>,
}

impl Outcome {
    fn page(document: Document, route: &'static str) -> Self {
        Self {
            status: StatusCode::OK,
            document,
            route,
            label: "ok",
            detail: None,
            redirect: None,
            allow: None,
            sign_in_cookie: None,
        }
    }

    /// The answer to a sign-in that started a session: the cookie, and the
    /// way to the start page.
    fn signed_in(frame: &Frame<'_>, sign_in_cookie: Secret<String>) -> Self {
        let next = links::home();
        Self {
            // The answer is at another address, to be fetched with GET.
            status: StatusCode::SEE_OTHER,
            document: SignedInPage { next: &next }.render(frame),
            route: links::DEVELOPMENT_SIGN_IN,
            label: "signed_in",
            detail: None,
            redirect: Some(next),
            allow: None,
            sign_in_cookie: Some(sign_in_cookie),
        }
    }

    /// A request that is refused. The person is told why in general terms;
    /// nothing internal is said and nothing is logged beyond the outcome.
    fn refused(frame: &Frame<'_>, kind: ErrorKind, route: &'static str) -> Self {
        let (status, label) = match kind {
            ErrorKind::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            // There is no sign-in to send the person to yet. Until there
            // is, a request without a principal is refused outright.
            ErrorKind::Unauthenticated { .. } => (StatusCode::FORBIDDEN, "unauthenticated"),
            ErrorKind::Forbidden { .. } => (StatusCode::FORBIDDEN, "forbidden"),
            ErrorKind::MethodNotAllowed => (StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed"),
            ErrorKind::BadRequest => (StatusCode::BAD_REQUEST, "bad_request"),
            ErrorKind::Unavailable => (StatusCode::SERVICE_UNAVAILABLE, "unavailable"),
            ErrorKind::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "error"),
        };
        let document = ErrorPage {
            kind,
            reference: None,
        }
        .render(frame);
        Self {
            status,
            document,
            route,
            label,
            detail: None,
            redirect: None,
            allow: None,
            sign_in_cookie: None,
        }
    }

    /// The same refusal with another status and another label in the log.
    fn labelled(mut self, status: StatusCode, label: &'static str) -> Self {
        self.status = status;
        self.label = label;
        self
    }

    /// A method that is not accepted at this address. `allow` names those
    /// that are.
    fn method_not_allowed(frame: &Frame<'_>, route: &'static str, allow: &'static str) -> Self {
        let mut outcome = Self::refused(frame, ErrorKind::MethodNotAllowed, route);
        outcome.allow = Some(allow);
        outcome
    }

    /// A request the service failed to serve. The person gets a reference;
    /// the reason goes to the log.
    fn failed(
        frame: &Frame<'_>,
        kind: ErrorKind,
        route: &'static str,
        reference: &str,
        detail: String,
    ) -> Self {
        let mut outcome = Self::refused(frame, kind, route);
        outcome.document = ErrorPage {
            kind,
            reference: Some(reference),
        }
        .render(frame);
        outcome.detail = Some(detail);
        outcome
    }

    /// The outcome of a use case that did not produce its result.
    fn from_error(
        frame: &Frame<'_>,
        error: UseCaseError,
        route: &'static str,
        reference: &str,
    ) -> Self {
        match error {
            UseCaseError::Access(AccessError::PermissionDenied { permission }) => {
                Self::refused(frame, ErrorKind::Forbidden { permission }, route)
            }
            UseCaseError::Access(AccessError::NoMembership) | UseCaseError::NotFound => {
                Self::refused(frame, ErrorKind::NotFound, route)
            }
            UseCaseError::Port(PortError::Unavailable(detail)) => {
                Self::failed(frame, ErrorKind::Unavailable, route, reference, detail)
            }
            UseCaseError::Port(PortError::InvalidRecord(detail)) => {
                Self::failed(frame, ErrorKind::Internal, route, reference, detail)
            }
        }
    }
}

/// What the response and the log entry take from the request itself.
#[derive(Debug, Clone, Copy)]
struct Asked {
    /// The method as the log names it.
    method: &'static str,
    /// Whether the request was a `HEAD` request, which gets no body.
    head_only: bool,
    /// The language of the response, and whether to remember it.
    locale: LocaleDecision,
}

impl Asked {
    /// Reads a request.
    fn of(request: &PageRequest<'_>) -> Self {
        Self {
            method: method_name(request.method.as_str()),
            head_only: request.method == Method::HEAD,
            locale: locale::decide(request),
        }
    }

    /// What is known of a request that could not be read.
    fn of_unreadable(request: UnreadableRequest<'_>) -> Self {
        Self {
            method: method_name(request.method),
            head_only: request.method == "HEAD",
            // The request could not be read, so it chose no language.
            locale: LocaleDecision {
                locale: Locale::DEFAULT,
                remember: false,
            },
        }
    }
}

/// The method of a request as the log names it: one of the three the server
/// answers, or `OTHER`. The log never repeats what a request wrote.
fn method_name(method: &str) -> &'static str {
    match method {
        "GET" => "GET",
        "HEAD" => "HEAD",
        "POST" => "POST",
        _ => "OTHER",
    }
}

/// A frame for a page that is at no address and is shown to nobody in
/// particular.
const fn anonymous(locale: Locale) -> Frame<'static> {
    Frame {
        locale,
        place: Place::Nowhere,
        signed_in_as: None,
        tenant: None,
        demonstration: false,
    }
}

/// Turns an outcome into the response and the log entry of its request.
///
/// `environment` is `None` when the configuration could not be read.
fn respond(
    outcome: Outcome,
    asked: Asked,
    reference: &str,
    environment: Option<Environment>,
) -> Handled {
    let record = Record {
        reference: reference.to_owned(),
        method: asked.method,
        route: outcome.route,
        status: outcome.status.as_u16(),
        outcome: outcome.label,
        detail: outcome.detail,
        duration_ms: None,
    };
    let reply = Reply {
        status: outcome.status,
        body: outcome.document.into_string(),
        locale: asked.locale,
        head_only: asked.head_only,
        location: outcome.redirect.map(|href| href.to_string()),
        allow: outcome.allow,
        sign_in_cookie: outcome.sign_in_cookie,
    };
    Handled {
        response: response::build(reply, environment),
        record,
    }
}

/// Decides from the head of a request what happens next. Nothing of a body
/// is read before this.
///
/// `reference` is the correlation identifier of the request.
#[must_use]
pub fn admit<'a>(config: &Config, request: &'a PageRequest<'a>, reference: &str) -> Admission<'a> {
    let asked = Asked::of(request);
    let frame = anonymous(asked.locale.locale);

    // 1. Nothing but these three methods is answered.
    let refusal = if request.method == Method::GET || request.method == Method::HEAD {
        return Admission::Read(ReadRequest(request));
    } else if request.method != Method::POST {
        Outcome::method_not_allowed(&frame, UNMATCHED, SERVER_METHODS)
    // 2. A `POST` that a browser says comes from another origin.
    } else if request.cross_site {
        Outcome::refused(&frame, ErrorKind::BadRequest, UNMATCHED)
            .labelled(StatusCode::FORBIDDEN, "cross_site")
    // 3. A body that is not named as a form, or is said to be too long.
    } else if !request.form_content {
        Outcome::refused(&frame, ErrorKind::BadRequest, UNMATCHED)
            .labelled(StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported_media_type")
    } else {
        match request.stated_length {
            StatedLength::Unsaid => return Admission::Post(PostRequest(request)),
            StatedLength::Number(length)
                if usize::try_from(length).is_ok_and(|length| length <= BODY_LIMIT) =>
            {
                return Admission::Post(PostRequest(request));
            }
            StatedLength::Number(_) => too_large(&frame),
            StatedLength::NotANumber => Outcome::refused(&frame, ErrorKind::BadRequest, UNMATCHED),
        }
    };
    Admission::Refused(Box::new(respond(
        refusal,
        asked,
        reference,
        Some(config.environment()),
    )))
}

/// Answers a `GET` or a `HEAD`. It is bound to the ports that read, so it has
/// no way to change anything.
///
/// `now` is the instant the request is served at; signals are evaluated at
/// it. `reference` is the correlation identifier of the request.
pub async fn handle<S>(
    config: &Config,
    store: &S,
    request: ReadRequest<'_>,
    now: Timestamp,
    reference: &str,
) -> Handled
where
    S: Directory + AccountStore + EvidenceStore,
{
    let ReadRequest(request) = request;
    let asked = Asked::of(request);
    let outcome = read(config, store, request, now, reference, asked.locale.locale).await;
    respond(outcome, asked, reference, Some(config.environment()))
}

/// Answers a `POST`, with its body as far as it was read and counted.
///
/// `new` is what a sign-in is made of, `now` the instant of the request and
/// `reference` its correlation identifier: the log entry, an error page and
/// the audit record of a change all name the request by it.
pub async fn handle_post<S>(
    config: &Config,
    store: &S,
    request: PostRequest<'_>,
    body: &[u8],
    new: NewSession,
    now: Timestamp,
    reference: RequestReference,
) -> Handled
where
    S: Directory + DirectoryChanges,
{
    let PostRequest(request) = request;
    let asked = Asked::of(request);
    let frame = anonymous(asked.locale.locale);
    let reference_text = reference.to_string();

    // 3, continued. The body by its count, and then its grammar.
    let outcome = if body.len() > BODY_LIMIT {
        too_large(&frame)
    } else if let Some(form) = Form::parse(body) {
        // The one address that is answered before anybody is signed in: the
        // address of sign-in, for a form that presents the key.
        let development = (request.path == links::DEVELOPMENT_SIGN_IN)
            .then(|| presenting_the_key(config, request, form.field(SIGN_IN_KEY_PARAMETER)))
            .flatten();
        match development {
            // 8. The form of sign-in holds the key and nothing else.
            Some(_) if form.holds_other_than(&[SIGN_IN_KEY_PARAMETER]) => {
                Outcome::refused(&frame, ErrorKind::BadRequest, links::DEVELOPMENT_SIGN_IN)
            }
            Some(development) => {
                match auth::session_start(development, request, &new, now, reference) {
                    Ok(start) => {
                        let cookie = new.token.set_cookie(request.port);
                        sign_in(store, &start, cookie, &frame, &reference_text).await
                    }
                    Err(error) => Outcome::from_error(
                        &frame,
                        error.into(),
                        links::DEVELOPMENT_SIGN_IN,
                        &reference_text,
                    ),
                }
            }
            None => {
                refuse_post(
                    config,
                    store,
                    request,
                    now,
                    &reference_text,
                    asked.locale.locale,
                )
                .await
            }
        }
    } else {
        Outcome::refused(&frame, ErrorKind::BadRequest, UNMATCHED)
    };
    respond(outcome, asked, &reference_text, Some(config.environment()))
}

/// Answers a request when the configuration cannot be used: nothing is
/// served, and the reason goes to the log.
///
/// This is the answer to every request of such a Worker, also to one that
/// could not be read: `request` is the request as far as it could be.
#[must_use]
pub fn misconfigured(
    request: Result<&PageRequest<'_>, UnreadableRequest<'_>>,
    reference: &str,
    error: &ConfigError,
) -> Handled {
    let asked = match request {
        Ok(request) => Asked::of(request),
        Err(unreadable) => Asked::of_unreadable(unreadable),
    };
    let mut outcome = Outcome::failed(
        &anonymous(asked.locale.locale),
        ErrorKind::Internal,
        UNMATCHED,
        reference,
        error.to_string(),
    );
    outcome.label = "misconfigured";
    // Without a usable configuration the environment is unknown.
    respond(outcome, asked, reference, None)
}

/// Answers a request that could not be read, in a Worker whose
/// configuration can be used: a request of a Worker whose configuration
/// cannot is answered by [`misconfigured`].
///
/// Nothing of the request is used except its method, as the runtime names
/// it.
#[must_use]
pub fn malformed(
    request: UnreadableRequest<'_>,
    reference: &str,
    environment: Environment,
) -> Handled {
    let asked = Asked::of_unreadable(request);
    let outcome = Outcome::refused(
        &anonymous(asked.locale.locale),
        ErrorKind::BadRequest,
        UNMATCHED,
    );
    respond(outcome, asked, reference, Some(environment))
}

/// Answers a `POST` whose body could not be read to its end or to its
/// count. Nothing else is done with it.
#[must_use]
pub fn unreadable_body(config: &Config, request: PostRequest<'_>, reference: &str) -> Handled {
    let asked = Asked::of(request.0);
    let outcome = Outcome::refused(
        &anonymous(asked.locale.locale),
        ErrorKind::BadRequest,
        UNMATCHED,
    );
    respond(outcome, asked, reference, Some(config.environment()))
}

/// Answers a `POST` for which no session token could be made: the random
/// source of the runtime failed. Nothing is changed.
#[must_use]
pub fn random_source_failed(
    config: &Config,
    request: PostRequest<'_>,
    reference: &str,
    detail: String,
) -> Handled {
    let asked = Asked::of(request.0);
    let outcome = Outcome::failed(
        &anonymous(asked.locale.locale),
        ErrorKind::Internal,
        UNMATCHED,
        reference,
        detail,
    );
    respond(outcome, asked, reference, Some(config.environment()))
}

/// What a person who is not signed in is told to do.
fn sign_in_help(config: &Config) -> SignInHelp {
    if config.development_sign_in().is_some() {
        SignInHelp::DevelopmentLink
    } else {
        SignInHelp::Unavailable
    }
}

/// A body over the limit, by what is stated or by the count.
fn too_large(frame: &Frame<'_>) -> Outcome {
    Outcome::refused(frame, ErrorKind::BadRequest, UNMATCHED)
        .labelled(StatusCode::PAYLOAD_TOO_LARGE, "too_large")
}

/// The key is right, and the user it stands for is not an active user.
fn user_not_active(frame: &Frame<'_>) -> Outcome {
    let help = SignInHelp::DevelopmentUserMissing;
    Outcome::refused(
        frame,
        ErrorKind::Unauthenticated { help },
        links::DEVELOPMENT_SIGN_IN,
    )
}

/// Who is asking, or the answer to a request of nobody.
async fn identify<D: Directory>(
    config: &Config,
    directory: &D,
    request: &PageRequest<'_>,
    now: Timestamp,
    reference: &str,
    locale: Locale,
) -> Result<Principal, Box<Outcome>> {
    let frame = anonymous(locale);
    match authenticate(config, directory, request, now).await {
        Ok(Some(principal)) => Ok(principal),
        Ok(None) => {
            let help = sign_in_help(config);
            let kind = ErrorKind::Unauthenticated { help };
            Err(Box::new(Outcome::refused(&frame, kind, UNMATCHED)))
        }
        Err(error) => Err(Box::new(Outcome::from_error(
            &frame,
            error.into(),
            UNMATCHED,
            reference,
        ))),
    }
}

/// The page that offers to sign in, for a request that presented the key. It
/// is rendered as for nobody: no session is looked up, and nothing is
/// changed.
async fn offer<D: Directory>(
    directory: &D,
    development: &DevelopmentSignIn,
    locale: Locale,
    reference: &str,
) -> Outcome {
    let frame = anonymous(locale);
    match directory.principal(development.user()).await {
        Ok(Some(principal)) => {
            let page = SignInPage {
                name: principal.display_name(),
                key: SignInKey::new(development.key().expose()),
            };
            Outcome::page(page.render(&frame), links::DEVELOPMENT_SIGN_IN)
        }
        Ok(None) => user_not_active(&frame),
        Err(error) => {
            Outcome::from_error(&frame, error.into(), links::DEVELOPMENT_SIGN_IN, reference)
        }
    }
}

/// Starts the session of a sign-in, once, and answers by what came of it.
/// The user is not read before: the change asks whether they are active.
async fn sign_in<C: DirectoryChanges>(
    changes: &C,
    start: &SessionStart,
    cookie: Secret<String>,
    frame: &Frame<'_>,
    reference: &str,
) -> Outcome {
    match changes.start_session(start).await {
        Ok(ChangeOutcome::Applied) => Outcome::signed_in(frame, cookie),
        Ok(ChangeOutcome::NothingChanged) => user_not_active(frame),
        // Whether the change took place is not known, and no cookie is set.
        Err(PortError::Unavailable(detail) | PortError::InvalidRecord(detail)) => Outcome::failed(
            frame,
            ErrorKind::Unavailable,
            links::DEVELOPMENT_SIGN_IN,
            reference,
            detail,
        )
        .labelled(StatusCode::SERVICE_UNAVAILABLE, "unconfirmed"),
    }
}

/// A `POST` that the rules of sign-in do not answer. No address takes one:
/// a page is read, and that is all.
async fn refuse_post<D: Directory>(
    config: &Config,
    directory: &D,
    request: &PageRequest<'_>,
    now: Timestamp,
    reference: &str,
    locale: Locale,
) -> Outcome {
    let principal = match identify(config, directory, request, now, reference, locale).await {
        Ok(principal) => principal,
        Err(outcome) => return *outcome,
    };
    // The address of a `POST` is no page, so the answer is at no address.
    let signed_in = Frame {
        signed_in_as: Some(principal.display_name()),
        ..anonymous(locale)
    };
    match Route::parse(request.path) {
        Some(route) => Outcome::method_not_allowed(&signed_in, route.pattern(), PAGE_METHODS),
        None => Outcome::refused(&signed_in, ErrorKind::NotFound, UNMATCHED),
    }
}

/// A `GET` or a `HEAD`: who is asking, which page, whether they may see it.
async fn read<S>(
    config: &Config,
    store: &S,
    request: &PageRequest<'_>,
    now: Timestamp,
    reference: &str,
    locale: Locale,
) -> Outcome
where
    S: Directory + AccountStore + EvidenceStore,
{
    // 4. The one address that is answered before anybody is signed in is
    //    the address of sign-in, for a request that presents the key. A
    //    request for it without the key goes on like every other.
    if request.path == links::DEVELOPMENT_SIGN_IN {
        let presented = request.sign_in_key.as_ref().map(Secret::expose);
        if let Some(development) = presenting_the_key(config, request, presented) {
            return offer(store, development, locale, reference).await;
        }
    }
    //    Who is asking. Without an answer, the request learns nothing: not
    //    even which addresses exist.
    let principal = match identify(config, store, request, now, reference, locale).await {
        Ok(principal) => principal,
        Err(outcome) => return *outcome,
    };
    let signed_in = Frame {
        signed_in_as: Some(principal.display_name()),
        ..anonymous(locale)
    };

    // 5. Which page. An address that is no page has no place of its own.
    let Some(route) = Route::parse(request.path) else {
        return Outcome::refused(&signed_in, ErrorKind::NotFound, UNMATCHED);
    };
    let pattern = route.pattern();
    let path = route.href();
    let frame = Frame {
        place: Place::At(&path),
        ..signed_in
    };

    match &route {
        Route::Home => Outcome::page(
            HomePage {
                memberships: principal.memberships(),
            }
            .render(&frame),
            pattern,
        ),
        Route::Accounts { tenant } => {
            // 7. The tenant in the address is a selector. Only a membership
            //    turns it into a scope. A tenant that does not exist and a
            //    tenant the person is not a member of get the same answer.
            let Ok(scope) = principal.scope_for(tenant) else {
                return Outcome::refused(&frame, ErrorKind::NotFound, pattern);
            };
            let frame = Frame {
                tenant: Some(scope.tenant()),
                ..frame
            };
            match list_accounts(&scope, store, store, now).await {
                Ok(list) => {
                    let rows: Vec<AccountListRow<'_>> = list
                        .accounts
                        .iter()
                        .map(|overview| AccountListRow {
                            account: &overview.account,
                            evaluation: &overview.evaluation,
                        })
                        .collect();
                    let page = AccountListPage {
                        tenant: scope.tenant(),
                        rows: &rows,
                        parameters: list.parameters,
                        window: list.window,
                        unlinked_tickets: list.unlinked_tickets,
                    };
                    let frame = Frame {
                        demonstration: list.demonstration,
                        ..frame
                    };
                    Outcome::page(page.render(&frame), pattern)
                }
                Err(error) => Outcome::from_error(&frame, error, pattern, reference),
            }
        }
        Route::Account { tenant, account } => {
            let Ok(scope) = principal.scope_for(tenant) else {
                return Outcome::refused(&frame, ErrorKind::NotFound, pattern);
            };
            let frame = Frame {
                tenant: Some(scope.tenant()),
                ..frame
            };
            match account_detail(&scope, store, store, *account, now).await {
                Ok(detail) => {
                    let page = AccountDetailPage {
                        tenant: scope.tenant(),
                        account: &detail.account,
                        evaluation: &detail.evaluation,
                        parameters: detail.parameters,
                        tickets: &detail.tickets,
                        touchpoints: &detail.touchpoints,
                        timeline_truncated: detail.timeline_truncated,
                        sources: &detail.sources,
                        unlinked_tickets: detail.unlinked_tickets,
                    };
                    let frame = Frame {
                        demonstration: detail.demonstration,
                        ..frame
                    };
                    Outcome::page(page.render(&frame), pattern)
                }
                Err(error) => Outcome::from_error(&frame, error, pattern, reference),
            }
        }
    }
}
