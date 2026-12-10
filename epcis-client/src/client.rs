//! Transport-agnostic GS1 EPCIS 2.0 Capture, Query, and Standing Subscription client.

use crate::capture::{CaptureJob, CaptureResponse};
use crate::headers::{EpcisHeaders, extract_next_page_token};
use crate::query::{EventQuery, encode_query_component};
use crate::subscription::{Subscription, SubscriptionControls};
use epcis_hash::{HashOptions, compute_canonical_hash_with_options};
use epcis_models::{EPCISDocument, EPCISEvent, EPCISQueryDocument};
use thiserror::Error;

/// HTTP verb for transport requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HttpMethod {
    /// `GET`
    Get,
    /// `POST`
    Post,
    /// `DELETE`
    Delete,
    /// `PUT`
    Put,
}

/// Outbound HTTP request built by [`EpcisClient`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    /// Request method.
    pub method: HttpMethod,
    /// Fully constructed URL including base URL and query string.
    pub url: String,
    /// Request HTTP headers `(name, value)`.
    pub headers: Vec<(String, String)>,
    /// Optional serialized request payload (JSON).
    pub body: Option<Vec<u8>>,
}

/// HTTP response returned by an [`HttpTransport`] implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    /// HTTP status code (e.g. `200`, `201`, `202`, `204`).
    pub status: u16,
    /// Response headers `(name, value)`.
    pub headers: Vec<(String, String)>,
    /// Raw response body bytes.
    pub body: Vec<u8>,
}

/// Minimal synchronous HTTP transport abstraction implemented by callers (`reqwest`, `ureq`, mock, etc.).
pub trait HttpTransport {
    /// Executes an HTTP request and returns the raw response.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Transport`] on network or I/O failure.
    fn execute(&self, request: HttpRequest) -> Result<HttpResponse, ClientError>;
}

impl<T: HttpTransport + ?Sized> HttpTransport for &T {
    fn execute(&self, request: HttpRequest) -> Result<HttpResponse, ClientError> {
        (*self).execute(request)
    }
}

