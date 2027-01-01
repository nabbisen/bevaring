//! The entry point in the Workers runtime.
//!
//! Everything here is glue: read the configuration, read the request, bind
//! the database, call the pipeline, read the body of a `POST` when the
//! pipeline says so, write the log entry. It is exercised by the end-to-end
//! gate.

use bevaring_core::id::{AuditEventId, RequestReference, SessionId};
use bevaring_core::time::Timestamp;
use bevaring_core::uuid::Uuid;
use bevaring_platform_cloudflare::d1::{D1, D1Store};
use bytes::Bytes;
use http::request::Parts;
use http::{HeaderName, HeaderValue, Method, Request, Response, Uri};
use http_body_util::{BodyExt, Full};
use worker::js_sys::{Array, Reflect};
use worker::wasm_bindgen::JsValue;
use worker::{Body, Context, Date, Env, console_error, console_log, event, web_sys};

use crate::auth::NewSession;
use crate::config::{
    Config, ConfigError, DATABASE_BINDING, DEVELOPMENT_KEY_VARIABLE, DEVELOPMENT_USER_VARIABLE,
    ENVIRONMENT_VARIABLE, Setting,
};
use crate::form::BodyCount;
use crate::handler::{self, Admission, Handled};
use crate::request::{PageRequest, UnreadableRequest};
use crate::session::SessionToken;

/// A configuration variable, as the runtime holds it.
///
/// A variable that is not set and a variable that holds something other
/// than text are told apart, so that a value of the wrong kind is reported
/// and never passed over.
fn setting(env: &Env, name: &str) -> Setting {
    match Reflect::get(env.as_ref(), &JsValue::from_str(name)) {
        Ok(value) if value.is_undefined() || value.is_null() => Setting::Unset,
        Ok(value) => value.as_string().map_or(Setting::NotText, Setting::Text),
        Err(_) => Setting::NotText,
    }
}

/// Reads the head of a request as the runtime holds it: the method, the
/// address and the header fields. `None` when one of them is not what HTTP
/// allows.
///
/// The Worker's library has a conversion of its own. That one also reads
/// the name of the protocol the request used, and stops the Worker at a
/// name it does not know. The runtime reports the name, and under the
/// local runtime a client chooses it. No page depends on the protocol, so
/// nothing here reads it, and nothing a request holds can stop the Worker.
fn head_of(request: &web_sys::Request, method: &str) -> Option<Parts> {
    let (mut parts, ()) = Request::new(()).into_parts();
    parts.method = Method::from_bytes(method.as_bytes()).ok()?;
    parts.uri = request.url().parse::<Uri>().ok()?;
    for entry in request.headers().entries() {
        // Each entry is a pair of texts: a name and a value.
        let pair = Array::from(&entry.ok()?);
        let name = pair.get(0).as_string()?;
        let value = pair.get(1).as_string()?;
        // More header fields than the map holds are no reason to stop
        // either: such a request cannot be read.
        parts
            .headers
            .try_append(
                HeaderName::from_bytes(name.as_bytes()).ok()?,
                HeaderValue::from_bytes(value.as_bytes()).ok()?,
            )
            .ok()?;
    }
    Some(parts)
}

/// Reads the body of a request, piece by piece, until its end or until the
/// count says enough. `None` when it cannot be read that far.
async fn read_body(request: &web_sys::Request) -> Option<BodyCount> {
    let mut count = BodyCount::new();
    let Some(stream) = request.body() else {
        return Some(count);
    };
    let mut body = Body::new(stream);
    while let Some(frame) = body.frame().await {
        // Anything that is not data says nothing of the bytes of the body.
        if let Ok(piece) = frame.ok()?.into_data()
            && !count.take(&piece)
        {
            break;
        }
    }
    Some(count)
}

/// What a sign-in needs new: a token from the random source of the runtime,
/// and three identifiers.
fn new_session() -> Result<NewSession, String> {
    let mut token = [0; SessionToken::BYTES];
    getrandom::fill(&mut token)
        .map_err(|error| format!("the random source of the runtime failed: {error}"))?;
    Ok(NewSession {
        token: SessionToken::from_bytes(token),
        session: SessionId::from_uuid(Uuid::now_v7()),
        started: AuditEventId::from_uuid(Uuid::now_v7()),
        ended: AuditEventId::from_uuid(Uuid::now_v7()),
    })
}

/// Answers a request.
///
/// The request arrives as the runtime holds it and is read here, within
/// the pipeline's reach: a request that cannot be read is answered like
/// every other, with the headers every response carries and with a log
/// entry.
///
/// The configuration is looked at before the request: a Worker whose
/// configuration cannot be used serves nothing, whatever is asked of it.
#[event(fetch)]
async fn fetch(
    request: web_sys::Request,
    env: Env,
    _context: Context,
) -> worker::Result<Response<Full<Bytes>>> {
    let started = Date::now().as_millis();
    let now = Timestamp::from_unix_millis(i64::try_from(started).unwrap_or(i64::MAX));
    // One value for the request: its log entry, an error page and the audit
    // record of a change name it by this.
    let id = RequestReference::from_uuid(Uuid::now_v7());
    let reference = id.to_string();

    let usable = Config::from_settings(
        &setting(&env, ENVIRONMENT_VARIABLE),
        &setting(&env, DEVELOPMENT_USER_VARIABLE),
        &setting(&env, DEVELOPMENT_KEY_VARIABLE),
    )
    .and_then(|config| match D1::from_binding(&env, DATABASE_BINDING) {
        Ok(database) => Ok((config, D1Store::new(database))),
        Err(_) => Err(ConfigError::DatabaseMissing),
    });

    let method = request.method();
    let head = head_of(&request, &method);
    let asked = match &head {
        Some(parts) => Ok(PageRequest::from_parts(parts)),
        None => Err(UnreadableRequest { method: &method }),
    };

    let Handled {
        response,
        mut record,
    } = match (&usable, &asked) {
        (Err(error), asked) => handler::misconfigured(
            asked.as_ref().map_err(|unreadable| *unreadable),
            &reference,
            error,
        ),
        (Ok((config, _store)), Err(unreadable)) => {
            handler::malformed(*unreadable, &reference, config.environment())
        }
        (Ok((config, store)), Ok(head)) => match handler::admit(config, head, &reference) {
            Admission::Refused(handled) => *handled,
            Admission::Read(read) => handler::handle(config, store, read, now, &reference).await,
            Admission::Post(post) => match read_body(&request).await {
                None => handler::unreadable_body(config, post, &reference),
                Some(body) => match new_session() {
                    Ok(new) => {
                        handler::handle_post(config, store, post, body.bytes(), new, now, id).await
                    }
                    Err(detail) => handler::random_source_failed(config, post, &reference, detail),
                },
            },
        },
    };

    record.duration_ms = Some(Date::now().as_millis().saturating_sub(started));
    if record.is_failure() {
        console_error!("{record}");
    } else {
        console_log!("{record}");
    }

    Ok(response.map(|body| Full::new(Bytes::from(body))))
}
