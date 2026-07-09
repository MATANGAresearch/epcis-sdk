use chrono::{TimeZone, Utc};
use epcis_simulator::skippy::{Telemetry, build_run};

fn fixed_run() -> (Vec<epcis_simulator::skippy::Payload>, Telemetry) {
    let now = Utc.with_ymd_and_hms(2026, 7, 10, 8, 0, 0).unwrap();
    let mut rng = fastrand::Rng::with_seed(42);
    let telemetry = Telemetry::sample(&mut rng);
    (build_run(now, now.timestamp(), &telemetry), telemetry)
}

#[test]
fn every_event_canonicalizes() {
    let (payloads, _) = fixed_run();
    assert_eq!(payloads.len(), 7);

    for payload in &payloads {
        let value = serde_json::to_value(&payload.document).unwrap();
        let events = value["epcisBody"]["eventList"].as_array().unwrap().len();
        if events == 0 {
            continue; // master data document carries no events
        }
        let prehash = epcis_hash::canonicalize_json(&value, true)
            .unwrap_or_else(|e| panic!("{} failed to canonicalize: {e}", payload.name));
        let hash = epcis_hash::compute_hash_from_prehash(&prehash);
        assert!(hash.starts_with("ni:///sha-256;"), "{}", payload.name);
    }
}

#[test]
fn telemetry_respects_mass_balance_and_ranges() {
    let mut rng = fastrand::Rng::with_seed(7);
    for _ in 0..1000 {
        let t = Telemetry::sample(&mut rng);
        assert!((11_000.0..=14_000.0).contains(&t.raw_quantity));
        assert!(t.roasted_quantity < t.raw_quantity, "roasting loses mass");
        assert!(
            (t.paste_quantity - (t.roasted_quantity + t.salt_quantity + t.oil_quantity)).abs()
                < 0.11,
            "paste mass balances inputs"
        );
        assert!((162.0..=170.0).contains(&t.roaster_temp));
        assert!((0.395..=0.407).contains(&t.jar_weight));
    }
}

#[test]
fn events_match_expected_shape() {
    let (payloads, telemetry) = fixed_run();

    // Master data document declares the site vocabulary
    let master = serde_json::to_value(&payloads[0].document).unwrap();
    assert_eq!(
        master["epcisHeader"]["epcisMasterData"]["vocabularyList"][0]["vocabularyElementList"][0]["id"],
        serde_json::json!("urn:epc:id:sgln:6009876.10001.0")
    );

    // Receipt event: quantity, custom extension, bare-word bizStep
    let receipt = serde_json::to_value(&payloads[1].document).unwrap();
    let event = &receipt["epcisBody"]["eventList"][0];
    assert_eq!(event["type"], serde_json::json!("ObjectEvent"));
    assert_eq!(event["bizStep"], serde_json::json!("receiving"));
    assert_eq!(event["eventTimeZoneOffset"], serde_json::json!("+02:00"));
    assert_eq!(
        event["quantityList"][0]["quantity"],
        serde_json::json!(telemetry.raw_quantity)
    );
    assert_eq!(
        event["matanga:supplierGLN"],
        serde_json::json!("urn:epc:id:sgln:6009999.20002.0")
    );

    // Bottling outputs three serialized jars; aggregation packs the same jars
    let bottling = serde_json::to_value(&payloads[5].document).unwrap();
    let jars = bottling["epcisBody"]["eventList"][0]["outputEPCList"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(jars.len(), 3);
    let aggregation = serde_json::to_value(&payloads[6].document).unwrap();
    assert_eq!(
        aggregation["epcisBody"]["eventList"][0]["childEPCs"]
            .as_array()
            .unwrap(),
        &jars
    );

    // Every custom extension key is namespace-qualified
    for payload in &payloads {
        let value = serde_json::to_value(&payload.document).unwrap();
        if let Some(events) = value["epcisBody"]["eventList"].as_array() {
            for event in events {
                let map: serde_json::Map<String, serde_json::Value> = event
                    .as_object()
                    .unwrap()
                    .iter()
                    .filter(|(k, _)| k.contains(':'))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                epcis_models::validate_extension_keys(&map).unwrap();
            }
        }
    }
}

#[test]
fn distinct_runs_produce_distinct_hashes() {
    let now = Utc.with_ymd_and_hms(2026, 7, 10, 8, 0, 0).unwrap();
    let mut rng = fastrand::Rng::with_seed(1);
    let t1 = Telemetry::sample(&mut rng);
    let t2 = Telemetry::sample(&mut rng);

    let hash = |run: i64, t: &Telemetry| {
        let doc = &build_run(now, run, t)[3].document; // roasting event
        let value = serde_json::to_value(doc).unwrap();
        epcis_hash::compute_hash_from_prehash(&epcis_hash::canonicalize_json(&value, true).unwrap())
    };

    assert_ne!(hash(1, &t1), hash(2, &t1), "run id feeds lot identifiers");
    assert_ne!(hash(1, &t1), hash(1, &t2), "telemetry feeds sensor data");
    assert_eq!(hash(1, &t1), hash(1, &t1), "generation is deterministic");
}
