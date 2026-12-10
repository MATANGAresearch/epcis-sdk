//! Validation helpers for EPCIS 2.0 events, documents, sensors, and user extensions.

use crate::document::{EPCISDocument, EPCISQueryDocument};
use crate::events::{
    AggregationEvent, AssociationEvent, EPCISEvent, ObjectEvent, TransactionEvent,
    TransformationEvent,
};
use crate::types::{
    Action, ErrorDeclaration, QuantityElement, SensorElement, SensorMetadata, SensorReport,
    is_valid_timezone_offset,
};
use thiserror::Error;

/// Errors that can occur during EPCIS 2.0 model or extension validation.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValidationError {
    /// An extension key is not qualified (must contain a namespace prefix with a colon, or be a full URI)
    #[error(
        "Extension key '{key}' is not qualified (must be a valid URI or contain a namespace prefix like prefix:name)"
    )]
    UnqualifiedKey {
        /// The unqualified key
        key: String,
    },
    /// An extension key is in a reserved/standard namespace but is not recognized
    #[error(
        "Extension key '{key}' uses a standard namespace prefix but is not recognized as a valid extension"
    )]
    InvalidStandardPrefix {
        /// The key using standard namespace prefix
        key: String,
    },
    /// Invalid `eventTimeZoneOffset` syntax or out-of-range offset
    #[error("Invalid eventTimeZoneOffset '{value}': expected 'Z' or '[+-]HH:MM' within ±14:00")]
    InvalidTimeZoneOffset {
        /// The invalid timezone offset string
        value: String,
    },
    /// A required EPCIS 2.0 event field is missing
    #[error("{event_type} is missing required field '{field}'")]
    MissingRequiredField {
        /// Name of the event type
        event_type: &'static str,
        /// Name of the missing field
        field: &'static str,
    },
    /// Invalid sensor report values or invariants
    #[error("Invalid sensorReport: {reason}")]
    InvalidSensorReport {
        /// Explanation of the sensor report invariant violation
        reason: String,
    },
    /// Invalid sensor metadata values or window bounds
    #[error("Invalid sensorMetadata: {reason}")]
    InvalidSensorMetadata {
        /// Explanation of the sensor metadata invariant violation
        reason: String,
    },
    /// An EPCIS list field was present with zero items when at least one is required
    #[error("Field '{field}' must contain at least one element when present")]
    EmptyCollection {
        /// Name of the collection field
        field: &'static str,
    },
    /// Invalid quantity element numeric value or UOM
    #[error("Invalid quantityElement: {reason}")]
    InvalidQuantity {
        /// Explanation of the quantity invariant violation
        reason: String,
    },
}

/// Validates a map of user-defined custom extensions.
///
/// Under EPCIS rules, custom extension elements must be fully qualified.
/// They must either be absolute URIs (e.g., `http://namespace.org/vocab#property`)
/// or contain a colon `:` demarcating a namespace prefix (e.g., `prefix:property`).
/// Plain unqualified keys (e.g., `unqualifiedProperty`) are invalid.
///
/// # Errors
/// Returns `ValidationError` if any key is unqualified or invalid.
pub fn validate_extension_keys(
    extensions: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), ValidationError> {
    for key in extensions.keys() {
        // Skip context declarations
        if key.starts_with('@') {
            continue;
        }

        // Standard event attributes are not valid custom extension keys
        let is_standard = matches!(
            key.as_str(),
            "type"
                | "eventTime"
                | "eventTimeZoneOffset"
                | "recordTime"
                | "eventID"
                | "errorDeclaration"
                | "certificationInfo"
                | "parentID"
                | "epcList"
                | "childEPCs"
                | "inputEPCList"
                | "outputEPCList"
                | "quantityList"
                | "childQuantityList"
                | "inputQuantityList"
                | "outputQuantityList"
                | "action"
                | "transformationID"
                | "bizStep"
                | "disposition"
                | "persistentDisposition"
                | "readPoint"
                | "bizLocation"
                | "bizTransactionList"
                | "sourceList"
                | "destinationList"
                | "sensorElementList"
                | "ilmd"
        );
        if is_standard {
            return Err(ValidationError::InvalidStandardPrefix { key: key.clone() });
        }

        // Check if it's a URI or has a namespace colon
        let has_colon = key.contains(':');
        let is_uri =
            key.starts_with("http://") || key.starts_with("https://") || key.starts_with("urn:");

        if !has_colon && !is_uri {
            return Err(ValidationError::UnqualifiedKey { key: key.clone() });
        }
    }
    Ok(())
}

