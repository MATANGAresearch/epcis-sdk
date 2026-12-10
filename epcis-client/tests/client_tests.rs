#![allow(missing_docs)]

use chrono::{TimeZone, Utc};
use epcis_client::{
    CaptureErrorBehaviour, CaptureJob, CaptureJobStatus, CbvFormat, ClientError, EpcFormat,
    EpcisClient, EpcisHeaders, EventQuery, HttpMethod, HttpRequest, HttpResponse, HttpTransport,
    Schedule, Subscription, SubscriptionControls,
};
use epcis_hash::{CbvVersion, HashAlgorithm, HashOptions};
use epcis_models::{
    Action, EPCISDocument, EPCISEvent, EPCISQueryBody, EPCISQueryDocument, Epc, ObjectEvent,
    QueryResults, ResultsBody,
};
use std::cell::RefCell;
use std::collections::VecDeque;

struct MockTransport {
    requests: RefCell<Vec<HttpRequest>>,
    responses: RefCell<VecDeque<Result<HttpResponse, ClientError>>>,
}

impl MockTransport {
    fn new(responses: Vec<Result<HttpResponse, ClientError>>) -> Self {
        Self {
            requests: RefCell::new(Vec::new()),
            responses: RefCell::new(responses.into()),
        }
    }

    fn captured_requests(&self) -> Vec<HttpRequest> {
        self.requests.borrow().clone()
    }
}

impl HttpTransport for MockTransport {
    fn execute(&self, request: HttpRequest) -> Result<HttpResponse, ClientError> {
        self.requests.borrow_mut().push(request);
        self.responses
            .borrow_mut()
            .pop_front()
            .expect("mock response queue exhausted")
    }
}

#[test]
fn test_capture_auto_hashes_missing_event_id_and_sends_gs1_headers() {
    let transport = MockTransport::new(vec![
        Ok(HttpResponse {
            status: 202,
            headers: vec![(
                "Location".into(),
                "https://epcis.example.com/v2/capture/cap-123".into(),
            )],
            body: Vec::new(),
        }),
        Ok(HttpResponse {
            status: 200,
            headers: Vec::new(),
            body: serde_json::to_vec(&CaptureJob {
                capture_id: "cap-123".into(),
                created_at: None,
                finished_at: None,
                running: false,
                success: true,
                capture_error_behaviour: Some("rollback".into()),
                errors: Vec::new(),
            })
            .unwrap(),
        }),
    ]);

    let headers = EpcisHeaders::default()
        .with_epc_format(EpcFormat::AlwaysGs1DigitalLink)
        .with_cbv_format(CbvFormat::AlwaysWebUri)
        .with_capture_error_behaviour(CaptureErrorBehaviour::Rollback)
        .with_extension("ex", "https://example.com/ns/");

    let client = EpcisClient::new("https://epcis.example.com/v2/", &transport)
        .unwrap()
        .with_headers(headers)
        .with_auto_hash_event_ids(true)
        .with_hash_options(HashOptions::new(
            CbvVersion::Cbv2_1,
            HashAlgorithm::Sha3_256,
        ));

    let dt = Utc.with_ymd_and_hms(2025, 1, 15, 9, 0, 0).unwrap();
    let event = ObjectEvent::new(dt, "+00:00", Action::Observe).with_epc_list(vec![
        Epc::try_from("urn:epc:id:sgtin:4012345.098765.42").unwrap(),
    ]);
    let doc = EPCISDocument::new(vec![EPCISEvent::from(event)]);

    let capture_res = client.capture_document(&doc).unwrap();
    assert_eq!(capture_res.capture_id.as_deref(), Some("cap-123"));

    let job = client.get_capture_job("cap-123").unwrap();
    assert_eq!(job.status(), CaptureJobStatus::Completed);

    let captured = transport.captured_requests();
    assert_eq!(captured.len(), 2);
    assert_eq!(captured[0].method, HttpMethod::Post);
    assert_eq!(captured[0].url, "https://epcis.example.com/v2/capture");
    assert!(
        captured[0]
            .headers
            .iter()
            .any(|(k, v)| k == "GS1-Capture-Error-Behaviour" && v == "rollback")
    );
    assert!(
        captured[0]
            .headers
            .iter()
            .any(|(k, v)| k == "GS1-EPC-Format" && v == "Always_GS1_Digital_Link")
    );

    let sent_doc: EPCISDocument =
        serde_json::from_slice(captured[0].body.as_ref().unwrap()).unwrap();
    let EPCISEvent::ObjectEvent(sent_evt) = &sent_doc.epcis_body.event_list[0] else {
        panic!("expected ObjectEvent");
    };
    let generated_id = sent_evt.event_id.as_deref().unwrap();
    assert!(generated_id.starts_with("ni:///sha3-256;"));
    assert!(generated_id.ends_with("?ver=CBV2.1"));
}

