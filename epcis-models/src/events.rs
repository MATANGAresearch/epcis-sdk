//! EPCIS 2.0 event model definitions.

use crate::cbv::{BizStep, Disposition};
use crate::types::{
    Action, BizLocation, BizTransaction, CertificationInfo, Destination, Epc, ErrorDeclaration,
    QuantityElement, ReadPoint, SensorElement, Source,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

macro_rules! impl_common_event_builders {
    ($Event:ident) => {
        impl $Event {
            /// Sets `recordTime`.
            #[must_use]
            pub fn with_record_time(mut self, record_time: DateTime<Utc>) -> Self {
                self.record_time = Some(record_time);
                self
            }

            /// Sets `eventID`.
            #[must_use]
            pub fn with_event_id(mut self, event_id: impl Into<String>) -> Self {
                self.event_id = Some(event_id.into());
                self
            }

            /// Sets `errorDeclaration`.
            #[must_use]
            pub fn with_error_declaration(mut self, error_declaration: ErrorDeclaration) -> Self {
                self.error_declaration = Some(error_declaration);
                self
            }

            /// Sets `certificationInfo`.
            #[must_use]
            pub fn with_certification_info(
                mut self,
                certification_info: impl Into<CertificationInfo>,
            ) -> Self {
                self.certification_info = Some(certification_info.into());
                self
            }

            /// Sets `bizStep`.
            #[must_use]
            pub fn with_biz_step(mut self, biz_step: impl Into<BizStep>) -> Self {
                self.biz_step = Some(biz_step.into());
                self
            }

            /// Sets `disposition`.
            #[must_use]
            pub fn with_disposition(mut self, disposition: impl Into<Disposition>) -> Self {
                self.disposition = Some(disposition.into());
                self
            }

            /// Sets `readPoint`.
            #[must_use]
            pub fn with_read_point(mut self, read_point: ReadPoint) -> Self {
                self.read_point = Some(read_point);
                self
            }

            /// Sets `bizLocation`.
            #[must_use]
            pub fn with_biz_location(mut self, biz_location: BizLocation) -> Self {
                self.biz_location = Some(biz_location);
                self
            }

            /// Sets `bizTransactionList`.
            #[must_use]
            pub fn with_biz_transaction_list(mut self, list: Vec<BizTransaction>) -> Self {
                self.biz_transaction_list = Some(list);
                self
            }

            /// Sets `sourceList`.
            #[must_use]
            pub fn with_source_list(mut self, list: Vec<Source>) -> Self {
                self.source_list = Some(list);
                self
            }

            /// Sets `destinationList`.
            #[must_use]
            pub fn with_destination_list(mut self, list: Vec<Destination>) -> Self {
                self.destination_list = Some(list);
                self
            }

            /// Sets `sensorElementList`.
            #[must_use]
            pub fn with_sensor_element_list(mut self, list: Vec<SensorElement>) -> Self {
                self.sensor_element_list = Some(list);
                self
            }

            /// Inserts a single namespace-qualified extension key/value pair.
            #[must_use]
            pub fn with_extension(
                mut self,
                key: impl Into<String>,
                value: serde_json::Value,
            ) -> Self {
                self.extensions.insert(key.into(), value);
                self
            }
        }
    };
}

/// Persistent disposition settings for tracking updates in an `ObjectEvent` or `TransformationEvent`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistentDisposition {
    /// List of dispositions to unset
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unset: Option<Vec<Disposition>>,
    /// List of dispositions to set
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set: Option<Vec<Disposition>>,
}