fn push_extension_errors(
    extensions: &serde_json::Map<String, serde_json::Value>,
    errors: &mut Vec<ValidationError>,
) {
    if let Err(err) = validate_extension_keys(extensions) {
        errors.push(err);
    }
}

fn check_finite(val: Option<f64>, name: &str, errors: &mut Vec<ValidationError>) {
    if let Some(v) = val
        && !v.is_finite()
    {
        errors.push(ValidationError::InvalidSensorReport {
            reason: format!("{name} must be finite, got {v}"),
        });
    }
}

fn validate_quantities(quantities: Option<&[QuantityElement]>, errors: &mut Vec<ValidationError>) {
    let Some(list) = quantities else {
        return;
    };
    for qe in list {
        if let Some(q) = qe.quantity
            && (!q.is_finite() || q < 0.0)
        {
            errors.push(ValidationError::InvalidQuantity {
                reason: format!("quantity must be finite and non-negative, got {q}"),
            });
        }
        if qe.epc_class.is_empty() {
            errors.push(ValidationError::InvalidQuantity {
                reason: "epcClass must not be empty".to_string(),
            });
        }
    }
}

fn validate_common_fields(
    tz_offset: &str,
    error_declaration: Option<&ErrorDeclaration>,
    sensor_elements: Option<&[SensorElement]>,
    extensions: &serde_json::Map<String, serde_json::Value>,
    errors: &mut Vec<ValidationError>,
) {
    if !is_valid_timezone_offset(tz_offset) {
        errors.push(ValidationError::InvalidTimeZoneOffset {
            value: tz_offset.to_string(),
        });
    }
    if let Some(ed) = error_declaration {
        push_extension_errors(&ed.extensions, errors);
    }
    if let Some(elements) = sensor_elements {
        for elem in elements {
            if let Err(mut sub) = elem.validate() {
                errors.append(&mut sub);
            }
        }
    }
    push_extension_errors(extensions, errors);
}

fn finish_validation(errors: Vec<ValidationError>) -> Result<(), Vec<ValidationError>> {
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

impl SensorMetadata {
    /// Validates sensor metadata time window and extension keys.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations found.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        if let (Some(start), Some(end)) = (self.start_time, self.end_time)
            && start > end
        {
            errors.push(ValidationError::InvalidSensorMetadata {
                reason: format!("startTime ({start}) cannot be after endTime ({end})"),
            });
        }
        push_extension_errors(&self.extensions, &mut errors);
        finish_validation(errors)
    }
}

