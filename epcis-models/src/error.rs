//! Error types for the EPCIS models crate.

use thiserror::Error;

/// Enumeration of all error types in the EPCIS model crate.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EpcisModelError {
    /// Invalid Electronic Product Code (EPC) URN or Digital Link.
    #[error("invalid EPC: {0}")]
    InvalidEpc(String),

    /// Invalid GS1 URI.
    #[error("invalid URI: {0}")]
    InvalidUri(String),

    /// Malformed or non-EPCIS XML document.
    #[error("invalid EPCIS XML: {0}")]
    InvalidXml(String),

    /// Invalid EPCIS event time zone offset (expected `Z` or `[+-]HH:MM` within `±14:00`).
    #[error("invalid timezone offset: {0}")]
    InvalidTimezone(String),

    /// Invalid sensor sample data (e.g. empty slice or non-finite reading).
    #[error("invalid sensor data: {0}")]
    InvalidSensorData(String),
}
