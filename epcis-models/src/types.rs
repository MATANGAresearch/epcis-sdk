//! Core shared types for the EPCIS 2.0 SDK.

use crate::cbv::{
    BizTransactionType, ErrorReason, MeasurementType, SensorAlert, SensorComponent, SourceDestType,
};
use crate::error::EpcisModelError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

pub(crate) fn is_valid_timezone_offset(s: &str) -> bool {
    if s == "Z" {
        return true;
    }
    let bytes = s.as_bytes();
    if bytes.len() != 6 || !matches!(bytes[0], b'+' | b'-') || bytes[3] != b':' {
        return false;
    }
    let Ok(hours) = s[1..3].parse::<u8>() else {
        return false;
    };
    let Ok(mins) = s[4..6].parse::<u8>() else {
        return false;
    };
    (hours < 14 && mins <= 59) || (hours == 14 && mins == 0)
}

/// Validated EPCIS 2.0 event time zone offset (`Z` or `[+-]HH:MM` within `±14:00`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct TimeZoneOffset(String);

impl TimeZoneOffset {
    /// Parses and validates an EPCIS 2.0 timezone offset string.
    ///
    /// # Errors
    ///
    /// Returns [`EpcisModelError::InvalidTimezone`] if `s` is not `"Z"` or `[+-]HH:MM` in `±14:00`.
    pub fn parse(s: impl AsRef<str>) -> Result<Self, EpcisModelError> {
        let raw = s.as_ref();
        if !is_valid_timezone_offset(raw) {
            return Err(EpcisModelError::InvalidTimezone(raw.to_string()));
        }
        Ok(Self(raw.to_string()))
    }

    /// Returns the offset string slice (e.g. `"+02:00"` or `"Z"`).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for TimeZoneOffset {
    fn default() -> Self {
        Self("+00:00".to_string())
    }
}

impl fmt::Display for TimeZoneOffset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for TimeZoneOffset {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl FromStr for TimeZoneOffset {
    type Err = EpcisModelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for TimeZoneOffset {
    type Error = EpcisModelError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl TryFrom<String> for TimeZoneOffset {
    type Error = EpcisModelError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)?;
        Ok(Self(value))
    }
}

impl From<TimeZoneOffset> for String {
    fn from(value: TimeZoneOffset) -> Self {
        value.0
    }
}

impl<'de> Deserialize<'de> for TimeZoneOffset {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Self::try_from(s).map_err(serde::de::Error::custom)
    }
}

/// Newtype representing an Electronic Product Code (EPC) URN.
///
/// # Examples
///
/// ```
/// use epcis_models::Epc;
///
/// let epc = Epc::try_from("urn:epc:id:sgtin:4012345.098765.12345").unwrap();
/// assert_eq!(epc.to_string(), "urn:epc:id:sgtin:4012345.098765.12345");
///
/// // Invalid schemes will fail validation
/// let invalid = Epc::try_from("invalid-scheme");
/// assert!(invalid.is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Epc(pub Cow<'static, str>);

impl Epc {
    /// Returns the EPC URN or Digital Link string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl AsRef<str> for Epc {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for Epc {
    type Err = EpcisModelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s)
    }
}

impl From<String> for Epc {
    fn from(s: String) -> Self {
        Epc(Cow::Owned(s))
    }
}

impl From<Cow<'static, str>> for Epc {
    fn from(s: Cow<'static, str>) -> Self {
        Epc(s)
    }
}

impl TryFrom<&str> for Epc {
    type Error = EpcisModelError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        if s.is_empty() {
            return Err(EpcisModelError::InvalidEpc(
                "EPC URN cannot be empty".to_string(),
            ));
        }
        if !s.starts_with("urn:epc:") && !s.starts_with("http://") && !s.starts_with("https://") {
            return Err(EpcisModelError::InvalidEpc(format!(
                "EPC URN must start with URN or HTTP scheme: {s}"
            )));
        }
        Ok(Epc(Cow::Owned(s.to_string())))
    }
}

impl std::fmt::Display for Epc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The Action component of an EPCIS event, specifying the status of the objects
/// identified in the event.
///
/// # Examples
///
/// ```
/// use epcis_models::Action;
///
/// let action = Action::Observe;
/// assert_eq!(action, Action::Observe);
/// ```
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Action {
    /// Add action
    Add,
    /// Observe action
    Observe,
    /// Delete action
    Delete,
}