impl SensorReport {
    /// Validates normative EPCIS 2.0 invariants on this sensor report.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations found.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        if self.r#type.is_none() {
            errors.push(ValidationError::MissingRequiredField {
                event_type: "SensorReport",
                field: "type",
            });
        }
        check_finite(self.value, "value", &mut errors);
        check_finite(self.min_value, "minValue", &mut errors);
        check_finite(self.max_value, "maxValue", &mut errors);
        check_finite(self.mean_value, "meanValue", &mut errors);
        check_finite(self.s_dev, "sDev", &mut errors);
        check_finite(self.perc_rank, "percRank", &mut errors);
        check_finite(self.perc_value, "percValue", &mut errors);

        if let (Some(min), Some(max)) = (self.min_value, self.max_value)
            && min > max
        {
            errors.push(ValidationError::InvalidSensorReport {
                reason: format!("minValue ({min}) cannot exceed maxValue ({max})"),
            });
        }
        if let Some(mean) = self.mean_value {
            if let Some(min) = self.min_value
                && mean < min
            {
                errors.push(ValidationError::InvalidSensorReport {
                    reason: format!("meanValue ({mean}) cannot be less than minValue ({min})"),
                });
            }
            if let Some(max) = self.max_value
                && mean > max
            {
                errors.push(ValidationError::InvalidSensorReport {
                    reason: format!("meanValue ({mean}) cannot exceed maxValue ({max})"),
                });
            }
        }
        if let Some(s_dev) = self.s_dev
            && s_dev < 0.0
        {
            errors.push(ValidationError::InvalidSensorReport {
                reason: format!("sDev ({s_dev}) must be non-negative"),
            });
        }
        match (self.perc_rank, self.perc_value) {
            (Some(rank), Some(_)) => {
                if !(0.0..=100.0).contains(&rank) {
                    errors.push(ValidationError::InvalidSensorReport {
                        reason: format!("percRank ({rank}) must be between 0 and 100"),
                    });
                }
            }
            (Some(_), None) | (None, Some(_)) => {
                errors.push(ValidationError::InvalidSensorReport {
                    reason: "percRank and percValue must either both be set or both be omitted"
                        .to_string(),
                });
            }
            (None, None) => {}
        }
        if let Some(uom) = &self.uom
            && uom.trim().is_empty()
        {
            errors.push(ValidationError::InvalidSensorReport {
                reason: "uom must not be empty when specified".to_string(),
            });
        }
        push_extension_errors(&self.extensions, &mut errors);
        finish_validation(errors)
    }
}

impl SensorElement {
    /// Validates sensor metadata, all contained sensor reports, and extensions.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations found.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        if let Some(meta) = &self.sensor_metadata
            && let Err(mut sub) = meta.validate()
        {
            errors.append(&mut sub);
        }
        match &self.sensor_report {
            Some(reports) if reports.is_empty() => {
                errors.push(ValidationError::EmptyCollection {
                    field: "sensorReport",
                });
            }
            Some(reports) => {
                for report in reports {
                    if let Err(mut sub) = report.validate() {
                        errors.append(&mut sub);
                    }
                }
            }
            None => {}
        }
        push_extension_errors(&self.extensions, &mut errors);
        finish_validation(errors)
    }
}

impl ObjectEvent {
    /// Validates EPCIS 2.0 invariants on this `ObjectEvent`.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations found.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        validate_common_fields(
            &self.event_time_zone_offset,
            self.error_declaration.as_ref(),
            self.sensor_element_list.as_deref(),
            &self.extensions,
            &mut errors,
        );
        validate_quantities(self.quantity_list.as_deref(), &mut errors);
        if let Some(ilmd) = &self.ilmd {
            push_extension_errors(ilmd, &mut errors);
        }
        finish_validation(errors)
    }
}

impl AggregationEvent {
    /// Validates EPCIS 2.0 invariants on this `AggregationEvent`.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations found.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        if self.parent_id.is_none() && self.action != Action::Observe {
            errors.push(ValidationError::MissingRequiredField {
                event_type: "AggregationEvent",
                field: "parentID",
            });
        }
        validate_common_fields(
            &self.event_time_zone_offset,
            self.error_declaration.as_ref(),
            self.sensor_element_list.as_deref(),
            &self.extensions,
            &mut errors,
        );
        validate_quantities(self.child_quantity_list.as_deref(), &mut errors);
        finish_validation(errors)
    }
}

impl TransformationEvent {
    /// Validates EPCIS 2.0 invariants on this `TransformationEvent`.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations found.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        validate_common_fields(
            &self.event_time_zone_offset,
            self.error_declaration.as_ref(),
            self.sensor_element_list.as_deref(),
            &self.extensions,
            &mut errors,
        );
        validate_quantities(self.input_quantity_list.as_deref(), &mut errors);
        validate_quantities(self.output_quantity_list.as_deref(), &mut errors);
        if let Some(ilmd) = &self.ilmd {
            push_extension_errors(ilmd, &mut errors);
        }
        finish_validation(errors)
    }
}

