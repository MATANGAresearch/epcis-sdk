#![allow(missing_docs)]

use chrono::{TimeZone, Utc};
use epcis_hash::compute_canonical_hash;
use epcis_models::{
    Action, BizLocation, BizStep, Disposition, EPCISDocument, EPCISEvent, Epc, ObjectEvent,
    ReadPoint, StandardBizStep, StandardDisposition,
};
use epcis_translate::{Giai, Grai, Sgln, Sgtin, Sscc};

#[test]
fn test_models_and_strum_enums() {
    let event_time = Utc.with_ymd_and_hms(2020, 3, 4, 11, 0, 30).unwrap();
    let mut event = ObjectEvent::new(event_time, "+01:00".to_string(), Action::Observe);

    // Set standard strum-backed enums
    event.biz_step = Some(BizStep::Standard(StandardBizStep::Receiving));
    event.disposition = Some(Disposition::Standard(StandardDisposition::InTransit));
    event.epc_list = Some(vec![
        Epc::try_from("urn:epc:id:sgtin:0614141.107346.2023").unwrap(),
    ]);
    event.read_point = Some(ReadPoint::from("urn:epc:id:sgln:0614141.00777.0"));
    event.biz_location = Some(BizLocation::from("urn:epc:id:sgln:0614141.00888.0"));

    let doc = EPCISDocument::new(vec![EPCISEvent::ObjectEvent(event)]);
    let json_output = serde_json::to_string(&doc).unwrap();

    // Verify correct URI string serialization
    assert!(json_output.contains("urn:epcglobal:cbv:bizstep:receiving"));
    assert!(json_output.contains("urn:epcglobal:cbv:disp:in_transit"));
}

#[test]
fn test_custom_cbv_enums() {
    let event_time = Utc.with_ymd_and_hms(2020, 3, 4, 11, 0, 30).unwrap();
    let mut event = ObjectEvent::new(event_time, "+01:00".to_string(), Action::Observe);

    // Set custom enums
    event.biz_step = Some(BizStep::Custom(
        "http://example.com/bizstep/custom_step".to_string(),
    ));
    event.disposition = Some(Disposition::Custom(
        "http://example.com/disp/custom_disp".to_string(),
    ));

    let doc = EPCISDocument::new(vec![EPCISEvent::ObjectEvent(event)]);
    let json_output = serde_json::to_string(&doc).unwrap();

    // Verify correct serialization of custom strings
    assert!(json_output.contains("http://example.com/bizstep/custom_step"));
    assert!(json_output.contains("http://example.com/disp/custom_disp"));

    // Verify deserialization back to custom variant
    let deserialized: EPCISDocument = serde_json::from_str(&json_output).unwrap();
    if let EPCISEvent::ObjectEvent(evt) = &deserialized.epcis_body.event_list[0] {
        assert_eq!(
            evt.biz_step.as_ref().unwrap().as_str(),
            "http://example.com/bizstep/custom_step"
        );
        assert_eq!(
            evt.disposition.as_ref().unwrap().as_str(),
            "http://example.com/disp/custom_disp"
        );
    } else {
        panic!("Expected ObjectEvent");
    }
}

#[test]
fn test_canonical_event_hashing() {
    let event_time = Utc.with_ymd_and_hms(2020, 3, 4, 11, 0, 30).unwrap();

    // Create first event with some field order
    let mut event1 = ObjectEvent::new(event_time, "+01:00".to_string(), Action::Observe);
    event1.epc_list = Some(vec![
        Epc::try_from("urn:epc:id:sgtin:0614141.107346.2023").unwrap(),
    ]);
    event1.biz_step = Some(BizStep::Standard(StandardBizStep::Receiving));
    event1.record_time = Some(Utc::now()); // recordTime should be excluded from hash calculation

    // Create second event with same core info but different recordTime and missing eventID
    let mut event2 = ObjectEvent::new(event_time, "+01:00".to_string(), Action::Observe);
    event2.epc_list = Some(vec![
        Epc::try_from("urn:epc:id:sgtin:0614141.107346.2023").unwrap(),
    ]);
    event2.biz_step = Some(BizStep::Standard(StandardBizStep::Receiving));
    event2.record_time = Some(Utc::now() + chrono::Duration::hours(1)); // different recordTime
    event2.event_id = Some("urn:uuid:some-random-id".to_string()); // event_id should be excluded

    let hash1 = compute_canonical_hash(&EPCISEvent::ObjectEvent(event1)).unwrap();
    let hash2 = compute_canonical_hash(&EPCISEvent::ObjectEvent(event2)).unwrap();

    assert_eq!(hash1, hash2);
    assert!(hash1.starts_with("ni:///sha-256;"));
}

