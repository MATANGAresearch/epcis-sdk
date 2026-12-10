#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_auto_cfg))]
#![forbid(unsafe_code)]

pub mod cbv;
pub mod document;
pub mod error;
pub mod events;
pub mod types;
pub mod validation;
#[cfg(feature = "xml")]
mod xml;

// Re-export common types at crate level for convenient usage
pub use cbv::{
    BizStep, BizTransactionType, Disposition, ErrorReason, MeasurementType, SensorAlert,
    SensorComponent, SourceDestType, StandardBizStep, StandardBizTransactionType,
    StandardDisposition, StandardErrorReason, StandardMeasurementType, StandardSensorAlert,
    StandardSensorComponent, StandardSourceDestType, uom,
};
pub use document::{
    EPCISBody, EPCISDocument, EPCISHeader, EPCISMasterData, EPCISQueryBody, EPCISQueryDocument,
    QueryResults, ResultsBody, Vocabulary, VocabularyAttribute, VocabularyElement,
};
pub use error::EpcisModelError;
pub use events::{
    AggregationEvent, AssociationEvent, EPCISEvent, ObjectEvent, PersistentDisposition,
    TransactionEvent, TransformationEvent,
};
pub use types::{
    Action, BizLocation, BizLocationId, BizTransaction, CertificationInfo, Destination, Epc,
    ErrorDeclaration, QuantityElement, ReadPoint, ReadPointId, SensorElement, SensorMetadata,
    SensorReport, Source, TimeZoneOffset,
};
pub use validation::{ValidationError, validate_extension_keys};