impl AssociationEvent {
    /// Validates EPCIS 2.0 invariants on this `AssociationEvent`.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations found.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        if self.parent_id.is_none() {
            errors.push(ValidationError::MissingRequiredField {
                event_type: "AssociationEvent",
                field: "parentID",
            });
        }
        validate_common_fields(
            &self.event_time_zone_offset,
            self.error_declaration.as_ref(),
            self.sensor_element_list.as_deref(),
            &self.extensions,
            &mut errors,
        );
        validate_quantities(self.child_quantity_list.as_deref(), &mut errors);
        finish_validation(errors)
    }
}

impl TransactionEvent {
    /// Validates EPCIS 2.0 invariants on this `TransactionEvent`.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations found.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        match &self.biz_transaction_list {
            None => errors.push(ValidationError::MissingRequiredField {
                event_type: "TransactionEvent",
                field: "bizTransactionList",
            }),
            Some(list) if list.is_empty() => errors.push(ValidationError::EmptyCollection {
                field: "bizTransactionList",
            }),
            Some(_) => {}
        }
        validate_common_fields(
            &self.event_time_zone_offset,
            self.error_declaration.as_ref(),
            self.sensor_element_list.as_deref(),
            &self.extensions,
            &mut errors,
        );
        validate_quantities(self.quantity_list.as_deref(), &mut errors);
        finish_validation(errors)
    }
}

impl EPCISEvent {
    /// Validates the contained EPCIS 2.0 event against normative rules.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations found.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        match self {
            Self::ObjectEvent(e) => e.validate(),
            Self::AggregationEvent(e) => e.validate(),
            Self::TransformationEvent(e) => e.validate(),
            Self::AssociationEvent(e) => e.validate(),
            Self::TransactionEvent(e) => e.validate(),
        }
    }
}

impl EPCISDocument {
    /// Validates every event contained in the document's `eventList`.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations accumulated across events.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        for event in &self.epcis_body.event_list {
            if let Err(mut sub) = event.validate() {
                errors.append(&mut sub);
            }
        }
        finish_validation(errors)
    }
}

