#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_auto_cfg))]
#![forbid(unsafe_code)]

pub mod capture;
pub mod client;
pub mod headers;
pub mod query;
pub mod subscription;

pub use capture::{CaptureError, CaptureJob, CaptureJobStatus, CaptureResponse};
pub use client::{
    ClientError, EpcisClient, HttpMethod, HttpRequest, HttpResponse, HttpTransport, Page,
};
pub use headers::{
    CaptureErrorBehaviour, CbvFormat, EpcFormat, EpcisHeaders, HEADER_CAPTURE_ERROR_BEHAVIOUR,
    HEADER_CBV_VERSION, HEADER_CBV_XML_FORMAT, HEADER_EPC_FORMAT, HEADER_EPCIS_VERSION,
    HEADER_EXTENSIONS, HEADER_LINK, HEADER_NEXT_PAGE_TOKEN, extract_next_page_token,
};
pub use query::{EventQuery, encode_query_component};
pub use subscription::{Schedule, Subscription, SubscriptionControls};
