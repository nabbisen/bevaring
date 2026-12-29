//! The entry point in the Workers runtime.
//!
//! Everything here is glue: read the configuration, read the request, bind
//! the database, call the pipeline, write the log entry. It is exercised
//! by the end-to-end gate.

use bevaring_core::time::Timestamp;
use bevaring_core::uuid::Uuid;
use bevaring_platform_cloudflare::d1::{D1, D1Store};
use bytes::Bytes;
use http::Response;
use http_body_util::Full;
use worker::js_sys::Reflect;
use worker::wasm_bindgen::JsValue;
use worker::{Context, Date, Env, console_error, console_log, event, web_sys};

use crate::config::{
    Config, ConfigError, DATABASE_BINDING, DEVELOPMENT_KEY_VARIABLE, DEVELOPMENT_USER_VARIABLE,
    ENVIRONMENT_VARIABLE, Setting,
};
use crate::handler::{self, Handled};
use crate::request::PageRequest;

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

/// Answers a request.
///
/// The request arrives as the runtime holds it and is read here, within
/// the pipeline's reach: a request that cannot be read is answered like
/// every other, with the headers every response carries and with a log
/// entry.
#[event(fetch)]
async fn fetch(
    request: web_sys::Request,
    env: Env,
    _context: Context,
) -> worker::Result<Response<Full<Bytes>>> {
    let started = Date::now().as_millis();
    let now = Timestamp::from_unix_millis(i64::try_from(started).unwrap_or(i64::MAX));
    let reference = Uuid::now_v7().to_string();

    let config = Config::from_settings(
        &setting(&env, ENVIRONMENT_VARIABLE),
        &setting(&env, DEVELOPMENT_USER_VARIABLE),
        &setting(&env, DEVELOPMENT_KEY_VARIABLE),
    );
    let method = request.method();

    let Handled {
        response,
        mut record,
    } = match worker::request_from_wasm(request) {
        Err(_) => {
            let environment = config.as_ref().ok().map(Config::environment);
            handler::malformed(&method, &reference, environment)
        }
        Ok(request) => {
            let (parts, _body) = request.into_parts();
            let page_request = PageRequest::from_parts(&parts);
            match &config {
                Err(error) => handler::misconfigured(&page_request, &reference, error),
                Ok(config) => match env.d1(DATABASE_BINDING) {
                    Err(_) => handler::misconfigured(
                        &page_request,
                        &reference,
                        &ConfigError::DatabaseMissing,
                    ),
                    Ok(database) => {
                        let store = D1Store::new(D1::new(database));
                        handler::handle(config, &store, &page_request, now, &reference).await
                    }
                },
            }
        }
    };

    record.duration_ms = Some(Date::now().as_millis().saturating_sub(started));
    if record.is_failure() {
        console_error!("{record}");
    } else {
        console_log!("{record}");
    }

    Ok(response.map(|body| Full::new(Bytes::from(body))))
}
