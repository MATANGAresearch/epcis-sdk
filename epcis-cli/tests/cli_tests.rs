#![allow(missing_docs)]

use std::io::Write;
use std::process::Command;

#[test]
fn test_cli_translate() {
    let output = Command::new(env!("CARGO_BIN_EXE_epcis-cli"))
        .args(["--translate", "urn:epc:id:sgtin:4012345.098765.12345"])
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout.trim(),
        "https://id.gs1.org/01/04012345987652/21/12345"
    );
}

#[test]
fn test_cli_translate_dl() {
    let output = Command::new(env!("CARGO_BIN_EXE_epcis-cli"))
        .args([
            "--translate",
            "https://id.gs1.org/01/04012345987652/21/12345",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.trim(), "urn:epc:id:sgtin:4012345.098765.12345");
}

#[test]
fn test_cli_translate_element_string_and_rfid() {
    // HRI Element String -> URN
    let es_out = Command::new(env!("CARGO_BIN_EXE_epcis-cli"))
        .args(["--translate", "(01)04012345987652(21)12345"])
        .output()
        .expect("Failed to execute command");
    assert!(es_out.status.success());
    assert_eq!(
        String::from_utf8(es_out.stdout).unwrap().trim(),
        "urn:epc:id:sgtin:4012345.098765.12345"
    );

    // URN -> RFID TDS-96 hex with filter=3 -> back to URN
    let rfid_out = Command::new(env!("CARGO_BIN_EXE_epcis-cli"))
        .args([
            "--translate",
            "urn:epc:id:sgtin:4012345.098765.12345",
            "--to-rfid",
            "--filter",
            "3",
        ])
        .output()
        .expect("Failed to execute command");
    assert!(rfid_out.status.success());
    let hex = String::from_utf8(rfid_out.stdout)
        .unwrap()
        .trim()
        .to_string();
    assert_eq!(hex.len(), 24);

    let decoded_out = Command::new(env!("CARGO_BIN_EXE_epcis-cli"))
        .args(["--translate", &hex])
        .output()
        .expect("Failed to execute command");
    assert!(decoded_out.status.success());
    assert_eq!(
        String::from_utf8(decoded_out.stdout).unwrap().trim(),
        "urn:epc:id:sgtin:4012345.098765.12345"
    );

    // URN -> Element String HRI
    let to_es_out = Command::new(env!("CARGO_BIN_EXE_epcis-cli"))
        .args([
            "--translate",
            "urn:epc:id:sgtin:4012345.098765.12345",
            "--to-element-string",
        ])
        .output()
        .expect("Failed to execute command");
    assert!(to_es_out.status.success());
    assert_eq!(
        String::from_utf8(to_es_out.stdout).unwrap().trim(),
        "(01)04012345987652(21)12345"
    );
}

#[test]
fn test_cli_hash_json_with_cbv_version_and_algorithm() {
    let json_input = r#"{
      "@context": ["https://ref.gs1.org/standards/epcis/2.0.0/epcis-context.jsonld"],
      "type": "EPCISDocument",
      "schemaVersion": "2.0",
      "creationDate": "2020-03-04T11:00:30.000Z",
      "epcisBody": {
        "eventList": [
          {
            "type": "ObjectEvent",
            "eventTime": "2020-03-04T11:00:30.000Z",
            "eventTimeZoneOffset": "+00:00",
            "action": "OBSERVE",
            "epcList": ["urn:epc:id:sgtin:4012345.098765.12345"]
          }
        ]
      }
    }"#;

    let mut child = Command::new(env!("CARGO_BIN_EXE_epcis-cli"))
        .args(["-p"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn process");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(json_input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("eventType=ObjectEvent"));
    assert!(stdout.contains("action=OBSERVE"));

    // Test --cbv-version 2.1 --algorithm sha3-256
    let mut child2 = Command::new(env!("CARGO_BIN_EXE_epcis-cli"))
        .args(["--cbv-version", "2.1", "--algorithm", "sha3-256"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn process");
    child2
        .stdin
        .as_mut()
        .unwrap()
        .write_all(json_input.as_bytes())
        .unwrap();
    let out2 = child2.wait_with_output().unwrap();
    assert!(out2.status.success());
    let hash_out = String::from_utf8(out2.stdout).unwrap();
    assert!(hash_out.trim().starts_with("ni:///sha3-256;"));
    assert!(hash_out.trim().ends_with("?ver=CBV2.1"));
}

#[test]
fn test_cli_validate_command() {
    let invalid_agg = r#"{
      "@context": ["https://ref.gs1.org/standards/epcis/2.0.0/epcis-context.jsonld"],
      "type": "EPCISDocument",
      "schemaVersion": "2.0",
      "creationDate": "2020-03-04T11:00:30.000Z",
      "epcisBody": {
        "eventList": [
          {
            "type": "AggregationEvent",
            "eventTime": "2020-03-04T11:00:30.000Z",
            "eventTimeZoneOffset": "+00:00",
            "action": "ADD"
          }
        ]
      }
    }"#;

    let mut child = Command::new(env!("CARGO_BIN_EXE_epcis-cli"))
        .args(["--validate"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn process");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(invalid_agg.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("parentID"));
}

#[test]
fn test_cli_streaming_xml_file_hashing() {
    let xml_path = "../research-repos/epcis-python/tests/examples/epcisObjectEvent.xml";
    if !std::path::Path::new(xml_path).exists() {
        return;
    }
    let output = Command::new(env!("CARGO_BIN_EXE_epcis-cli"))
        .args([xml_path])
        .output()
        .expect("Failed to execute command");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.trim().starts_with("ni:///sha-256;"));
}
