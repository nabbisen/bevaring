//! The request pipeline.

use bevaring_backend::UseCaseError;
use bevaring_backend::accounts::{account_detail, list_accounts};
use bevaring_backend::ports::{AccountStore, Directory, EvidenceStore, PortError};
use bevaring_core::access::AccessError;
use bevaring_core::time::Timestamp;
use bevaring_i18n::Locale;
use bevaring_ui::links::{self, Href};
use bevaring_ui::{
    AccountDetailPage, AccountListPage, AccountListRow, Document, ErrorKind, ErrorPage, Frame,
    HomePage, Place, SignInHelp, SignedInPage,
};
use http::{Method, Response, StatusCode};

use crate::auth::{self, Authentication, authenticate};
use crate::config::{Config, ConfigError, Environment};
use crate::locale::{self, LocaleDecision};
use crate::log::Record;
use crate::request::{PageRequest, UnreadableRequest};
use crate::response::{self, Reply};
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

/// What the pipeline decided, before it becomes a response.
struct Outcome {
    status: StatusCode,
    document: Document,
    route: &'static str,
    label: &'static str,
    detail: Option<String>,
    /// Where the response sends the person on.
    redirect: Option<Href>,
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
            sign_in_cookie: None,
        }
    }

    /// The answer to a request that presented the key of development
    /// sign-in: the cookie, and the way to the start page.
    fn signed_in(frame: &Frame<'_>, sign_in_cookie: Secret<String>) -> Self {
        let next = links::home();
        Self {
            // The answer is at another address, to be fetched with GET.
            status: StatusCode::SEE_OTHER,
            document: SignedInPage { next: &next }.render(frame),
            route: auth::DEVELOPMENT_SIGN_IN_PATH,
            label: "signed_in",
            detail: None,
            redirect: Some(next),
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
            sign_in_cookie: None,
        }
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

/// The method of a request as the log names it: one of the two the pages
/// accept, or `OTHER`. The log never repeats what a request wrote.
fn method_name(method: &str) -> &'static str {
    match method {
        "GET" => "GET",
        "HEAD" => "HEAD",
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
        sign_in_cookie: outcome.sign_in_cookie,
    };
    Handled {
        response: response::build(reply, environment),
        record,
    }
}

/// Handles a page request.
///
/// `now` is the instant the request is served at; signals are evaluated at
/// it. `reference` is the correlation identifier of the request.
pub async fn handle<S>(
    config: &Config,
    store: &S,
    request: &PageRequest<'_>,
    now: Timestamp,
    reference: &str,
) -> Handled
where
    S: Directory + AccountStore + EvidenceStore,
{
    let asked = Asked::of(request);
    let outcome = decide(config, store, request, now, reference, asked.locale.locale).await;
    respond(outcome, asked, reference, Some(config.environment()))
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

/// What a person who is not signed in is told to do.
fn sign_in_help(config: &Config) -> SignInHelp {
    if config.development_sign_in().is_some() {
        SignInHelp::DevelopmentLink
    } else {
        SignInHelp::Unavailable
    }
}

/// The pipeline: method, authentication, route, authorization, use case.
async fn decide<S>(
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
    let anonymous = anonymous(locale);

    // 1. Pages are read. Nothing else is accepted, and nothing is looked up.
    if request.method != Method::GET && request.method != Method::HEAD {
        return Outcome::refused(&anonymous, ErrorKind::MethodNotAllowed, UNMATCHED);
    }

    // 2. Who is asking. Without an answer, the request learns nothing: not
    //    even which addresses exist.
    //
    //    The one address that is answered before anybody is signed in is
    //    the address of sign-in itself. A request for it that does not
    //    present the key is refused like any other.
    if request.path == auth::DEVELOPMENT_SIGN_IN_PATH {
        return match auth::exchange(config, request) {
            Some(cookie) => Outcome::signed_in(&anonymous, cookie),
            None => {
                let help = sign_in_help(config);
                Outcome::refused(&anonymous, ErrorKind::Unauthenticated { help }, UNMATCHED)
            }
        };
    }
    let principal = match authenticate(config, store, request).await {
        Ok(Authentication::SignedIn(principal)) => principal,
        Ok(Authentication::Anonymous) => {
            let help = sign_in_help(config);
            return Outcome::refused(&anonymous, ErrorKind::Unauthenticated { help }, UNMATCHED);
        }
        Ok(Authentication::DevelopmentUserMissing) => {
            let help = SignInHelp::DevelopmentUserMissing;
            return Outcome::refused(&anonymous, ErrorKind::Unauthenticated { help }, UNMATCHED);
        }
        Err(error) => {
            return Outcome::from_error(&anonymous, error.into(), UNMATCHED, reference);
        }
    };
    let signed_in = Frame {
        signed_in_as: Some(principal.display_name()),
        ..anonymous
    };

    // 3. Which page. An address that is no page has no place of its own.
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
            // 4. The tenant in the address is a selector. Only a membership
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