impl<'de> Deserialize<'de> for Action {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = crate::document::deserialize_string_or_map_text(deserializer)?;
        match s.as_str() {
            "ADD" => Ok(Action::Add),
            "OBSERVE" => Ok(Action::Observe),
            "DELETE" => Ok(Action::Delete),
            other => Err(serde::de::Error::custom(format!(
                "invalid action: {other}, expected ADD, OBSERVE, or DELETE"
            ))),
        }
    }
}

/// Type-safe identifier wrapper for `ReadPoint`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ReadPointId(pub Cow<'static, str>);

impl ReadPointId {
    /// Returns the read point identifier string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl AsRef<str> for ReadPointId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<&'static str> for ReadPointId {
    fn from(s: &'static str) -> Self {
        ReadPointId(Cow::Borrowed(s))
    }
}

impl From<String> for ReadPointId {
    fn from(s: String) -> Self {
        ReadPointId(Cow::Owned(s))
    }
}

impl std::fmt::Display for ReadPointId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The physical location where the event took place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadPoint {
    /// Unique identifier of the read point
    pub id: ReadPointId,
    /// Extra custom fields (namespace-qualified extensions)
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

impl From<&'static str> for ReadPoint {
    fn from(id: &'static str) -> Self {
        ReadPoint {
            id: ReadPointId::from(id),
            extensions: serde_json::Map::new(),
        }
    }
}

impl From<String> for ReadPoint {
    fn from(id: String) -> Self {
        ReadPoint {
            id: ReadPointId::from(id),
            extensions: serde_json::Map::new(),
        }
    }
}

/// Type-safe identifier wrapper for `BizLocation`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BizLocationId(pub Cow<'static, str>);

impl BizLocationId {
    /// Returns the business location identifier string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl AsRef<str> for BizLocationId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<&'static str> for BizLocationId {
    fn from(s: &'static str) -> Self {
        BizLocationId(Cow::Borrowed(s))
    }
}

impl From<String> for BizLocationId {
    fn from(s: String) -> Self {
        BizLocationId(Cow::Owned(s))
    }
}

impl std::fmt::Display for BizLocationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The business location where the objects are expected to be after the event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BizLocation {
    /// Unique identifier of the business location
    pub id: BizLocationId,
    /// Extra custom fields (namespace-qualified extensions)
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

impl From<&'static str> for BizLocation {
    fn from(id: &'static str) -> Self {
        BizLocation {
            id: BizLocationId::from(id),
            extensions: serde_json::Map::new(),
        }
    }
}

impl From<String> for BizLocation {
    fn from(id: String) -> Self {
        BizLocation {
            id: BizLocationId::from(id),
            extensions: serde_json::Map::new(),
        }
    }
}

/// A business transaction associated with the event.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BizTransaction {
    /// Type of the business transaction (e.g. PO)
    #[serde(rename = "type")]
    pub r#type: BizTransactionType,
    /// Transaction ID value (e.g. URI)
    pub biz_transaction: String,
}

impl BizTransaction {
    /// Creates a new `BizTransaction`.
    #[must_use]
    pub fn new(r#type: impl Into<BizTransactionType>, biz_transaction: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            biz_transaction: biz_transaction.into(),
        }
    }
}

/// Source of the objects in the event (e.g. shipping location, possessing party).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    /// Type of the source (e.g. possessing party)
    #[serde(rename = "type")]
    pub r#type: SourceDestType,
    /// Source value (e.g. SGLN URI)
    pub source: String,
}

impl Source {
    /// Creates a new `Source`.
    #[must_use]
    pub fn new(r#type: impl Into<SourceDestType>, source: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            source: source.into(),
        }
    }
}

/// Destination of the objects in the event (e.g. receiving location, owning party).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Destination {
    /// Type of the destination (e.g. owning party)
    #[serde(rename = "type")]
    pub r#type: SourceDestType,
    /// Destination value (e.g. SGLN URI)
    pub destination: String,
}

impl Destination {
    /// Creates a new `Destination`.
    #[must_use]
    pub fn new(r#type: impl Into<SourceDestType>, destination: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            destination: destination.into(),
        }
    }
}