/// An `ObjectEvent` captures an observation, addition, or deletion of specific items.
///
/// # Examples
///
/// ```
/// use epcis_models::{ObjectEvent, Action};
/// use chrono::Utc;
///
/// let event = ObjectEvent::new(
///     Utc::now(),
///     "+00:00".to_string(),
///     Action::Observe
/// );
/// assert_eq!(event.action, Action::Observe);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectEvent {
    /// Date and time when the event occurred
    #[serde(with = "crate::document::datetime_serde")]
    pub event_time: DateTime<Utc>,
    /// Timezone offset (e.g. "+01:00")
    pub event_time_zone_offset: String,
    /// Record timestamp (optional, set by repository)
    #[serde(
        default,
        with = "crate::document::opt_datetime_serde",
        skip_serializing_if = "Option::is_none"
    )]
    pub record_time: Option<DateTime<Utc>>,
    /// Event identifier (often URN like urn:uuid)
    #[serde(rename = "eventID", skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    /// Error declaration for corrective events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_declaration: Option<ErrorDeclaration>,
    /// Certification information URI(s) relevant to the event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certification_info: Option<CertificationInfo>,

    /// Action specifying lifecycle state change
    pub action: Action,
    /// List of item EPCs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub epc_list: Option<Vec<Epc>>,
    /// List of class/quantity items
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_list: Option<Vec<QuantityElement>>,

    /// Business step (e.g. receiving)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_step: Option<BizStep>,
    /// Item disposition (e.g. `in_transit`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposition: Option<Disposition>,
    /// Read point identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_point: Option<ReadPoint>,
    /// Business location identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_location: Option<BizLocation>,
    /// List of business transactions linked to the event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_transaction_list: Option<Vec<BizTransaction>>,
    /// List of source identifiers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_list: Option<Vec<Source>>,
    /// List of destination identifiers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_list: Option<Vec<Destination>>,
    /// List of sensor records
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_element_list: Option<Vec<SensorElement>>,
    /// Persistent state changes of disposition
    #[serde(skip_serializing_if = "Option::is_none")]
    pub persistent_disposition: Option<PersistentDisposition>,
    /// Instance/lot master data describing the objects (namespace-qualified entries)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ilmd: Option<serde_json::Map<String, serde_json::Value>>,

    /// Extra custom JSON elements
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

impl ObjectEvent {
    /// Creates a new `ObjectEvent` with required properties.
    #[must_use]
    pub fn new(event_time: DateTime<Utc>, tz_offset: impl Into<String>, action: Action) -> Self {
        Self {
            event_time,
            event_time_zone_offset: tz_offset.into(),
            record_time: None,
            event_id: None,
            error_declaration: None,
            certification_info: None,
            action,
            epc_list: None,
            quantity_list: None,
            biz_step: None,
            disposition: None,
            read_point: None,
            biz_location: None,
            biz_transaction_list: None,
            source_list: None,
            destination_list: None,
            sensor_element_list: None,
            persistent_disposition: None,
            ilmd: None,
            extensions: serde_json::Map::new(),
        }
    }

    /// Sets `epcList`.
    #[must_use]
    pub fn with_epc_list(mut self, epc_list: Vec<Epc>) -> Self {
        self.epc_list = Some(epc_list);
        self
    }

    /// Sets `quantityList`.
    #[must_use]
    pub fn with_quantity_list(mut self, quantity_list: Vec<QuantityElement>) -> Self {
        self.quantity_list = Some(quantity_list);
        self
    }

    /// Sets `persistentDisposition`.
    #[must_use]
    pub fn with_persistent_disposition(
        mut self,
        persistent_disposition: PersistentDisposition,
    ) -> Self {
        self.persistent_disposition = Some(persistent_disposition);
        self
    }

    /// Sets `ilmd` (instance/lot master data).
    #[must_use]
    pub fn with_ilmd(mut self, ilmd: serde_json::Map<String, serde_json::Value>) -> Self {
        self.ilmd = Some(ilmd);
        self
    }
}

impl_common_event_builders!(ObjectEvent);