#[test]
fn test_sensor_document_roundtrip_preserves_all_fields() {
    use std::fs;

    // Typed models must not silently drop standard sensor fields
    // (component, coordinateReferenceSystem, exception, ...) or
    // namespace-qualified extensions inside sensorReport.
    for file in [
        "../research-repos/epcis-python/tests/examples/epcisDocWithSensorComponent.jsonld",
        "../research-repos/epcis-python/tests/examples/CertificationInfoAndSensorReportWithCRS.jsonld",
    ] {
        let content = fs::read_to_string(file).unwrap();
        let doc: EPCISDocument = serde_json::from_str(&content)
            .unwrap_or_else(|e| panic!("failed to parse {file}: {e}"));
        let roundtrip = serde_json::to_value(&doc).unwrap();
        let original: serde_json::Value = serde_json::from_str(&content).unwrap();

        let events = original["epcisBody"]["eventList"].as_array().unwrap();
        for (i, event) in events.iter().enumerate() {
            let Some(elements) = event.get("sensorElementList").and_then(|v| v.as_array()) else {
                continue;
            };
            for (j, element) in elements.iter().enumerate() {
                let reports = element["sensorReport"].as_array().unwrap();
                for (k, report) in reports.iter().enumerate() {
                    let rt_report = &roundtrip["epcisBody"]["eventList"][i]["sensorElementList"][j]
                        ["sensorReport"][k];
                    let orig_keys: std::collections::BTreeSet<&String> =
                        report.as_object().unwrap().keys().collect();
                    let rt_keys: std::collections::BTreeSet<&String> =
                        rt_report.as_object().unwrap().keys().collect();
                    assert_eq!(
                        orig_keys, rt_keys,
                        "sensorReport keys lost in {file} event {i} element {j} report {k}"
                    );
                }
            }
        }
    }
}

#[cfg(feature = "xml")]
#[test]
fn test_native_xml_parsing_is_semantically_faithful() {
    use std::fs;
    use std::path::Path;

    // For every official EPCIS 2.0 XML document vector: parsing it into the
    // typed EPCISDocument and canonicalizing the JSON serialization must
    // yield exactly the same pre-hashes as canonicalizing the XML directly.
    // Hash equality proves the typed parse lost or altered nothing that the
    // EPCIS data model considers meaningful.
    let dir_path = "../research-repos/epcis-python/tests/examples";
    assert!(Path::new(dir_path).exists(), "examples directory not found");

    let mut num_checked = 0;
    for entry in fs::read_dir(dir_path).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("xml") {
            continue;
        }
        let file_name = path.file_name().unwrap().to_str().unwrap().to_string();
        let xml = fs::read_to_string(&path).unwrap();
        // Query documents use a different envelope than EPCISDocument.
        if xml.contains("EPCISQueryDocument") {
            continue;
        }

        let doc = EPCISDocument::from_xml(&xml)
            .unwrap_or_else(|e| panic!("from_xml failed for {file_name}: {e}"));
        let json_val = serde_json::to_value(&doc).unwrap();

        let from_typed = epcis_hash::canonicalize_json(&json_val, true)
            .unwrap_or_else(|e| panic!("canonicalize_json failed for {file_name}: {e}"));
        let from_xml_direct = epcis_hash::canonicalize_xml(&xml, true)
            .unwrap_or_else(|e| panic!("canonicalize_xml failed for {file_name}: {e}"));
        assert_eq!(
            from_typed, from_xml_direct,
            "typed-parse prehash diverges for {file_name}"
        );

        // And the same must hold after re-serializing the typed document
        // back to XML.
        let rewritten = doc
            .to_xml()
            .unwrap_or_else(|e| panic!("to_xml failed for {file_name}: {e}"));
        let from_rewritten = epcis_hash::canonicalize_xml(&rewritten, true).unwrap_or_else(|e| {
            panic!("canonicalize_xml of rewritten failed for {file_name}: {e}")
        });
        assert_eq!(
            from_rewritten, from_xml_direct,
            "re-serialized XML prehash diverges for {file_name}"
        );

        num_checked += 1;
    }
    assert!(
        num_checked >= 10,
        "expected at least 10 XML vectors, got {num_checked}"
    );
}

