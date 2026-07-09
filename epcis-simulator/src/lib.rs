//! Digital-twin EPCIS event generation for the Skippy Foods demo facility.
//!
//! The library half of the simulator: [`skippy`] builds one production
//! run's worth of typed EPCIS 2.0 documents (master data plus six events)
//! from randomized process telemetry. The binary drives it on an interval
//! and POSTs the documents to an `OpenEPCIS` capture endpoint.

#![deny(missing_docs)]
#![deny(unsafe_code)]
#![warn(clippy::pedantic)]

pub mod skippy;
