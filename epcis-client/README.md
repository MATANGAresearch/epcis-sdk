# epcis-client

Transport-agnostic GS1 EPCIS 2.0 Capture, Query, and Standing Subscription protocol client for Rust.

Bring your own HTTP client (`reqwest`, `ureq`, `hyper`, embedded/constrained sockets, or a mock transport in tests) by implementing the small [`HttpTransport`] trait, while `epcis-client` handles GS1 EPCIS 2.0 headers, query-string encoding, cursor pagination, capture job polling, standing subscriptions, and automatic `ni:///...` event ID hashing via [`epcis_hash`].

## Example

```rust
use epcis_client::{
    CaptureErrorBehaviour, ClientError, EpcisClient, EpcisHeaders, HttpRequest, HttpResponse,
    HttpTransport,
};
use epcis_models::{Action, EPCISDocument, EPCISEvent, ObjectEvent};
use chrono::Utc;

struct DummyTransport;

impl HttpTransport for DummyTransport {
    fn execute(&self, _req: HttpRequest) -> Result<HttpResponse, ClientError> {
        Ok(HttpResponse {
            status: 202,
            headers: vec![("Location".into(), "/capture/job-42".into())],
            body: Vec::new(),
        })
    }
}

let client = EpcisClient::new("https://epcis.example.com/v2", DummyTransport)
    .unwrap()
    .with_headers(EpcisHeaders::default().with_capture_error_behaviour(CaptureErrorBehaviour::Rollback))
    .with_auto_hash_event_ids(true);

let event = ObjectEvent::new(Utc::now(), "+00:00", Action::Observe);
let doc = EPCISDocument::new(vec![EPCISEvent::ObjectEvent(event)]);
let res = client.capture_document(&doc).unwrap();
assert_eq!(res.capture_id.as_deref(), Some("job-42"));
```