#[test]
fn test_query_encoding_and_pagination() {
    let dt = Utc.with_ymd_and_hms(2025, 2, 1, 12, 30, 0).unwrap();
    let evt = ObjectEvent::new(dt, "Z", Action::Add).with_event_id("ni:///sha-256;abc?ver=CBV2.0");
    let query_doc = EPCISQueryDocument {
        context: serde_json::json!([
            "https://ref.gs1.org/standards/epcis/2.0.0/epcis-context.jsonld"
        ]),
        id: None,
        r#type: "EPCISQueryDocument".into(),
        schema_version: "2.0".into(),
        creation_date: dt,
        epcis_body: EPCISQueryBody {
            query_results: QueryResults {
                subscription_id: None,
                query_name: "SimpleEventQuery".into(),
                results_body: ResultsBody {
                    event_list: vec![EPCISEvent::from(evt.clone())],
                },
                extensions: serde_json::Map::new(),
            },
        },
        extensions: serde_json::Map::new(),
    };

    let transport = MockTransport::new(vec![
        Ok(HttpResponse {
            status: 200,
            headers: vec![("GS1-Next-Page-Token".into(), "tok-2".into())],
            body: serde_json::to_vec(&query_doc).unwrap(),
        }),
        Ok(HttpResponse {
            status: 200,
            headers: Vec::new(),
            body: serde_json::to_vec(&EPCISEvent::from(evt)).unwrap(),
        }),
    ]);

    let client = EpcisClient::new("https://epcis.example.com/v2", &transport).unwrap();
    let q = EventQuery::new()
        .with_event_type("ObjectEvent")
        .with_eq_action(Action::Add)
        .with_match_any_epc("urn:epc:idpat:sgtin:4012345.098765.*")
        .with_per_page(50);

    let page = client.query_events_page(&q).unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.next_page_token.as_deref(), Some("tok-2"));

    let single = client
        .get_event_by_id("ni:///sha-256;abc?ver=CBV2.0")
        .unwrap();
    assert!(matches!(single, EPCISEvent::ObjectEvent(_)));

    let reqs = transport.captured_requests();
    assert!(reqs[0].url.contains("eventType=ObjectEvent"));
    assert!(reqs[0].url.contains("EQ_action=ADD"));
    assert!(reqs[0].url.contains("perPage=50"));
    assert!(
        reqs[1]
            .url
            .ends_with("/events/ni%3A%2F%2F%2Fsha-256%3Babc%3Fver%3DCBV2.0")
    );
}

#[test]
fn test_subscriptions() {
    let transport = MockTransport::new(vec![
        Ok(HttpResponse {
            status: 201,
            headers: vec![(
                "Location".into(),
                "/queries/SimpleEventQuery/subscriptions/sub-9".into(),
            )],
            body: Vec::new(),
        }),
        Ok(HttpResponse {
            status: 200,
            headers: Vec::new(),
            body: serde_json::to_vec(&vec![Subscription {
                subscription_id: "sub-9".into(),
                dest: "https://webhook.example.com/epcis".into(),
                schedule: Some(Schedule {
                    minute: Some("*/5".into()),
                    ..Schedule::default()
                }),
                trigger: None,
                initial_record_time: None,
                report_if_empty: false,
                created_at: None,
            }])
            .unwrap(),
        }),
        Ok(HttpResponse {
            status: 204,
            headers: Vec::new(),
            body: Vec::new(),
        }),
    ]);

    let client = EpcisClient::new("https://epcis.example.com/v2", &transport).unwrap();
    let sub_id = client
        .create_subscription(
            "SimpleEventQuery",
            &SubscriptionControls::new("https://webhook.example.com/epcis").with_schedule(
                Schedule {
                    minute: Some("*/5".into()),
                    ..Schedule::default()
                },
            ),
        )
        .unwrap();
    assert_eq!(sub_id, "sub-9");

    let subs = client.list_subscriptions("SimpleEventQuery").unwrap();
    assert_eq!(subs.len(), 1);
    client
        .delete_subscription("SimpleEventQuery", "sub-9")
        .unwrap();
    assert_eq!(transport.captured_requests().len(), 3);
}

#[test]
fn test_error_paths() {
    assert!(EpcisClient::new("ftp://invalid.example.com", MockTransport::new(vec![])).is_err());

    let transport = MockTransport::new(vec![Ok(HttpResponse {
        status: 400,
        headers: Vec::new(),
        body: b"bad epcis payload".to_vec(),
    })]);
    let client = EpcisClient::new("https://epcis.example.com/v2", &transport).unwrap();
    let err = client.query_events(&EventQuery::new()).unwrap_err();
    assert!(matches!(err, ClientError::HttpStatus { status: 400, .. }));
}
