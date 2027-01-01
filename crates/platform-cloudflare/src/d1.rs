//! Running the queries and the changes of the catalogue on a D1 database.
//!
//! This is the only code of the adapter that cannot run outside the
//! Workers runtime, and it is kept to asking the environment for the
//! database, the binding of parameters, the one batch of a change and the
//! reading of rows. It is exercised by the end-to-end gate.

use core::fmt;

use bevaring_backend::ports::PortError;
use serde::de::DeserializeOwned;
use worker::wasm_bindgen::JsValue;
use worker::{D1Database, D1PreparedStatement, Env};

use crate::sql::{Change, Param, Query, exact_f64};
use crate::store::{ChangeDatabase, Database, SqlStore, row_mismatch};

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

/// A parameter as the platform takes it. `name` is that of the query or the
/// change, for the error, which holds no value.
fn js_value(name: &str, parameter: &Param) -> Result<JsValue, PortError> {
    match parameter {
        Param::Null => Ok(JsValue::NULL),
        Param::Text(text) => Ok(JsValue::from_str(text)),
        Param::Integer(value) => exact_f64(*value).map(JsValue::from_f64).ok_or_else(|| {
            PortError::Unavailable(format!(
                "{name}: an integer parameter is outside the range the database accepts"
            ))
        }),
    }
}

/// A failure of the platform while it ran the query or the change `name`.
fn unavailable(name: &str, error: &dyn fmt::Display) -> PortError {
    PortError::Unavailable(format!("{name}: {error}"))
}

impl D1 {
    /// One text of a query or of a change as a prepared statement, with its
    /// values bound in their order.
    fn statement(
        &self,
        name: &str,
        sql: &str,
        parameters: &[Param],
    ) -> Result<D1PreparedStatement, PortError> {
        let values = parameters
            .iter()
            .map(|parameter| js_value(name, parameter))
            .collect::<Result<Vec<_>, _>>()?;
        self.database
            .prepare(sql)
            .bind(&values)
            .map_err(|error| unavailable(name, &error))
    }
}

impl Database for D1 {
    async fn rows<R: DeserializeOwned>(&self, query: &Query) -> Result<Vec<R>, PortError> {
        let name = query.name();
        let result = self
            .statement(name, query.sql(), query.parameters())?
            .all()
            .await
            .map_err(|error| unavailable(name, &error))?;
        result.results::<R>().map_err(|_| row_mismatch(name))
    }
}

impl ChangeDatabase for D1 {
    async fn apply<R: DeserializeOwned>(&self, change: &Change) -> Result<Vec<R>, PortError> {
        let name = change.name();
        let statements = change
            .texts()
            .map(|(sql, parameters)| self.statement(name, sql, parameters))
            .collect::<Result<Vec<_>, _>>()?;
        let expected = statements.len();
        // One call of `batch`, which the database runs as one transaction.
        // The statements are never run one after the other.
        let results = self
            .database
            .batch(statements)
            .await
            .map_err(|error| unavailable(name, &error))?;
        if results.len() != expected {
            return Err(PortError::Unavailable(format!(
                "{name}: the batch gave {} results for {expected} statements",
                results.len()
            )));
        }
        if results.iter().any(|result| !result.success()) {
            return Err(PortError::Unavailable(format!(
                "{name}: a statement of the batch did not succeed"
            )));
        }
        let last = results.last().ok_or_else(|| {
            PortError::Unavailable(format!("{name}: the batch held no statement"))
        })?;
        last.results::<R>().map_err(|_| row_mismatch(name))
    }
}