#[cfg(feature = "xml")]
#[test]
fn test_query_document_xml_parsing_is_semantically_faithful() {
    use epcis_models::EPCISQueryDocument;
    use std::fs;

    // Same faithfulness bar as regular documents: typed parse and typed
    // re-serialization must reproduce the exact canonical pre-hashes.
    for file in [
        "../research-repos/epcis-python/tests/examples/epcisQueryDocument.xml",
        "../research-repos/epcis-python/tests/examples/epcisXmlQueryDocHavingEventWithIgnoreFields.xml",
    ] {
        let xml = fs::read_to_string(file).unwrap();
        let doc = EPCISQueryDocument::from_xml(&xml)
            .unwrap_or_else(|e| panic!("from_xml failed for {file}: {e}"));
        assert_ne!(doc.epcis_body.query_results.results_body.event_list, []);

        let json_val = serde_json::to_value(&doc).unwrap();
        let from_typed = epcis_hash::canonicalize_json(&json_val, true).unwrap();
        let from_xml_direct = epcis_hash::canonicalize_xml(&xml, true).unwrap();
        assert_eq!(
            from_typed, from_xml_direct,
            "typed-parse diverges for {file}"
        );

        let rewritten = doc.to_xml().unwrap();
        let from_rewritten = epcis_hash::canonicalize_xml(&rewritten, true).unwrap();
        assert_eq!(
            from_rewritten, from_xml_direct,
            "re-serialized XML diverges for {file}"
        );
    }
}

#[test]
fn test_typed_transformation_event_hash_matches_spec_json() {
    use epcis_models::TransformationEvent;

    // The typed model must serialize `transformationID` (spec spelling) and
    // therefore hash identically to the equivalent spec-compliant JSON event.
    let mut event = TransformationEvent::new(
        Utc.with_ymd_and_hms(2020, 3, 4, 11, 0, 30).unwrap(),
        "+01:00".to_string(),
    );
    event.transformation_id = Some("urn:epc:id:gdti:0614141.12345.400".to_string());
    let typed_hash = compute_canonical_hash(&EPCISEvent::TransformationEvent(event)).unwrap();

    let spec_json = serde_json::json!({
        "type": "TransformationEvent",
        "eventTime": "2020-03-04T11:00:30.000Z",
        "eventTimeZoneOffset": "+01:00",
        "transformationID": "urn:epc:id:gdti:0614141.12345.400"
    });
    let prehash = epcis_hash::canonicalize_json(&spec_json, true).unwrap();
    assert!(
        prehash.contains("transformationID="),
        "transformationID missing from spec prehash: {prehash}"
    );
    let spec_hash = epcis_hash::compute_hash_from_prehash(&prehash);

    assert_eq!(typed_hash, spec_hash);
}

#[cfg(feature = "xml")]
#[test]
fn test_xml_default_namespace_hashes_like_prefixed() {
    // The same event expressed three ways must produce the same pre-hash:
    // (a) XML with a prefixed root namespace, (b) XML with a default xmlns
    // covering every element, (c) JSON.
    let prefixed_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<epcis:EPCISDocument xmlns:epcis="urn:epcglobal:epcis:xsd:2" schemaVersion="2.0" creationDate="2020-03-04T11:00:30.000+01:00">
  <EPCISBody>
    <EventList>
      <ObjectEvent>
        <eventTime>2020-03-04T11:00:30.000+01:00</eventTime>
        <eventTimeZoneOffset>+01:00</eventTimeZoneOffset>
        <epcList><epc>urn:epc:id:sgtin:0614141.107346.2023</epc></epcList>
        <action>OBSERVE</action>
        <bizTransactionList>
          <bizTransaction type="urn:epcglobal:cbv:btt:po">http://transaction.acme.com/po/12345678</bizTransaction>
        </bizTransactionList>
      </ObjectEvent>
    </EventList>
  </EPCISBody>
</epcis:EPCISDocument>"#;
    let default_ns_xml = prefixed_xml
        .replace(
            "xmlns:epcis=\"urn:epcglobal:epcis:xsd:2\"",
            "xmlns=\"urn:epcglobal:epcis:xsd:2\"",
        )
        .replace("epcis:EPCISDocument", "EPCISDocument");

    let prefixed = epcis_hash::canonicalize_xml(prefixed_xml, true).unwrap();
    let default_ns = epcis_hash::canonicalize_xml(&default_ns_xml, true).unwrap();
    assert_eq!(prefixed, default_ns);
    assert!(
        !default_ns.contains('{'),
        "EPCIS namespace leaked into prehash: {default_ns}"
    );

    let json_equiv = serde_json::json!({
        "type": "ObjectEvent",
        "eventTime": "2020-03-04T11:00:30.000+01:00",
        "eventTimeZoneOffset": "+01:00",
        "epcList": ["urn:epc:id:sgtin:0614141.107346.2023"],
        "action": "OBSERVE",
        "bizTransactionList": [
            {"type": "urn:epcglobal:cbv:btt:po", "bizTransaction": "http://transaction.acme.com/po/12345678"}
        ]
    });
    let json_prehash = epcis_hash::canonicalize_json(&json_equiv, true).unwrap();
    assert_eq!(prefixed, json_prehash);
}