impl EPCISQueryDocument {
    /// Validates every event contained in the query document's `eventList`.
    ///
    /// # Errors
    ///
    /// Returns all [`ValidationError`] violations accumulated across events.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();
        for event in &self.epcis_body.query_results.results_body.event_list {
            if let Err(mut sub) = event.validate() {
                errors.append(&mut sub);
            }
        }
        finish_validation(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_valid_extensions() {
        let mut ext = serde_json::Map::new();
        ext.insert("custom:myField".to_string(), json!("value"));
        ext.insert(
            "http://example.com/vocab#anotherField".to_string(),
            json!(123),
        );
        ext.insert("urn:uuid:12345".to_string(), json!(true));

        assert_eq!(validate_extension_keys(&ext), Ok(()));
    }

    #[test]
    fn test_unqualified_extensions() {
        let mut ext = serde_json::Map::new();
        ext.insert("unqualifiedProperty".to_string(), json!("value"));

        assert_eq!(
            validate_extension_keys(&ext),
            Err(ValidationError::UnqualifiedKey {
                key: "unqualifiedProperty".to_string()
            })
        );
    }

    #[test]
    fn test_invalid_standard_namespace() {
        let mut ext = serde_json::Map::new();
        ext.insert("eventTime".to_string(), json!("2020-03-04T11:00:30.000Z"));

        assert_eq!(
            validate_extension_keys(&ext),
            Err(ValidationError::InvalidStandardPrefix {
                key: "eventTime".to_string()
            })
        );
    }

    #[test]
    fn test_normative_event_and_sensor_validation() {
        use crate::cbv::{StandardBizTransactionType, StandardMeasurementType, uom};
        use crate::types::{BizTransaction, Epc};
        use chrono::{Duration, Utc};

        let now = Utc::now();
        let parent = Epc::try_from("urn:epc:id:sscc:4012345.0123456789").unwrap();

        // AggregationEvent ADD without parentID fails; OBSERVE without parentID succeeds
        let bad_agg = AggregationEvent::new(now, "+00:00", Action::Add);
        assert!(bad_agg.validate().is_err());
        let ok_agg = AggregationEvent::new(now, "Z", Action::Observe);
        assert!(ok_agg.validate().is_ok());

        // AssociationEvent requires parentID
        let bad_assoc = AssociationEvent::new(now, "+01:00", Action::Add);
        assert!(bad_assoc.validate().is_err());
        let ok_assoc = bad_assoc.with_parent_id(parent);
        assert!(ok_assoc.validate().is_ok());

        // TransactionEvent requires non-empty bizTransactionList
        let bad_tx = TransactionEvent::new(now, "+01:00", Action::Observe);
        assert!(bad_tx.validate().is_err());
        let ok_tx = bad_tx.with_biz_transaction_list(vec![BizTransaction::new(
            StandardBizTransactionType::Po,
            "urn:epcglobal:cbv:bt:4012345000009:PO123",
        )]);
        assert!(ok_tx.validate().is_ok());

        // SensorReport & SensorMetadata invariants
        let bad_meta = SensorMetadata {
            start_time: Some(now + Duration::seconds(10)),
            end_time: Some(now),
            ..SensorMetadata::default()
        };
        assert!(bad_meta.validate().is_err());

        let bad_report = SensorReport {
            r#type: Some(StandardMeasurementType::Temperature.into()),
            min_value: Some(10.0),
            max_value: Some(5.0),
            perc_rank: Some(95.0),
            uom: Some(uom::CELSIUS.to_string()),
            ..SensorReport::default()
        };
        let errs = bad_report.validate().unwrap_err();
        assert!(errs.len() >= 2);
    }

    mod prop_tests {
        use super::*;
        use crate::types::Epc;
        use chrono::{DateTime, Utc};
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn prop_document_json_and_xml_roundtrip(
                hour_off in -12_i8..=12,
                temp_c in -40.0_f64..85.0,
                serial in 1_u64..100_000,
            ) {
                let sign = if hour_off < 0 { '-' } else { '+' };
                let tz = format!("{sign}{:02}:00", hour_off.abs());
                let dt = DateTime::parse_from_rfc3339("2025-05-01T12:00:00Z")
                    .unwrap()
                    .with_timezone(&Utc);
                let epc = Epc::from(format!("urn:epc:id:sgtin:4012345.098765.{serial}"));
                let report = SensorReport::from_samples(
                    crate::cbv::StandardMeasurementType::Temperature,
                    crate::cbv::uom::CELSIUS,
                    &[temp_c, temp_c + 1.0],
                ).unwrap();
                let sensor = SensorElement::from_window(dt, dt, None, vec![report]);
                let obj = ObjectEvent::new(dt, tz, Action::Observe)
                    .with_epc_list(vec![epc])
                    .with_sensor_element_list(vec![sensor]);
                let doc = EPCISDocument::new(vec![EPCISEvent::ObjectEvent(obj)]);
                prop_assert!(doc.validate().is_ok());

                let json = serde_json::to_string(&doc).unwrap();
                let back_json: EPCISDocument = serde_json::from_str(&json).unwrap();
                prop_assert!(back_json.validate().is_ok());
                prop_assert_eq!(back_json.epcis_body.event_list.len(), 1);

                #[cfg(feature = "xml")]
                {
                    let xml = doc.to_xml().unwrap();
                    let back_xml = EPCISDocument::from_xml(&xml).unwrap();
                    prop_assert!(back_xml.validate().is_ok());
                    prop_assert_eq!(back_xml.epcis_body.event_list.len(), 1);
                }
            }
        }
    }
}
