//! Running a query of the catalogue on a D1 database.
//!
//! This is the only code of the adapter that cannot run outside the
//! Workers runtime, and it is kept to the binding of parameters and the
//! reading of rows. It is exercised by the end-to-end gate.

use bevaring_backend::ports::PortError;
use serde::de::DeserializeOwned;
use worker::D1Database;
use worker::wasm_bindgen::JsValue;

use crate::sql::{Param, Query, exact_f64};
use crate::store::{Database, SqlStore, row_mismatch};

/// A D1 database binding.
pub struct D1 {
    database: D1Database,
}

/// The ports on a D1 database.
pub type D1Store = SqlStore<D1>;

impl D1 {
    /// Wraps a D1 database binding.
    #[must_use]
    pub const fn new(database: D1Database) -> Self {
        Self { database }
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