#[test]
fn test_translators_sgtin() {
    // 1. URN roundtrip
    let urn = "urn:epc:id:sgtin:4012345.098765.12345";
    let sgtin = Sgtin::from_urn(urn).unwrap();
    assert_eq!(sgtin.company_prefix, "4012345");
    assert_eq!(sgtin.indicator, "0");
    assert_eq!(sgtin.item_ref, "98765");
    assert_eq!(sgtin.serial_number, "12345");
    assert_eq!(sgtin.to_urn(), urn);

    // 2. Digital Link roundtrip
    let dl = "https://id.gs1.org/01/04012345987652/21/12345";
    let sgtin_dl = Sgtin::from_digital_link(dl, 7).unwrap();
    assert_eq!(sgtin_dl.company_prefix, "4012345");
    assert_eq!(sgtin_dl.indicator, "0");
    assert_eq!(sgtin_dl.item_ref, "98765");
    assert_eq!(sgtin_dl.serial_number, "12345");
    assert_eq!(sgtin_dl.to_digital_link("https://id.gs1.org"), dl);
}

#[test]
fn test_translators_sscc() {
    // 1. URN roundtrip
    let urn = "urn:epc:id:sscc:4012345.3012345678";
    let sscc = Sscc::from_urn(urn).unwrap();
    assert_eq!(sscc.company_prefix, "4012345");
    assert_eq!(sscc.extension_digit, "3");
    assert_eq!(sscc.serial_ref, "012345678");
    assert_eq!(sscc.to_urn(), urn);

    // 2. Digital Link roundtrip
    let dl = "https://id.gs1.org/00/340123450123456784";
    let sscc_dl = Sscc::from_digital_link(dl, 7).unwrap();
    assert_eq!(sscc_dl.company_prefix, "4012345");
    assert_eq!(sscc_dl.extension_digit, "3");
    assert_eq!(sscc_dl.serial_ref, "012345678");
    assert_eq!(sscc_dl.to_digital_link("https://id.gs1.org"), dl);
}

#[test]
fn test_translators_sgln() {
    // 1. URN roundtrip
    let urn = "urn:epc:id:sgln:4012345.00001.0";
    let sgln = Sgln::from_urn(urn).unwrap();
    assert_eq!(sgln.company_prefix, "4012345");
    assert_eq!(sgln.location_reference, "00001");
    assert_eq!(sgln.extension, "0");
    assert_eq!(sgln.to_urn(), urn);

    // 2. Digital Link roundtrip — extension "0" canonically omits /254/
    let dl = "https://id.gs1.org/414/4012345000016/254/0";
    let sgln_dl = Sgln::from_digital_link(dl, 7).unwrap();
    assert_eq!(sgln_dl.company_prefix, "4012345");
    assert_eq!(sgln_dl.location_reference, "00001");
    assert_eq!(sgln_dl.extension, "0");
    let canonical_dl = "https://id.gs1.org/414/4012345000016";
    assert_eq!(sgln_dl.to_digital_link("https://id.gs1.org"), canonical_dl);

    // A plain GLN without /254/ parses with extension "0"
    let sgln_plain = Sgln::from_digital_link(canonical_dl, 7).unwrap();
    assert_eq!(sgln_plain.extension, "0");
    assert_eq!(sgln_plain.to_urn(), "urn:epc:id:sgln:4012345.00001.0");

    // Non-"0" extensions keep the /254/ qualifier
    let dl_ext = "https://id.gs1.org/414/4012345000016/254/987";
    let sgln_ext = Sgln::from_digital_link(dl_ext, 7).unwrap();
    assert_eq!(sgln_ext.to_digital_link("https://id.gs1.org"), dl_ext);
}

