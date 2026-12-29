//! The ways a use case fails.

use bevaring_core::access::AccessError;

use crate::ports::PortError;

/// The reason a use case did not produce its result.
#[derive(Debug, thiserror::Error)]
pub enum UseCaseError {
    /// The caller may not do this.
    #[error(transparent)]
    Access(#[from] AccessError),
    /// The record does not exist in the caller's scope. A record of another
    /// tenant, a record outside the caller's account scope and a record that
    /// does not exist are deliberately indistinguishable.
    #[error("not found")]
    NotFound,
    /// Something outside the application failed.
    #[error(transparent)]
    Port(#[from] PortError),
}
