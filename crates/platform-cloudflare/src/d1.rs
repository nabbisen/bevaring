//! Running a query of the catalogue on a D1 database.
//!
//! This is the only code of the adapter that cannot run outside the
//! Workers runtime, and it is kept to asking the environment for the
//! database, the binding of parameters and the reading of rows. It is
//! exercised by the end-to-end gate.

use bevaring_backend::ports::PortError;
use serde::de::DeserializeOwned;
use worker::wasm_bindgen::JsValue;
use worker::{D1Database, Env};

use crate::sql::{Param, Query, exact_f64};
use crate::store::{Database, SqlStore, row_mismatch};

/// A D1 database binding.
pub struct D1 {
    database: D1Database,
}

/// The ports on a D1 database.
pub type D1Store = SqlStore<D1>;

impl D1 {
    /// The D1 database that the environment binds under `name`.
    ///
    /// This is the only place of the product that asks the platform for a
    /// database, and this file is the only one that names its type. The
    /// `policy` gate holds both.
    ///
    /// # Errors
    ///
    /// The error of the platform, when the environment binds no D1
    /// database under that name.
    pub fn from_binding(env: &Env, name: &str) -> worker::Result<Self> {
        Ok(Self {
            database: env.d1(name)?,
        })
    }
}

fn js_value(query: &Query, parameter: &Param) -> Result<JsValue, PortError> {
    match parameter {
        Param::Null => Ok(JsValue::NULL),
        Param::Text(text) => Ok(JsValue::from_str(text)),
        Param::Integer(value) => exact_f64(*value).map(JsValue::from_f64).ok_or_else(|| {
            PortError::Unavailable(format!(
                "{}: an integer parameter is outside the range the database accepts",
                query.name()
            ))
        }),
    }
}

impl Database for D1 {
    async fn rows<R: DeserializeOwned>(&self, query: &Query) -> Result<Vec<R>, PortError> {
        let unavailable =
            |error: worker::Error| PortError::Unavailable(format!("{}: {error}", query.name()));
        let parameters = query
            .parameters()
            .iter()
            .map(|parameter| js_value(query, parameter))
            .collect::<Result<Vec<_>, _>>()?;
        let statement = self
            .database
            .prepare(query.sql())
            .bind(&parameters)
            .map_err(unavailable)?;
        let result = statement.all().await.map_err(unavailable)?;
        result.results::<R>().map_err(|_| row_mismatch(query))
    }
}