#[test]
fn test_translators_grai() {
    // 1. URN roundtrip
    let urn = "urn:epc:id:grai:4012345.00001.12345";
    let grai = Grai::from_urn(urn).unwrap();
    assert_eq!(grai.company_prefix, "4012345");
    assert_eq!(grai.asset_type, "00001");
    assert_eq!(grai.serial_number, "12345");
    assert_eq!(grai.to_urn(), urn);

    // 2. Digital Link roundtrip
    let dl = "https://id.gs1.org/8003/0401234500001612345";
    let grai_dl = Grai::from_digital_link(dl, 7).unwrap();
    assert_eq!(grai_dl.company_prefix, "4012345");
    assert_eq!(grai_dl.asset_type, "00001");
    assert_eq!(grai_dl.serial_number, "12345");
    assert_eq!(grai_dl.to_digital_link("https://id.gs1.org"), dl);
}

#[test]
fn test_translators_giai() {
    // 1. URN roundtrip
    let urn = "urn:epc:id:giai:4012345.12345";
    let giai = Giai::from_urn(urn).unwrap();
    assert_eq!(giai.company_prefix, "4012345");
    assert_eq!(giai.individual_asset_reference, "12345");
    assert_eq!(giai.to_urn(), urn);

    // 2. Digital Link roundtrip
    let dl = "https://id.gs1.org/8004/401234512345";
    let giai_dl = Giai::from_digital_link(dl, 7).unwrap();
    assert_eq!(giai_dl.company_prefix, "4012345");
    assert_eq!(giai_dl.individual_asset_reference, "12345");
    assert_eq!(giai_dl.to_digital_link("https://id.gs1.org"), dl);
}

#[test]
fn test_new_key_types_agree_with_hash_normaliser() {
    use epcis_translate::{Cpi, Gdti, Ginc, Gsin, Gsrn, Gsrnp, Itip, Lgtin, Pgln, Sgcn, Upui};

    // For every key type, the Digital Link produced by the typed translator
    // must match epcis-hash's canonical normalisation of the same URN, and
    // parsing the Digital Link back must reproduce the URN exactly.
    let base = "https://id.gs1.org";

    macro_rules! check {
        ($ty:ident, $urn:expr, $prefix_len:expr) => {{
            let parsed = $ty::from_urn($urn).unwrap();
            let dl = parsed.to_digital_link(base);
            assert_eq!(
                dl,
                epcis_hash::normalise_uri($urn),
                "{} DL diverges from hash normaliser",
                stringify!($ty)
            );
            let back = $ty::from_digital_link(&dl, $prefix_len).unwrap();
            assert_eq!(back.to_urn(), $urn, "{} URN roundtrip", stringify!($ty));
        }};
    }

    check!(Pgln, "urn:epc:id:pgln:4012345.00000", 7);
    check!(Gdti, "urn:epc:id:gdti:4012345.11111.987", 7);
    check!(Gsrn, "urn:epc:id:gsrn:4012345.0000098765", 7);
    check!(Gsrnp, "urn:epc:id:gsrnp:4012345.0000098765", 7);
    check!(Sgcn, "urn:epc:id:sgcn:4012345.99999.1234", 7);
    check!(Ginc, "urn:epc:id:ginc:4012345.ABC123", 7);
    check!(Gsin, "urn:epc:id:gsin:4012345.999987654", 7);
    check!(Itip, "urn:epc:id:itip:4012345.012345.01.02.987", 7);
    check!(Upui, "urn:epc:id:upui:4012345.012345.9876", 7);
    check!(Cpi, "urn:epc:id:cpi:4012345.ABC123.9999", 7);
    check!(Lgtin, "urn:epc:class:lgtin:4012345.012345.998877", 7);
}

#[test]
fn test_new_key_types_reject_invalid_input() {
    use epcis_translate::{Gdti, Gsrn, Itip, ParseError, Pgln, Upui};

    assert_eq!(
        Pgln::from_urn("urn:epc:id:pgln:40123x5.00000"),
        Err(ParseError::InvalidFormat)
    );
    assert_eq!(
        Gdti::from_urn("urn:epc:id:gdti:4012345.1é111.987"),
        Err(ParseError::InvalidFormat)
    );
    assert_eq!(
        Gsrn::from_digital_link("https://id.gs1.org/8018/40123450000098765", 7),
        Err(ParseError::InvalidFormat) // 17 digits, needs 18
    );
    assert_eq!(
        Itip::from_urn("urn:epc:id:itip:4012345.012345.1.02.987"),
        Err(ParseError::InvalidFormat) // piece must be 2 digits
    );
    assert_eq!(
        Upui::from_digital_link("https://id.gs1.org/01/04012345123456/21/9876", 7),
        Err(ParseError::InvalidFormat) // /21/ is SGTIN, not UPUI
    );
}