/// An `AggregationEvent` captures an event where objects are aggregated into a parent container.
///
/// # Examples
///
/// ```
/// use epcis_models::{AggregationEvent, Action, Epc};
/// use chrono::Utc;
///
/// let parent = Epc::try_from("urn:epc:id:sscc:4012345.0123456789").unwrap();
/// let child = Epc::try_from("urn:epc:id:sgtin:4012345.098765.12345").unwrap();
///
/// let event = AggregationEvent::new(
///     Utc::now(),
///     "+00:00",
///     Action::Add
/// )
/// .with_parent_id(parent)
/// .with_child_epcs(vec![child]);
///
/// assert_eq!(event.action, Action::Add);
/// assert!(event.parent_id.is_some());
/// assert!(event.child_epcs.is_some());
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregationEvent {
    /// Date and time when the event occurred
    #[serde(with = "crate::document::datetime_serde")]
    pub event_time: DateTime<Utc>,
    /// Timezone offset
    pub event_time_zone_offset: String,
    /// Record timestamp (optional)
    #[serde(
        default,
        with = "crate::document::opt_datetime_serde",
        skip_serializing_if = "Option::is_none"
    )]
    pub record_time: Option<DateTime<Utc>>,
    /// Event identifier
    #[serde(rename = "eventID", skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    /// Error declaration details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_declaration: Option<ErrorDeclaration>,
    /// Certification information URI(s) relevant to the event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certification_info: Option<CertificationInfo>,

    /// Action specifying parent-child state change (ADD, DELETE, OBSERVE)
    pub action: Action,
    /// Parent container EPC
    #[serde(rename = "parentID", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Epc>,
    /// List of child EPCs
    #[serde(rename = "childEPCs", skip_serializing_if = "Option::is_none")]
    pub child_epcs: Option<Vec<Epc>>,
    /// List of child quantities
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_quantity_list: Option<Vec<QuantityElement>>,

    /// Business step (e.g. packing)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_step: Option<BizStep>,
    /// Disposition
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposition: Option<Disposition>,
    /// Read point
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_point: Option<ReadPoint>,
    /// Business location
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_location: Option<BizLocation>,
    /// Business transactions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_transaction_list: Option<Vec<BizTransaction>>,
    /// Source list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_list: Option<Vec<Source>>,
    /// Destination list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_list: Option<Vec<Destination>>,
    /// Sensor element list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_element_list: Option<Vec<SensorElement>>,

    /// Extra custom fields
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

impl AggregationEvent {
    /// Creates a new `AggregationEvent` with required properties.
    #[must_use]
    pub fn new(event_time: DateTime<Utc>, tz_offset: impl Into<String>, action: Action) -> Self {
        Self {
            event_time,
            event_time_zone_offset: tz_offset.into(),
            record_time: None,
            event_id: None,
            error_declaration: None,
            certification_info: None,
            action,
            parent_id: None,
            child_epcs: None,
            child_quantity_list: None,
            biz_step: None,
            disposition: None,
            read_point: None,
            biz_location: None,
            biz_transaction_list: None,
            source_list: None,
            destination_list: None,
            sensor_element_list: None,
            extensions: serde_json::Map::new(),
        }
    }

    /// Sets `parentID`.
    #[must_use]
    pub fn with_parent_id(mut self, parent_id: Epc) -> Self {
        self.parent_id = Some(parent_id);
        self
    }

    /// Sets `childEPCs`.
    #[must_use]
    pub fn with_child_epcs(mut self, child_epcs: Vec<Epc>) -> Self {
        self.child_epcs = Some(child_epcs);
        self
    }

    /// Sets `childQuantityList`.
    #[must_use]
    pub fn with_child_quantity_list(mut self, list: Vec<QuantityElement>) -> Self {
        self.child_quantity_list = Some(list);
        self
    }
}

impl_common_event_builders!(AggregationEvent);