/// An element representing a quantity of EPCs of a single class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuantityElement {
    /// The EPC class (e.g. GTIN class)
    pub epc_class: String,
    /// Quantity of items in the class
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    /// Unit of measure (e.g. KGM)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uom: Option<String>,
}

/// Reference(s) to certification information relevant to an event (`string` or `string[]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CertificationInfo {
    /// A single certification URI.
    Single(String),
    /// Multiple certification URIs.
    Multiple(Vec<String>),
}

impl CertificationInfo {
    /// Returns the certification URIs as a slice.
    #[must_use]
    pub fn as_slice(&self) -> &[String] {
        match self {
            CertificationInfo::Single(uri) => std::slice::from_ref(uri),
            CertificationInfo::Multiple(uris) => uris.as_slice(),
        }
    }
}

impl From<String> for CertificationInfo {
    fn from(uri: String) -> Self {
        CertificationInfo::Single(uri)
    }
}

impl From<&str> for CertificationInfo {
    fn from(uri: &str) -> Self {
        CertificationInfo::Single(uri.to_string())
    }
}

impl From<Vec<String>> for CertificationInfo {
    fn from(uris: Vec<String>) -> Self {
        CertificationInfo::Multiple(uris)
    }
}

/// Metadata about a sensor device or sensor data source.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorMetadata {
    /// Time when the sensor metadata was generated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<DateTime<Utc>>,
    /// Start of the period covered by the sensor element
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<DateTime<Utc>>,
    /// End of the period covered by the sensor element
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<DateTime<Utc>>,
    /// Device identifier
    #[serde(rename = "deviceID", skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    /// URI pointing to device metadata details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_metadata: Option<String>,
    /// URI pointing to raw sensor data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_data: Option<String>,
    /// URI describing the data processing method applied
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_processing_method: Option<String>,
    /// URI pointing to business logic rules applied to the sensor
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_rules: Option<String>,
    /// Extra custom fields (namespace-qualified extensions)
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