fn canonicalize_vector_payload(
    ext: &str,
    file_content: &str,
) -> Result<String, epcis_hash::EpcisHashError> {
    #[cfg(feature = "xml")]
    if ext == "xml" {
        return epcis_hash::canonicalize_xml(file_content, true);
    }
    let _ = ext;
    let json_val = serde_json::from_str(file_content)?;
    epcis_hash::canonicalize_json(&json_val, true)
}

#[test]
fn test_standard_vectors() {
    use std::fs;
    use std::path::Path;

    // The upstream .prehashes files for these vectors are corrupted (verified
    // byte-level: one truncated mid-token, one with garbled interleaved text),
    // so only their .hashes files are compared — which pass.
    const CORRUPT_UPSTREAM_PREHASHES: [&str; 3] = [
        "epcisDocWithAllGS1Keys.jsonld",
        "epcisDocWithCustomSchemaInContext.jsonld",
        "epcisDocWithDefaultSchemaInContext.jsonld",
    ];

    let dir_path = "../research-repos/epcis-python/tests/examples";
    assert!(
        Path::new(dir_path).exists(),
        "Cloned examples directory not found!"
    );

    let entries = fs::read_dir(dir_path).unwrap();
    let mut num_tested = 0;

    for entry in entries {
        let entry = entry.unwrap();
        let path = entry.path();
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");

        if ext == "jsonld" || ext == "json" || (cfg!(feature = "xml") && ext == "xml") {
            let file_name = path.file_name().unwrap().to_str().unwrap();
            let file_content = fs::read_to_string(&path).unwrap();

            // 1. Verify prehashes if exists
            let prehashes_path = path.with_extension("prehashes");
            if prehashes_path.exists() && !CORRUPT_UPSTREAM_PREHASHES.contains(&file_name) {
                let expected_prehashes = fs::read_to_string(&prehashes_path)
                    .unwrap()
                    .replace('\r', "");
                let expected_lines: Vec<&str> = expected_prehashes
                    .lines()
                    .filter(|s| !s.is_empty())
                    .collect();

                match canonicalize_vector_payload(ext, &file_content) {
                    Ok(prehash_str) => {
                        let actual_lines: Vec<&str> =
                            prehash_str.lines().filter(|s| !s.is_empty()).collect();
                        assert_eq!(
                            actual_lines.len(),
                            expected_lines.len(),
                            "Number of events mismatch for {file_name}"
                        );
                        for (i, (actual, expected)) in
                            actual_lines.iter().zip(expected_lines.iter()).enumerate()
                        {
                            assert_eq!(
                                actual, expected,
                                "Pre-hash mismatch for {file_name} event {i}"
                            );
                        }
                    }
                    Err(e) => {
                        panic!("Failed to canonicalize {file_name}: {e}");
                    }
                }
            }

            // 2. Verify hashes if exists
            let hashes_path = path.with_extension("hashes");
            if hashes_path.exists() {
                let expected_hashes = fs::read_to_string(&hashes_path).unwrap().replace('\r', "");
                let expected_lines: Vec<&str> =
                    expected_hashes.lines().filter(|s| !s.is_empty()).collect();

                if let Ok(prehash_str) = canonicalize_vector_payload(ext, &file_content) {
                    let actual_lines: Vec<&str> =
                        prehash_str.lines().filter(|s| !s.is_empty()).collect();
                    assert_eq!(
                        actual_lines.len(),
                        expected_lines.len(),
                        "Number of hashes mismatch for {file_name}"
                    );
                    for (i, (actual_pre, expected)) in
                        actual_lines.iter().zip(expected_lines.iter()).enumerate()
                    {
                        let actual_hash = epcis_hash::compute_hash_from_prehash(actual_pre);
                        assert_eq!(
                            actual_hash, *expected,
                            "Hash mismatch for {file_name} event {i}"
                        );
                    }
                }
            }

            num_tested += 1;
        }
    }

    println!("Successfully validated {num_tested} test vectors.");
    assert!(num_tested > 10, "Should test at least 10 vectors");
}