/// A `TransformationEvent` captures the consumption of input items and the creation of output items.
///
/// # Examples
///
/// ```
/// use epcis_models::{TransformationEvent, Epc};
/// use chrono::Utc;
///
/// let input = Epc::try_from("urn:epc:id:sgtin:4012345.098765.11111").unwrap();
/// let output = Epc::try_from("urn:epc:id:sgtin:4012345.098765.22222").unwrap();
///
/// let event = TransformationEvent::new(
///     Utc::now(),
///     "+00:00"
/// )
/// .with_input_epc_list(vec![input])
/// .with_output_epc_list(vec![output]);
///
/// assert!(event.input_epc_list.is_some());
/// assert!(event.output_epc_list.is_some());
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformationEvent {
    /// Date and time when the event occurred
    #[serde(with = "crate::document::datetime_serde")]
    pub event_time: DateTime<Utc>,
    /// Timezone offset
    pub event_time_zone_offset: String,
    /// Record timestamp
    #[serde(
        default,
        with = "crate::document::opt_datetime_serde",
        skip_serializing_if = "Option::is_none"
    )]
    pub record_time: Option<DateTime<Utc>>,
    /// Event identifier
    #[serde(rename = "eventID", skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    /// Error declaration details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_declaration: Option<ErrorDeclaration>,
    /// Certification information URI(s) relevant to the event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certification_info: Option<CertificationInfo>,

    /// Input item EPCs
    #[serde(rename = "inputEPCList", skip_serializing_if = "Option::is_none")]
    pub input_epc_list: Option<Vec<Epc>>,
    /// Input item quantities
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_quantity_list: Option<Vec<QuantityElement>>,
    /// Output item EPCs
    #[serde(rename = "outputEPCList", skip_serializing_if = "Option::is_none")]
    pub output_epc_list: Option<Vec<Epc>>,
    /// Output item quantities
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_quantity_list: Option<Vec<QuantityElement>>,
    /// Unique transformation logic identifier
    #[serde(rename = "transformationID", skip_serializing_if = "Option::is_none")]
    pub transformation_id: Option<String>,

    /// Business step
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_step: Option<BizStep>,
    /// Disposition
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposition: Option<Disposition>,
    /// Read point
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_point: Option<ReadPoint>,
    /// Business location
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_location: Option<BizLocation>,
    /// Business transactions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_transaction_list: Option<Vec<BizTransaction>>,
    /// Source list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_list: Option<Vec<Source>>,
    /// Destination list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_list: Option<Vec<Destination>>,
    /// Sensor element list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_element_list: Option<Vec<SensorElement>>,
    /// Persistent state changes of disposition for output objects
    #[serde(skip_serializing_if = "Option::is_none")]
    pub persistent_disposition: Option<PersistentDisposition>,
    /// Instance/lot master data describing the outputs (namespace-qualified entries)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ilmd: Option<serde_json::Map<String, serde_json::Value>>,

    /// Extra custom fields
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

impl TransformationEvent {
    /// Creates a new `TransformationEvent` with required properties.
    #[must_use]
    pub fn new(event_time: DateTime<Utc>, tz_offset: impl Into<String>) -> Self {
        Self {
            event_time,
            event_time_zone_offset: tz_offset.into(),
            record_time: None,
            event_id: None,
            error_declaration: None,
            certification_info: None,
            input_epc_list: None,
            input_quantity_list: None,
            output_epc_list: None,
            output_quantity_list: None,
            transformation_id: None,
            biz_step: None,
            disposition: None,
            read_point: None,
            biz_location: None,
            biz_transaction_list: None,
            source_list: None,
            destination_list: None,
            sensor_element_list: None,
            persistent_disposition: None,
            ilmd: None,
            extensions: serde_json::Map::new(),
        }
    }

    /// Sets `inputEPCList`.
    #[must_use]
    pub fn with_input_epc_list(mut self, list: Vec<Epc>) -> Self {
        self.input_epc_list = Some(list);
        self
    }

    /// Sets `inputQuantityList`.
    #[must_use]
    pub fn with_input_quantity_list(mut self, list: Vec<QuantityElement>) -> Self {
        self.input_quantity_list = Some(list);
        self
    }

    /// Sets `outputEPCList`.
    #[must_use]
    pub fn with_output_epc_list(mut self, list: Vec<Epc>) -> Self {
        self.output_epc_list = Some(list);
        self
    }

    /// Sets `outputQuantityList`.
    #[must_use]
    pub fn with_output_quantity_list(mut self, list: Vec<QuantityElement>) -> Self {
        self.output_quantity_list = Some(list);
        self
    }

    /// Sets `transformationID`.
    #[must_use]
    pub fn with_transformation_id(mut self, transformation_id: impl Into<String>) -> Self {
        self.transformation_id = Some(transformation_id.into());
        self
    }