/// Errors produced by [`EpcisClient`].
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ClientError {
    /// Transport-level network or I/O error.
    #[error("HTTP transport error: {0}")]
    Transport(String),

    /// Repository returned a non-2xx HTTP status code.
    #[error("EPCIS server returned HTTP {status}: {body}")]
    HttpStatus {
        /// HTTP status code.
        status: u16,
        /// UTF-8 (lossy) response body for diagnostics.
        body: String,
    },

    /// Invalid client configuration or missing expected response metadata.
    #[error("invalid client configuration or response: {0}")]
    InvalidConfig(String),

    /// JSON serialization or deserialization failure.
    #[error("JSON error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Canonical event hashing failure during auto-`eventID` computation.
    #[error("hashing error: {0}")]
    Hash(#[from] epcis_hash::EpcisHashError),
}

/// Paginated response wrapper returned by [`EpcisClient::query_events_page`].
#[derive(Debug, Clone, PartialEq)]
pub struct Page<T> {
    /// Events decoded from the current page.
    pub items: Vec<T>,
    /// Cursor token for fetching the next page, if advertised by response headers.
    pub next_page_token: Option<String>,
}

/// Transport-agnostic GS1 EPCIS 2.0 Capture, Query, and Subscription protocol client.
#[derive(Debug, Clone)]
pub struct EpcisClient<T> {
    base_url: String,
    transport: T,
    headers: EpcisHeaders,
    auto_hash_event_ids: bool,
    hash_options: HashOptions,
}

impl<T: HttpTransport> EpcisClient<T> {
    /// Creates a new [`EpcisClient`] targeting `base_url` with default GS1 2.0 headers.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::InvalidConfig`] if `base_url` is empty or lacks an `http://`/`https://` scheme.
    pub fn new(base_url: impl Into<String>, transport: T) -> Result<Self, ClientError> {
        let base = base_url.into().trim().trim_end_matches('/').to_string();
        if !(base.starts_with("http://") || base.starts_with("https://")) {
            return Err(ClientError::InvalidConfig(format!(
                "base_url must begin with http:// or https://, got '{base}'"
            )));
        }
        Ok(Self {
            base_url: base,
            transport,
            headers: EpcisHeaders::default(),
            auto_hash_event_ids: false,
            hash_options: HashOptions::default(),
        })
    }

    /// Configures default GS1 EPCIS 2.0 HTTP headers sent on requests.
    #[must_use]
    pub fn with_headers(mut self, headers: EpcisHeaders) -> Self {
        self.headers = headers;
        self
    }

    /// Enables or disables automatic EPCIS 2.0 `ni:///...` `eventID` generation for events missing one.
    #[must_use]
    pub const fn with_auto_hash_event_ids(mut self, enabled: bool) -> Self {
        self.auto_hash_event_ids = enabled;
        self
    }

    /// Configures the CBV version and hash algorithm used when `auto_hash_event_ids` is enabled.
    #[must_use]
    pub const fn with_hash_options(mut self, options: HashOptions) -> Self {
        self.hash_options = options;
        self
    }

    /// Populates `eventID` on every event in `doc` that does not already have one using
    /// [`compute_canonical_hash_with_options`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Hash`] if canonicalization fails.
    pub fn auto_hash_event_ids(&self, doc: &mut EPCISDocument) -> Result<(), ClientError> {
        for event in &mut doc.epcis_body.event_list {
            ensure_event_id(event, self.hash_options)?;
        }
        Ok(())
    }

    /// Captures an [`EPCISDocument`] via `POST /capture`.
    ///
    /// If `with_auto_hash_event_ids(true)` was configured, any event with `event_id == None`
    /// receives its deterministic `ni:///...` canonical hash before transmission.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on hashing, serialization, transport, or non-2xx HTTP status.
    pub fn capture_document(&self, doc: &EPCISDocument) -> Result<CaptureResponse, ClientError> {
        let mut payload = doc.clone();
        if self.auto_hash_event_ids {
            self.auto_hash_event_ids(&mut payload)?;
        }
        let body = serde_json::to_vec(&payload)?;
        let resp = self.send(HttpMethod::Post, "/capture", true, Some(body))?;
        Ok(parse_capture_response(&resp))
    }

    /// Captures a single [`EPCISEvent`] synchronously via `POST /events`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on hashing, serialization, transport, or non-2xx HTTP status.
    pub fn capture_event(&self, mut event: EPCISEvent) -> Result<CaptureResponse, ClientError> {
        if self.auto_hash_event_ids {
            ensure_event_id(&mut event, self.hash_options)?;
        }
        let body = serde_json::to_vec(&event)?;
        let resp = self.send(HttpMethod::Post, "/events", true, Some(body))?;
        Ok(parse_capture_response(&resp))
    }

    /// Retrieves capture job status via `GET /capture/{captureID}`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport, non-2xx HTTP status, or JSON decoding errors.
    pub fn get_capture_job(&self, capture_id: &str) -> Result<CaptureJob, ClientError> {
        let path = format!("/capture/{}", encode_query_component(capture_id));
        let resp = self.send(HttpMethod::Get, &path, false, None)?;
        Ok(serde_json::from_slice(&resp.body)?)
    }

    /// Lists capture jobs via `GET /capture`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport, non-2xx HTTP status, or JSON decoding errors.
    pub fn list_capture_jobs(&self) -> Result<Vec<CaptureJob>, ClientError> {
        let resp = self.send(HttpMethod::Get, "/capture", false, None)?;
        Ok(serde_json::from_slice(&resp.body)?)
    }

    /// Queries events matching `query` via `GET /events?...`, returning the full [`EPCISQueryDocument`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport, non-2xx HTTP status, or JSON decoding errors.
    pub fn query_events(&self, query: &EventQuery) -> Result<EPCISQueryDocument, ClientError> {
        let path = format!("/events{}", query.to_query_string());
        let resp = self.send(HttpMethod::Get, &path, false, None)?;
        Ok(serde_json::from_slice(&resp.body)?)
    }

    /// Queries a single page of events via `GET /events?...`, extracting pagination tokens from headers.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport, non-2xx HTTP status, or JSON decoding errors.
    pub fn query_events_page(&self, query: &EventQuery) -> Result<Page<EPCISEvent>, ClientError> {
        let path = format!("/events{}", query.to_query_string());
        let resp = self.send(HttpMethod::Get, &path, false, None)?;
        let next_page_token = extract_next_page_token(&resp.headers);
        let doc: EPCISQueryDocument = serde_json::from_slice(&resp.body)?;
        Ok(Page {
            items: doc.epcis_body.query_results.results_body.event_list,
            next_page_token,
        })
    }

    /// Fetches a single event by `eventID` via `GET /events/{eventID}`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport, non-2xx HTTP status, or JSON decoding errors.
    pub fn get_event_by_id(&self, event_id: &str) -> Result<EPCISEvent, ClientError> {
        let path = format!("/events/{}", encode_query_component(event_id));
        let resp = self.send(HttpMethod::Get, &path, false, None)?;
        Ok(serde_json::from_slice(&resp.body)?)
    }

    /// Registers a standing query subscription via `POST /queries/{queryName}/subscriptions`.
    ///
    /// Returns the created `subscriptionID` from the `Location` header or JSON response.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on serialization, transport, non-2xx HTTP status, or missing ID.
    pub fn create_subscription(
        &self,
        query_name: &str,
        controls: &SubscriptionControls,
    ) -> Result<String, ClientError> {
        let path = format!(
            "/queries/{}/subscriptions",
            encode_query_component(query_name)
        );
        let body = serde_json::to_vec(controls)?;
        let resp = self.send(HttpMethod::Post, &path, false, Some(body))?;
        if let Some(id) = extract_location_tail(&resp.headers) {
            return Ok(id);
        }
        if !resp.body.is_empty() {
            let sub: Subscription = serde_json::from_slice(&resp.body)?;
            return Ok(sub.subscription_id);
        }
        Err(ClientError::InvalidConfig(
            "subscription creation succeeded without Location header or subscriptionID payload"
                .to_string(),
        ))
    }

    /// Lists standing query subscriptions via `GET /queries/{queryName}/subscriptions`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport, non-2xx HTTP status, or JSON decoding errors.
    pub fn list_subscriptions(&self, query_name: &str) -> Result<Vec<Subscription>, ClientError> {
        let path = format!(
            "/queries/{}/subscriptions",
            encode_query_component(query_name)
        );
        let resp = self.send(HttpMethod::Get, &path, false, None)?;
        Ok(serde_json::from_slice(&resp.body)?)
    }

    /// Deletes a standing query subscription via `DELETE /queries/{queryName}/subscriptions/{subscriptionID}`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport or non-2xx HTTP status.
    pub fn delete_subscription(
        &self,
        query_name: &str,
        subscription_id: &str,
    ) -> Result<(), ClientError> {
        let path = format!(
            "/queries/{}/subscriptions/{}",
            encode_query_component(query_name),
            encode_query_component(subscription_id)
        );
        let _ = self.send(HttpMethod::Delete, &path, false, None)?;
        Ok(())
    }

    fn send(
        &self,
        method: HttpMethod,
        path_and_query: &str,
        include_capture_headers: bool,
        body: Option<Vec<u8>>,
    ) -> Result<HttpResponse, ClientError> {
        let mut headers = self.headers.to_header_pairs(include_capture_headers);
        headers.push(("Accept".to_string(), "application/json".to_string()));
        if body.is_some() {
            headers.push(("Content-Type".to_string(), "application/json".to_string()));
        }
        let req = HttpRequest {
            method,
            url: format!("{}{path_and_query}", self.base_url),
            headers,
            body,
        };
        let resp = self.transport.execute(req)?;
        if !(200..300).contains(&resp.status) {
            return Err(ClientError::HttpStatus {
                status: resp.status,
                body: String::from_utf8_lossy(&resp.body).into_owned(),
            });
        }
        Ok(resp)
    }
}

fn event_id_slot(event: &mut EPCISEvent) -> &mut Option<String> {
    match event {
        EPCISEvent::ObjectEvent(e) => &mut e.event_id,
        EPCISEvent::AggregationEvent(e) => &mut e.event_id,
        EPCISEvent::TransformationEvent(e) => &mut e.event_id,
        EPCISEvent::AssociationEvent(e) => &mut e.event_id,
        EPCISEvent::TransactionEvent(e) => &mut e.event_id,
    }
}

fn ensure_event_id(event: &mut EPCISEvent, options: HashOptions) -> Result<(), ClientError> {
    if event_id_slot(event).is_none() {
        let hash = compute_canonical_hash_with_options(event, options)?;
        *event_id_slot(event) = Some(hash);
    }
    Ok(())
}

fn extract_header_ci<'a>(headers: &'a [(String, String)], target: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(target))
        .map(|(_, v)| v.trim())
}

fn extract_location_tail(headers: &[(String, String)]) -> Option<String> {
    let loc = extract_header_ci(headers, "Location")?;
    let without_query = loc.split('?').next().unwrap_or(loc).trim_end_matches('/');
    let tail = without_query.rsplit('/').next().unwrap_or(without_query);
    (!tail.is_empty()).then(|| tail.to_string())
}

fn parse_capture_response(resp: &HttpResponse) -> CaptureResponse {
    let location = extract_header_ci(&resp.headers, "Location").map(str::to_string);
    let mut capture_id = extract_location_tail(&resp.headers);
    let job = if resp.body.is_empty() {
        None
    } else {
        serde_json::from_slice::<CaptureJob>(&resp.body).ok()
    };
    if capture_id.is_none()
        && let Some(ref j) = job
    {
        capture_id = Some(j.capture_id.clone());
    }
    CaptureResponse {
        capture_id,
        location,
        job,
    }
}