#[cfg(feature = "xml")]
#[test]
fn test_certification_info_and_transformation_persistent_disposition_hash_parity() {
    use epcis_models::{
        CertificationInfo, PersistentDisposition, StandardDisposition, TransformationEvent,
    };

    let event_time = Utc.with_ymd_and_hms(2023, 1, 11, 11, 0, 0).unwrap();

    // 1. ObjectEvent with single and multiple certificationInfo URIs
    let mut obj = ObjectEvent::new(event_time, "+01:00".to_string(), Action::Observe);
    obj.certification_info = Some(CertificationInfo::from(
        "https://accreditation-council.example.org/certificate/ABC12345",
    ));
    let obj_typed_hash = compute_canonical_hash(&EPCISEvent::from(obj.clone())).unwrap();
    let obj_doc = EPCISDocument::new(vec![EPCISEvent::from(obj)]);
    let obj_xml_prehash = epcis_hash::canonicalize_xml(&obj_doc.to_xml().unwrap(), true).unwrap();
    assert_eq!(
        obj_typed_hash,
        epcis_hash::compute_hash_from_prehash(&obj_xml_prehash)
    );

    let mut obj_multi = ObjectEvent::new(event_time, "+01:00".to_string(), Action::Observe);
    obj_multi.certification_info = Some(CertificationInfo::from(vec![
        "https://example.org/cert/b".to_string(),
        "https://example.org/cert/a".to_string(),
    ]));
    let multi_typed_hash = compute_canonical_hash(&EPCISEvent::from(obj_multi.clone())).unwrap();
    let multi_doc = EPCISDocument::new(vec![EPCISEvent::from(obj_multi)]);
    let multi_xml_prehash =
        epcis_hash::canonicalize_xml(&multi_doc.to_xml().unwrap(), true).unwrap();
    assert_eq!(
        multi_typed_hash,
        epcis_hash::compute_hash_from_prehash(&multi_xml_prehash)
    );

    // 2. TransformationEvent with persistentDisposition + certificationInfo
    let mut tx = TransformationEvent::new(event_time, "+01:00".to_string());
    tx.certification_info = Some(CertificationInfo::from("https://example.org/cert/tx"));
    tx.persistent_disposition = Some(PersistentDisposition {
        set: Some(vec![Disposition::from(StandardDisposition::Conformant)]),
        unset: Some(vec![Disposition::from(StandardDisposition::Unavailable)]),
    });
    let tx_typed_hash = compute_canonical_hash(&EPCISEvent::from(tx.clone())).unwrap();
    let tx_doc = EPCISDocument::new(vec![EPCISEvent::from(tx)]);
    let tx_xml_prehash = epcis_hash::canonicalize_xml(&tx_doc.to_xml().unwrap(), true).unwrap();
    assert_eq!(
        tx_typed_hash,
        epcis_hash::compute_hash_from_prehash(&tx_xml_prehash)
    );
}

#[test]
fn test_cbv_versions_and_all_hash_algorithms() {
    use epcis_hash::{
        CbvVersion, HashAlgorithm, HashOptions, canonicalize_json_with_options,
        compute_canonical_hash_with_options, compute_hash_from_prehash_with_options,
    };

    let json_val = serde_json::json!({
        "@context": ["https://ref.gs1.org/standards/epcis/2.0.0/epcis-context.jsonld", { "ex": "https://example.com/ns/" }],
        "type": "ObjectEvent",
        "eventTime": "2024-01-01T00:00:00Z",
        "eventTimeZoneOffset": "+00:00",
        "action": "OBSERVE",
        "bizTransactionList": [
            {"type": "urn:epcglobal:cbv:btt:po", "bizTransaction": "http://example.com/po/1"}
        ],
        "ex:lot": "A1"
    });

    let p12 = canonicalize_json_with_options(&json_val, CbvVersion::Cbv1_2).unwrap();
    let p20 = canonicalize_json_with_options(&json_val, CbvVersion::Cbv2_0).unwrap();
    let p21 = canonicalize_json_with_options(&json_val, CbvVersion::Cbv2_1).unwrap();

    assert!(!p12.contains("https://example.com/ns/"));
    assert!(p20.contains("{https://example.com/ns/}lot=A1"));
    assert!(p21.contains("{https://example.com/ns/}lot=A1"));
    // CBV 2.0 places user extensions after bizTransactionList residuals, whereas CBV 2.1 inlines them.
    let biz_idx_20 = p20.find("bizTransactionList").unwrap();
    let ext_idx_20 = p20.find("{https://example.com/ns/}lot").unwrap();
    let biz_idx_21 = p21.find("bizTransactionList").unwrap();
    let ext_idx_21 = p21.find("{https://example.com/ns/}lot").unwrap();
    assert!(ext_idx_20 > biz_idx_20);
    assert!(ext_idx_21 < biz_idx_21);

    let event_time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
    let evt = EPCISEvent::ObjectEvent(ObjectEvent::new(event_time, "+00:00", Action::Observe));

    for (algo, prefix, hex_len) in [
        (HashAlgorithm::Sha224, "ni:///sha-224;", 56),
        (HashAlgorithm::Sha256, "ni:///sha-256;", 64),
        (HashAlgorithm::Sha384, "ni:///sha-384;", 96),
        (HashAlgorithm::Sha512, "ni:///sha-512;", 128),
        (HashAlgorithm::Sha3_256, "ni:///sha3-256;", 64),
        (HashAlgorithm::Sha3_384, "ni:///sha3-384;", 96),
        (HashAlgorithm::Sha3_512, "ni:///sha3-512;", 128),
    ] {
        let opts = HashOptions::new(CbvVersion::Cbv2_1, algo);
        let h = compute_canonical_hash_with_options(&evt, opts).unwrap();
        assert!(h.starts_with(prefix), "expected {prefix} in {h}");
        assert!(h.ends_with("?ver=CBV2.1"), "expected CBV2.1 suffix in {h}");
        let hex_part = &h[prefix.len()..h.find('?').unwrap()];
        assert_eq!(hex_part.len(), hex_len);

        let from_pre = compute_hash_from_prehash_with_options(
            &canonicalize_json_with_options(
                &serde_json::to_value(&evt).unwrap(),
                CbvVersion::Cbv2_1,
            )
            .unwrap(),
            opts,
        );
        assert_eq!(h, from_pre);
    }
}