    /// Sets `persistentDisposition`.
    #[must_use]
    pub fn with_persistent_disposition(
        mut self,
        persistent_disposition: PersistentDisposition,
    ) -> Self {
        self.persistent_disposition = Some(persistent_disposition);
        self
    }

    /// Sets `ilmd` (instance/lot master data).
    #[must_use]
    pub fn with_ilmd(mut self, ilmd: serde_json::Map<String, serde_json::Value>) -> Self {
        self.ilmd = Some(ilmd);
        self
    }
}

impl_common_event_builders!(TransformationEvent);

/// An `AssociationEvent` captures the assembly or disassembly of reusable assets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssociationEvent {
    /// Date and time when the event occurred
    #[serde(with = "crate::document::datetime_serde")]
    pub event_time: DateTime<Utc>,
    /// Timezone offset
    pub event_time_zone_offset: String,
    /// Record timestamp
    #[serde(
        default,
        with = "crate::document::opt_datetime_serde",
        skip_serializing_if = "Option::is_none"
    )]
    pub record_time: Option<DateTime<Utc>>,
    /// Event identifier
    #[serde(rename = "eventID", skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    /// Error declaration details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_declaration: Option<ErrorDeclaration>,
    /// Certification information URI(s) relevant to the event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certification_info: Option<CertificationInfo>,

    /// Action specifying parent-child state change (ADD, DELETE, OBSERVE)
    pub action: Action,
    /// Parent container EPC
    #[serde(rename = "parentID", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Epc>,
    /// List of child EPCs
    #[serde(rename = "childEPCs", skip_serializing_if = "Option::is_none")]
    pub child_epcs: Option<Vec<Epc>>,
    /// List of child quantities
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_quantity_list: Option<Vec<QuantityElement>>,

    /// Business step
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_step: Option<BizStep>,
    /// Disposition
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposition: Option<Disposition>,
    /// Read point
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_point: Option<ReadPoint>,
    /// Business location
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_location: Option<BizLocation>,
    /// Business transactions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_transaction_list: Option<Vec<BizTransaction>>,
    /// Source list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_list: Option<Vec<Source>>,
    /// Destination list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_list: Option<Vec<Destination>>,
    /// Sensor element list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_element_list: Option<Vec<SensorElement>>,

    /// Extra custom fields
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

impl AssociationEvent {
    /// Creates a new `AssociationEvent` with required properties.
    #[must_use]
    pub fn new(event_time: DateTime<Utc>, tz_offset: impl Into<String>, action: Action) -> Self {
        Self {
            event_time,
            event_time_zone_offset: tz_offset.into(),
            record_time: None,
            event_id: None,
            error_declaration: None,
            certification_info: None,
            action,
            parent_id: None,
            child_epcs: None,
            child_quantity_list: None,
            biz_step: None,
            disposition: None,
            read_point: None,
            biz_location: None,
            biz_transaction_list: None,
            source_list: None,
            destination_list: None,
            sensor_element_list: None,
            extensions: serde_json::Map::new(),
        }
    }

    /// Sets `parentID`.
    #[must_use]
    pub fn with_parent_id(mut self, parent_id: Epc) -> Self {
        self.parent_id = Some(parent_id);
        self
    }

    /// Sets `childEPCs`.
    #[must_use]
    pub fn with_child_epcs(mut self, child_epcs: Vec<Epc>) -> Self {
        self.child_epcs = Some(child_epcs);
        self
    }

    /// Sets `childQuantityList`.
    #[must_use]
    pub fn with_child_quantity_list(mut self, list: Vec<QuantityElement>) -> Self {
        self.child_quantity_list = Some(list);
        self
    }
}

impl_common_event_builders!(AssociationEvent);