/// A specific sensor report (e.g., temperature reading).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorReport {
    /// Type of measurement (e.g., temperature, relative humidity)
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub r#type: Option<MeasurementType>,
    /// Exception condition raised by the sensor (e.g. `ALARM_CONDITION`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exception: Option<SensorAlert>,
    /// Device identifier
    #[serde(rename = "deviceID", skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    /// URI pointing to device metadata details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_metadata: Option<String>,
    /// URI pointing to raw sensor data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_data: Option<String>,
    /// URI describing the data processing method applied
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_processing_method: Option<String>,
    /// Time when the reading occurred
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<DateTime<Utc>>,
    /// Microorganism measured (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub microorganism: Option<String>,
    /// Chemical substance measured (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chemical_substance: Option<String>,
    /// Numerical value of the sensor reading
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Component the reading refers to (e.g. `cbv:Comp-x`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<SensorComponent>,
    /// String representation value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub string_value: Option<String>,
    /// Boolean representation value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boolean_value: Option<bool>,
    /// Hex-binary value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hex_binary_value: Option<String>,
    /// URI value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri_value: Option<String>,
    /// Minimum value observed over the report period
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_value: Option<f64>,
    /// Maximum value observed over the report period
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_value: Option<f64>,
    /// Mean value observed over the report period
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mean_value: Option<f64>,
    /// Standard deviation over the report period
    #[serde(rename = "sDev", skip_serializing_if = "Option::is_none")]
    pub s_dev: Option<f64>,
    /// Percentile rank associated with `percValue`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perc_rank: Option<f64>,
    /// Value at the percentile rank given by `percRank`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perc_value: Option<f64>,
    /// Unit of measure (e.g. CEL)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uom: Option<String>,
    /// Coordinate reference system used for geographic readings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordinate_reference_system: Option<String>,
    /// Extra custom fields (namespace-qualified extensions)
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

impl SensorReport {
    /// Aggregates raw sensor samples into a single EPCIS 2.0 `SensorReport`.
    ///
    /// Computes `min_value`, `max_value`, `mean_value`, and (for `samples.len() > 1`)
    /// the sample standard deviation `s_dev` (`n - 1` denominator). When `samples.len() == 1`,
    /// `value` is also populated.
    ///
    /// # Errors
    ///
    /// Returns [`EpcisModelError::InvalidSensorData`] if `samples` is empty or contains any
    /// non-finite (`NaN` or infinite) value.
    pub fn from_samples(
        measurement_type: impl Into<MeasurementType>,
        uom: impl Into<String>,
        samples: &[f64],
    ) -> Result<Self, EpcisModelError> {
        if samples.is_empty() {
            return Err(EpcisModelError::InvalidSensorData(
                "samples slice must not be empty".to_string(),
            ));
        }
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        let mut sum = 0.0_f64;
        for &v in samples {
            if !v.is_finite() {
                return Err(EpcisModelError::InvalidSensorData(format!(
                    "non-finite sensor sample: {v}"
                )));
            }
            if v < min {
                min = v;
            }
            if v > max {
                max = v;
            }
            sum += v;
        }
        #[allow(clippy::cast_precision_loss)]
        let len_f = samples.len() as f64;
        let mean = sum / len_f;
        let s_dev = if samples.len() > 1 {
            #[allow(clippy::cast_precision_loss)]
            let denom = (samples.len() - 1) as f64;
            let var = samples
                .iter()
                .map(|&v| {
                    let d = v - mean;
                    d * d
                })
                .sum::<f64>()
                / denom;
            Some(var.sqrt())
        } else {
            None
        };
        let single_value = (samples.len() == 1).then_some(samples[0]);
        Ok(Self {
            r#type: Some(measurement_type.into()),
            value: single_value,
            min_value: Some(min),
            max_value: Some(max),
            mean_value: Some(mean),
            s_dev,
            uom: Some(uom.into()),
            ..Self::default()
        })
    }
}

/// A sensor element grouping sensor metadata and reports.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorElement {
    /// Sensor device metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_metadata: Option<SensorMetadata>,
    /// List of sensor reports
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_report: Option<Vec<SensorReport>>,
    /// Extra custom fields (namespace-qualified extensions)
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

impl SensorElement {
    /// Constructs a time-windowed `SensorElement` containing telemetry metadata and reports.
    #[must_use]
    pub fn from_window(
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
        device_id: Option<String>,
        reports: Vec<SensorReport>,
    ) -> Self {
        Self {
            sensor_metadata: Some(SensorMetadata {
                start_time: Some(start_time),
                end_time: Some(end_time),
                device_id,
                ..SensorMetadata::default()
            }),
            sensor_report: (!reports.is_empty()).then_some(reports),
            extensions: serde_json::Map::new(),
        }
    }
}

/// Declaration of error correction context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorDeclaration {
    /// The timestamp when the error was declared
    pub declaration_time: DateTime<Utc>,
    /// The reason for error declaration (e.g. incorrect data)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<ErrorReason>,
    /// List of event IDs that correct this event
    #[serde(rename = "correctiveEventIDs", skip_serializing_if = "Option::is_none")]
    pub corrective_event_ids: Option<Vec<String>>,
    /// Extra custom fields (namespace-qualified extensions)
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cbv::BizStep;
    use std::str::FromStr;

    #[test]
    fn test_epc_validation() {
        // Valid URN
        let epc = Epc::try_from("urn:epc:id:sgtin:0614141.107346.2023");
        assert!(epc.is_ok());
        assert_eq!(
            epc.unwrap().to_string(),
            "urn:epc:id:sgtin:0614141.107346.2023"
        );

        // Valid URI
        let epc_uri = Epc::try_from("https://id.gs1.org/01/04012345987652/21/12345");
        assert!(epc_uri.is_ok());

        // Error: Empty
        let empty = Epc::try_from("");
        assert!(empty.is_err());
        assert!(matches!(empty.unwrap_err(), EpcisModelError::InvalidEpc(_)));

        // Error: Invalid scheme
        let bad_epc = Epc::try_from("bad:scheme:123");
        assert!(bad_epc.is_err());
    }

    #[test]
    fn test_action_deserialization_errors() {
        // Valid deserializations
        let observe: Action = serde_json::from_str("\"OBSERVE\"").unwrap();
        assert_eq!(observe, Action::Observe);

        // Invalid deserialization
        let err: Result<Action, _> = serde_json::from_str("\"INVALID\"");
        assert!(err.is_err());
    }

    #[test]
    fn test_biz_step_custom_and_standard() {
        // Standard CBV step parsing
        let step = BizStep::from_str("urn:epcglobal:cbv:bizstep:receiving").unwrap();
        assert_eq!(step.as_str(), "urn:epcglobal:cbv:bizstep:receiving");

        // Custom step parsing
        let custom = BizStep::from_str("https://example.com/custom-bizstep").unwrap();
        assert_eq!(custom.as_str(), "https://example.com/custom-bizstep");
    }

    #[test]
    fn test_epc_from_str_and_as_ref() {
        let epc: Epc = "urn:epc:id:sgtin:0614141.107346.2023".parse().unwrap();
        assert_eq!(epc.as_str(), "urn:epc:id:sgtin:0614141.107346.2023");
        assert_eq!(epc.as_ref(), "urn:epc:id:sgtin:0614141.107346.2023");

        let rp = ReadPointId::from("urn:epc:id:sgln:0614141.00777.0");
        assert_eq!(rp.as_ref(), "urn:epc:id:sgln:0614141.00777.0");

        let bl = BizLocationId::from("urn:epc:id:sgln:0614141.00888.0");
        assert_eq!(bl.as_ref(), "urn:epc:id:sgln:0614141.00888.0");
    }

    #[test]
    fn test_certification_info_and_sensor_defaults() {
        let single = CertificationInfo::from("https://example.com/cert/1");
        assert_eq!(single.as_slice(), &["https://example.com/cert/1"]);
        let json_single = serde_json::to_string(&single).unwrap();
        assert_eq!(json_single, "\"https://example.com/cert/1\"");
        assert_eq!(
            serde_json::from_str::<CertificationInfo>(&json_single).unwrap(),
            single
        );

        let multi = CertificationInfo::from(vec![
            "https://example.com/cert/1".to_string(),
            "https://example.com/cert/2".to_string(),
        ]);
        assert_eq!(multi.as_slice().len(), 2);
        let json_multi = serde_json::to_string(&multi).unwrap();
        assert_eq!(
            serde_json::from_str::<CertificationInfo>(&json_multi).unwrap(),
            multi
        );

        let meta = SensorMetadata::default();
        let report = SensorReport::default();
        let elem = SensorElement::default();
        assert_eq!(meta.time, None);
        assert_eq!(report.value, None);
        assert_eq!(elem.sensor_metadata, None);
    }

    #[test]
    fn test_timezone_offset_and_sensor_aggregation() {
        assert_eq!(TimeZoneOffset::parse("Z").unwrap().as_str(), "Z");
        assert_eq!(TimeZoneOffset::parse("+05:30").unwrap().as_str(), "+05:30");
        assert_eq!(TimeZoneOffset::parse("-14:00").unwrap().as_str(), "-14:00");
        assert!(TimeZoneOffset::parse("+14:30").is_err());
        assert!(TimeZoneOffset::parse("+25:00").is_err());
        assert!(TimeZoneOffset::parse("00:00").is_err());

        let rep = SensorReport::from_samples(
            crate::cbv::StandardMeasurementType::Temperature,
            crate::cbv::uom::CELSIUS,
            &[2.0, 4.0, 4.0, 6.0],
        )
        .unwrap();
        assert_eq!(rep.min_value, Some(2.0));
        assert_eq!(rep.max_value, Some(6.0));
        assert_eq!(rep.mean_value, Some(4.0));
        assert!((rep.s_dev.unwrap() - (8.0_f64 / 3.0).sqrt()).abs() < 1e-12);
        assert_eq!(rep.value, None);

        let single = SensorReport::from_samples(
            crate::cbv::StandardMeasurementType::RelativeHumidity,
            crate::cbv::uom::PERCENT,
            &[55.0],
        )
        .unwrap();
        assert_eq!(single.value, Some(55.0));
        assert_eq!(single.s_dev, None);

        assert!(SensorReport::from_samples("gs1:Temperature", "CEL", &[]).is_err());
        assert!(SensorReport::from_samples("gs1:Temperature", "CEL", &[f64::NAN]).is_err());

        let now = Utc::now();
        let elem = SensorElement::from_window(
            now,
            now,
            Some("urn:epc:id:giai:4012345.1234".to_string()),
            vec![rep, single],
        );
        assert_eq!(elem.sensor_report.as_ref().unwrap().len(), 2);
        assert_eq!(
            elem.sensor_metadata.as_ref().unwrap().device_id.as_deref(),
            Some("urn:epc:id:giai:4012345.1234")
        );
    }
}