#[test]
fn test_ndjson_prehash_and_hash_stream() {
    use epcis_hash::{CbvVersion, HashAlgorithm, HashOptions, NdjsonEventPrehashStream};
    use std::io::BufReader;

    let line1 = serde_json::json!({
        "type": "ObjectEvent",
        "eventTime": "2024-06-01T10:00:00Z",
        "eventTimeZoneOffset": "Z",
        "epcList": ["urn:epc:id:sgtin:4012345.098765.1"],
        "action": "ADD"
    });
    let line2 = serde_json::json!({
        "type": "ObjectEvent",
        "eventTime": "2024-06-01T11:00:00Z",
        "eventTimeZoneOffset": "Z",
        "epcList": ["urn:epc:id:sgtin:4012345.098765.2"],
        "action": "OBSERVE"
    });
    let payload = format!("{line1}\n\n{line2}\n");

    let hashes: Vec<String> = NdjsonEventPrehashStream::new(BufReader::new(payload.as_bytes()))
        .hash_events_with_options(HashOptions::new(
            CbvVersion::Cbv2_0,
            HashAlgorithm::Sha3_256,
        ))
        .map(Result::unwrap)
        .collect();
    assert_eq!(hashes.len(), 2);
    assert!(hashes[0].starts_with("ni:///sha3-256;"));
    assert_ne!(hashes[0], hashes[1]);
}

#[cfg(feature = "xml")]
#[test]
fn test_xml_stream_matches_canonicalize_xml_across_all_vectors() {
    use epcis_hash::{
        HashAlgorithm, XmlEventPrehashStream, canonicalize_xml, compute_hash_from_prehash,
    };
    use std::fs::{self, File};
    use std::io::BufReader;

    let dir_path = "../research-repos/epcis-python/tests/examples";
    let mut xml_count = 0;

    for entry in fs::read_dir(dir_path).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("xml") {
            continue;
        }
        let file_name = path.file_name().unwrap().to_str().unwrap().to_string();
        let xml = fs::read_to_string(&path).unwrap();
        let batch_prehashes: Vec<String> = canonicalize_xml(&xml, true)
            .unwrap_or_else(|e| panic!("canonicalize_xml failed on {file_name}: {e}"))
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(str::to_string)
            .collect();

        let stream_prehashes: Vec<String> =
            XmlEventPrehashStream::new(BufReader::new(File::open(&path).unwrap()))
                .map(|r| {
                    r.unwrap_or_else(|e| panic!("XmlEventPrehashStream failed on {file_name}: {e}"))
                })
                .collect();

        assert_eq!(
            stream_prehashes, batch_prehashes,
            "XmlEventPrehashStream diverged from canonicalize_xml on {file_name}"
        );

        let stream_hashes: Vec<String> =
            XmlEventPrehashStream::new(BufReader::new(File::open(&path).unwrap()))
                .hash_events(HashAlgorithm::Sha256)
                .map(Result::unwrap)
                .collect();
        let batch_hashes: Vec<String> = batch_prehashes
            .iter()
            .map(|p| compute_hash_from_prehash(p))
            .collect();
        assert_eq!(
            stream_hashes, batch_hashes,
            "hash stream mismatch on {file_name}"
        );

        xml_count += 1;
    }

    assert!(xml_count >= 10, "expected >= 10 XML files, saw {xml_count}");
}