/// A `TransactionEvent` captures items associated with a business transaction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionEvent {
    /// Date and time when the event occurred
    #[serde(with = "crate::document::datetime_serde")]
    pub event_time: DateTime<Utc>,
    /// Timezone offset
    pub event_time_zone_offset: String,
    /// Record timestamp
    #[serde(
        default,
        with = "crate::document::opt_datetime_serde",
        skip_serializing_if = "Option::is_none"
    )]
    pub record_time: Option<DateTime<Utc>>,
    /// Event identifier
    #[serde(rename = "eventID", skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    /// Error declaration details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_declaration: Option<ErrorDeclaration>,
    /// Certification information URI(s) relevant to the event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certification_info: Option<CertificationInfo>,

    /// Action specifying parent-child state change
    pub action: Action,
    /// Parent identifier
    #[serde(rename = "parentID", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Epc>,
    /// List of item EPCs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub epc_list: Option<Vec<Epc>>,
    /// List of quantities
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_list: Option<Vec<QuantityElement>>,

    /// Business step
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_step: Option<BizStep>,
    /// Disposition
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposition: Option<Disposition>,
    /// Read point
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_point: Option<ReadPoint>,
    /// Business location
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_location: Option<BizLocation>,
    /// Business transactions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_transaction_list: Option<Vec<BizTransaction>>,
    /// Source list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_list: Option<Vec<Source>>,
    /// Destination list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_list: Option<Vec<Destination>>,
    /// Sensor element list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_element_list: Option<Vec<SensorElement>>,

    /// Extra custom fields
    #[serde(flatten)]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

impl TransactionEvent {
    /// Creates a new `TransactionEvent` with required properties.
    #[must_use]
    pub fn new(event_time: DateTime<Utc>, tz_offset: impl Into<String>, action: Action) -> Self {
        Self {
            event_time,
            event_time_zone_offset: tz_offset.into(),
            record_time: None,
            event_id: None,
            error_declaration: None,
            certification_info: None,
            action,
            parent_id: None,
            epc_list: None,
            quantity_list: None,
            biz_step: None,
            disposition: None,
            read_point: None,
            biz_location: None,
            biz_transaction_list: None,
            source_list: None,
            destination_list: None,
            sensor_element_list: None,
            extensions: serde_json::Map::new(),
        }
    }

    /// Sets `parentID`.
    #[must_use]
    pub fn with_parent_id(mut self, parent_id: Epc) -> Self {
        self.parent_id = Some(parent_id);
        self
    }

    /// Sets `epcList`.
    #[must_use]
    pub fn with_epc_list(mut self, epc_list: Vec<Epc>) -> Self {
        self.epc_list = Some(epc_list);
        self
    }

    /// Sets `quantityList`.
    #[must_use]
    pub fn with_quantity_list(mut self, list: Vec<QuantityElement>) -> Self {
        self.quantity_list = Some(list);
        self
    }
}

impl_common_event_builders!(TransactionEvent);

/// Sum-type representing any EPCIS event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EPCISEvent {
    /// An `ObjectEvent` variant.
    ObjectEvent(ObjectEvent),
    /// An `AggregationEvent` variant.
    AggregationEvent(AggregationEvent),
    /// A `TransformationEvent` variant.
    TransformationEvent(TransformationEvent),
    /// An `AssociationEvent` variant.
    AssociationEvent(AssociationEvent),
    /// A `TransactionEvent` variant.
    TransactionEvent(TransactionEvent),
}

impl From<ObjectEvent> for EPCISEvent {
    fn from(event: ObjectEvent) -> Self {
        EPCISEvent::ObjectEvent(event)
    }
}

impl From<AggregationEvent> for EPCISEvent {
    fn from(event: AggregationEvent) -> Self {
        EPCISEvent::AggregationEvent(event)
    }
}

impl From<TransformationEvent> for EPCISEvent {
    fn from(event: TransformationEvent) -> Self {
        EPCISEvent::TransformationEvent(event)
    }
}

impl From<AssociationEvent> for EPCISEvent {
    fn from(event: AssociationEvent) -> Self {
        EPCISEvent::AssociationEvent(event)
    }
}

impl From<TransactionEvent> for EPCISEvent {
    fn from(event: TransactionEvent) -> Self {
        EPCISEvent::TransactionEvent(event)
    }
}
