//! The Skippy Foods digital-twin scenario.
//!
//! One simulation run models a full production shift at the fictional
//! Skippy Babelegi peanut butter facility (GS1 company prefix `6009876`):
//! raw peanut receipt, lab inspection, roasting (CCP1), grinding, bottling
//! (CCP2), and case aggregation — plus the site's master data. Each run
//! yields seven EPCIS 2.0 documents ready for a capture interface.

use chrono::{DateTime, Duration, FixedOffset, Utc};
use epcis_models::{
    Action, AggregationEvent, BizLocation, BizStep, Disposition, EPCISDocument, EPCISEvent,
    EPCISHeader, EPCISMasterData, Epc, ObjectEvent, QuantityElement, ReadPoint, SensorElement,
    SensorMetadata, SensorReport, TransformationEvent, Vocabulary, VocabularyAttribute,
    VocabularyElement,
};
use serde_json::{Map, Value, json};

const CONTEXT_MATANGA: &str = "https://id.matangaresearch.com/epcis/voc/";
const SITE: &str = "urn:epc:id:sgln:6009876.10001.0";
const RP_RECEIVING: &str = "urn:epc:id:sgln:6009876.10001.1";
const RP_ROASTING: &str = "urn:epc:id:sgln:6009876.10001.2";
const RP_MILLING: &str = "urn:epc:id:sgln:6009876.10001.3";
const RP_FILLING: &str = "urn:epc:id:sgln:6009876.10001.4";
const RP_WAREHOUSE: &str = "urn:epc:id:sgln:6009876.10001.5";

const OPERATORS: [&str; 3] = [
    "urn:id:matangaresearch.com:staff:operator-sipho",
    "urn:id:matangaresearch.com:staff:operator-thabo",
    "urn:id:matangaresearch.com:staff:operator-lerato",
];
const TECHNICIANS: [&str; 2] = [
    "urn:id:matangaresearch.com:staff:tech-jabu",
    "urn:id:matangaresearch.com:staff:tech-nomsa",
];

/// Randomized process telemetry for one production run, sampled within
/// realistic operational ranges (mirrors the plant's historical envelopes).
#[derive(Debug, Clone)]
pub struct Telemetry {
    /// Raw peanuts received, kg (11,000–14,000)
    pub raw_quantity: f64,
    /// Intake moisture, % (4.5–5.7)
    pub moisture_pct: f64,
    /// Intake relative humidity, % (40–55)
    pub rh_intake: f64,
    /// Microbiology assay reading (8.0–13.0)
    pub microbiology_val: f64,
    /// Roasted output, kg (~3% weight loss)
    pub roasted_quantity: f64,
    /// Roaster temperature, °C (162–170)
    pub roaster_temp: f64,
    /// Roaster belt speed, m/s (0.10–0.14)
    pub roaster_speed: f64,
    /// Roaster relative humidity, % (1.5–2.3)
    pub roaster_rh: f64,
    /// Salt added, kg (~1% of roasted)
    pub salt_quantity: f64,
    /// Stabilizer oil added, kg (~2% of roasted)
    pub oil_quantity: f64,
    /// Paste output, kg (mass balance of inputs)
    pub paste_quantity: f64,
    /// Paste viscosity, Pa·s (2.6–3.2)
    pub paste_viscosity: f64,
    /// Paste particle size, µm (38–46)
    pub paste_particle_size: f64,
    /// Individual jar fill weight, kg (~0.400)
    pub jar_weight: f64,
    /// Filler nozzle temperature, °C (42–48)
    pub filler_temp: f64,
    /// Roaster operator on shift
    pub operator: &'static str,
    /// QA technician on shift
    pub technician: &'static str,
}

fn round(value: f64, decimals: i32) -> f64 {
    let factor = 10f64.powi(decimals);
    (value * factor).round() / factor
}

impl Telemetry {
    /// Samples one run's telemetry from the given RNG.
    #[must_use]
    pub fn sample(rng: &mut fastrand::Rng) -> Self {
        let raw_quantity = round(11_000.0 + rng.f64() * 3_000.0, 1);
        let roasted_quantity = round(raw_quantity * 0.97 + (rng.f64() * 40.0 - 20.0), 1);
        let salt_quantity = round(roasted_quantity * 0.01 + (rng.f64() * 2.0 - 1.0), 1);
        let oil_quantity = round(roasted_quantity * 0.02 + (rng.f64() * 4.0 - 2.0), 1);
        Self {
            raw_quantity,
            moisture_pct: round(4.5 + rng.f64() * 1.2, 2),
            rh_intake: round(40.0 + rng.f64() * 15.0, 1),
            microbiology_val: round(8.0 + rng.f64() * 5.0, 2),
            roasted_quantity,
            roaster_temp: round(162.0 + rng.f64() * 8.0, 1),
            roaster_speed: round(0.10 + rng.f64() * 0.04, 3),
            roaster_rh: round(1.5 + rng.f64() * 0.8, 2),
            salt_quantity,
            oil_quantity,
            paste_quantity: round(roasted_quantity + salt_quantity + oil_quantity, 1),
            paste_viscosity: round(2.6 + rng.f64() * 0.6, 2),
            paste_particle_size: round(38.0 + rng.f64() * 8.0, 2),
            jar_weight: round(0.400 + (rng.f64() * 0.008 - 0.003), 3),
            filler_temp: round(42.0 + rng.f64() * 6.0, 1),
            operator: OPERATORS[rng.usize(..OPERATORS.len())],
            technician: TECHNICIANS[rng.usize(..TECHNICIANS.len())],
        }
    }
}

/// One capture payload: a display name plus the document to POST.
pub struct Payload {
    /// Human-readable name used in logs.
    pub name: &'static str,
    /// The EPCIS document.
    pub document: EPCISDocument,
}

/// Builds the seven capture payloads for one simulation run.
///
/// `now` anchors the processing timeline (events span the preceding three
/// hours of plant time, South Africa, UTC+2); `run_id` disambiguates lots,
/// serials, and event IDs across runs.
///
/// # Panics
///
/// Panics only if internally constructed EPC URNs fail validation, which
/// would be a bug in the scenario constants.
#[must_use]
pub fn build_run(now: DateTime<Utc>, run_id: i64, telemetry: &Telemetry) -> Vec<Payload> {
    let tz_sa = FixedOffset::east_opt(2 * 3600).expect("valid offset");
    let base = now.with_timezone(&tz_sa);

    let t1 = base - Duration::hours(3);
    let t2 = base - Duration::hours(2) - Duration::minutes(30);
    let t3_start = base - Duration::hours(2);
    let t3 = base - Duration::hours(1) - Duration::minutes(45);
    let t4 = base - Duration::hours(1);
    let t5 = base - Duration::minutes(15);
    let t6 = base;

    let raw_lot = format!("urn:epc:class:lgtin:6009876.000001.raw-{run_id}");
    let roasted_lot = format!("urn:epc:class:lgtin:6009876.000002.rost-{run_id}");
    let salt_lot = format!("urn:epc:class:lgtin:6009876.000005.salt-{run_id}");
    let oil_lot = format!("urn:epc:class:lgtin:6009876.000006.oil-{run_id}");
    let paste_lot = format!("urn:epc:class:lgtin:6009876.000007.pste-{run_id}");
    let jars: Vec<String> = (1..=3)
        .map(|n| format!("urn:epc:id:sgtin:6009876.000002.jar{run_id}-{n}"))
        .collect();
    let case_id = format!("urn:epc:id:sgtin:6009876.000004.case{run_id}");

    vec![
        Payload {
            name: "Master Data",
            document: master_data(now),
        },
        Payload {
            name: "Event 1 - Receipt",
            document: raw_receipt(now, run_id, t1, telemetry, &raw_lot),
        },
        Payload {
            name: "Event 2 - QA Lab",
            document: qa_inspection(now, run_id, t2, telemetry, &raw_lot),
        },
        Payload {
            name: "Event 3 - Roasting",
            document: roasting(now, run_id, t3, t3_start, telemetry, &raw_lot, &roasted_lot),
        },
        Payload {
            name: "Event 4 - Grinding",
            document: grinding(
                now,
                run_id,
                t4,
                telemetry,
                &roasted_lot,
                &salt_lot,
                &oil_lot,
                &paste_lot,
            ),
        },
        Payload {
            name: "Event 5 - Bottling",
            document: bottling(now, run_id, t5, telemetry, &paste_lot, &jars),
        },
        Payload {
            name: "Event 6 - Aggregation",
            document: aggregation(now, run_id, t6, &case_id, &jars),
        },
    ]
}

/// Wraps events in an `EPCISDocument` with the matanga context prefix.
fn document(now: DateTime<Utc>, events: Vec<EPCISEvent>) -> EPCISDocument {
    let mut doc = EPCISDocument::new(events);
    doc.creation_date = now;
    doc.context = json!([
        "https://ref.gs1.org/standards/epcis/2.0.0/epcis-context.jsonld",
        { "matanga": CONTEXT_MATANGA }
    ]);
    doc
}

fn extensions(entries: &[(&str, Value)]) -> Map<String, Value> {
    entries
        .iter()
        .map(|(k, v)| ((*k).to_string(), v.clone()))
        .collect()
}

fn attribute(id: &str, value: &str) -> VocabularyAttribute {
    VocabularyAttribute {
        id: id.to_string(),
        attribute: Value::String(value.to_string()),
    }
}

fn named_element(id: &str, name: &str) -> VocabularyElement {
    VocabularyElement {
        id: id.to_string(),
        attributes: Some(vec![attribute("urn:epcglobal:cbv:mda:name", name)]),
        children: None,
    }
}

/// Site and read-point master data for the Babelegi facility.
fn master_data(now: DateTime<Utc>) -> EPCISDocument {
    let mut doc = document(now, vec![]);
    doc.epcis_header = Some(EPCISHeader {
        epcis_master_data: Some(EPCISMasterData {
            vocabulary_list: vec![
                Vocabulary {
                    r#type: "urn:epcglobal:epcis:vtype:BusinessLocation".to_string(),
                    vocabulary_element_list: vec![VocabularyElement {
                        id: SITE.to_string(),
                        attributes: Some(vec![
                            attribute("urn:epcglobal:cbv:mda:name", "Skippy Babelegi Facility"),
                            attribute(
                                "urn:epcglobal:cbv:mda:streetAddressOne",
                                "123 Babelegi Industrial Road",
                            ),
                            attribute("urn:epcglobal:cbv:mda:city", "Babelegi"),
                            attribute("urn:epcglobal:cbv:mda:countryCode", "ZA"),
                        ]),
                        children: None,
                    }],
                },
                Vocabulary {
                    r#type: "urn:epcglobal:epcis:vtype:ReadPoint".to_string(),
                    vocabulary_element_list: vec![
                        named_element(RP_RECEIVING, "Raw Materials Receiving Dock"),
                        named_element(RP_ROASTING, "Roasting Station (CCP1)"),
                        named_element(RP_MILLING, "Milling & Mixing Line"),
                        named_element(RP_FILLING, "Filling & Sealing Line (CCP2)"),
                        named_element(RP_WAREHOUSE, "Finished Goods Warehouse"),
                    ],
                },
            ],
        }),
    });
    doc
}

fn quantity(epc_class: &str, kg: f64) -> QuantityElement {
    QuantityElement {
        epc_class: epc_class.to_string(),
        quantity: Some(kg),
        uom: Some("KGM".to_string()),
    }
}

fn sensor_report(r#type: &str) -> SensorReport {
    SensorReport {
        r#type: Some(r#type.to_string()),
        exception: None,
        device_id: None,
        device_metadata: None,
        raw_data: None,
        data_processing_method: None,
        time: None,
        microorganism: None,
        chemical_substance: None,
        value: None,
        component: None,
        string_value: None,
        boolean_value: None,
        hex_binary_value: None,
        uri_value: None,
        min_value: None,
        max_value: None,
        mean_value: None,
        s_dev: None,
        perc_rank: None,
        perc_value: None,
        uom: None,
        coordinate_reference_system: None,
        extensions: Map::new(),
    }
}

fn measurement(r#type: &str, value: f64, uom: &str) -> SensorReport {
    let mut report = sensor_report(r#type);
    report.value = Some(value);
    report.uom = Some(uom.to_string());
    report
}

fn string_reading(r#type: &str, value: &str) -> SensorReport {
    let mut report = sensor_report(r#type);
    report.string_value = Some(value.to_string());
    report
}

fn sensor_element(
    time: DateTime<FixedOffset>,
    device: &str,
    window: Option<(DateTime<FixedOffset>, DateTime<FixedOffset>)>,
    reports: Vec<SensorReport>,
) -> SensorElement {
    SensorElement {
        sensor_metadata: Some(SensorMetadata {
            time: Some(time.with_timezone(&Utc)),
            start_time: window.map(|(start, _)| start.with_timezone(&Utc)),
            end_time: window.map(|(_, end)| end.with_timezone(&Utc)),
            device_id: Some(device.to_string()),
            device_metadata: None,
            raw_data: None,
            data_processing_method: None,
            biz_rules: None,
            extensions: Map::new(),
        }),
        sensor_report: Some(reports),
        extensions: Map::new(),
    }
}

fn event_id(kind: &str, run_id: i64) -> String {
    format!("https://id.matangaresearch.com/epcis/event/skippy-{kind}-{run_id}")
}

/// Event 1: raw peanut lot arrives at the receiving dock and is put on hold.
fn raw_receipt(
    now: DateTime<Utc>,
    run_id: i64,
    t: DateTime<FixedOffset>,
    telemetry: &Telemetry,
    raw_lot: &str,
) -> EPCISDocument {
    let mut event = ObjectEvent::new(t.with_timezone(&Utc), "+02:00".to_string(), Action::Add);
    event.event_id = Some(event_id("raw-receipt", run_id));
    event.biz_step = Some(BizStep::Custom("receiving".to_string()));
    event.disposition = Some(Disposition::Custom(format!("{CONTEXT_MATANGA}disp/hold")));
    event.read_point = Some(ReadPoint::from(RP_RECEIVING.to_string()));
    event.biz_location = Some(BizLocation::from(SITE.to_string()));
    event.quantity_list = Some(vec![quantity(raw_lot, telemetry.raw_quantity)]);
    event.sensor_element_list = Some(vec![sensor_element(
        t,
        "urn:epc:id:giai:6009876.scale-intake-01",
        None,
        vec![
            measurement("MassConcentration", telemetry.moisture_pct, "2U"),
            measurement("RelativeHumidity", telemetry.rh_intake, "A93"),
        ],
    )]);
    event.extensions = extensions(&[(
        "matanga:supplierGLN",
        json!("urn:epc:id:sgln:6009999.20002.0"),
    )]);
    document(now, vec![EPCISEvent::ObjectEvent(event)])
}

/// Event 2: QA lab releases the lot after microbiology screening.
fn qa_inspection(
    now: DateTime<Utc>,
    run_id: i64,
    t: DateTime<FixedOffset>,
    telemetry: &Telemetry,
    raw_lot: &str,
) -> EPCISDocument {
    let mut event = ObjectEvent::new(t.with_timezone(&Utc), "+02:00".to_string(), Action::Observe);
    event.event_id = Some(event_id("qa-inspection", run_id));
    event.biz_step = Some(BizStep::Custom("inspecting".to_string()));
    event.disposition = Some(Disposition::Custom("active".to_string()));
    event.read_point = Some(ReadPoint::from(RP_RECEIVING.to_string()));
    event.biz_location = Some(BizLocation::from(SITE.to_string()));
    event.quantity_list = Some(vec![quantity(raw_lot, telemetry.raw_quantity)]);
    let micro_type = "https://id.matangaresearch.com/sensor/type/microbiology";
    event.sensor_element_list = Some(vec![sensor_element(
        t,
        "urn:epc:id:giai:6009876.qa-lab-01",
        None,
        vec![
            string_reading(micro_type, "PASSED"),
            measurement(micro_type, telemetry.microbiology_val, "C22"),
        ],
    )]);
    event.extensions = extensions(&[
        ("matanga:qaTechnician", json!(telemetry.technician)),
        ("matanga:inspectionReleaseStatus", json!("RELEASED")),
    ]);
    document(now, vec![EPCISEvent::ObjectEvent(event)])
}

fn transformation(
    t: DateTime<FixedOffset>,
    kind: &str,
    run_id: i64,
    read_point: &str,
) -> TransformationEvent {
    let mut event = TransformationEvent::new(t.with_timezone(&Utc), "+02:00".to_string());
    event.event_id = Some(event_id(kind, run_id));
    event.read_point = Some(ReadPoint::from(read_point.to_string()));
    event.biz_location = Some(BizLocation::from(SITE.to_string()));
    event
}

/// Event 3: roasting, the first critical control point (CCP1).
fn roasting(
    now: DateTime<Utc>,
    run_id: i64,
    t: DateTime<FixedOffset>,
    t_start: DateTime<FixedOffset>,
    telemetry: &Telemetry,
    raw_lot: &str,
    roasted_lot: &str,
) -> EPCISDocument {
    let mut event = transformation(t, "roasting", run_id, RP_ROASTING);
    event.biz_step = Some(BizStep::Custom(format!(
        "{CONTEXT_MATANGA}bizstep/transforming"
    )));
    event.disposition = Some(Disposition::Custom("in_progress".to_string()));
    event.input_quantity_list = Some(vec![quantity(raw_lot, telemetry.raw_quantity)]);
    event.output_quantity_list = Some(vec![quantity(roasted_lot, telemetry.roasted_quantity)]);
    event.sensor_element_list = Some(vec![sensor_element(
        t,
        "urn:epc:id:giai:6009876.roaster-01",
        Some((t_start, t)),
        vec![
            measurement("Temperature", telemetry.roaster_temp, "CEL"),
            measurement("Speed", telemetry.roaster_speed, "MTS"),
            measurement("RelativeHumidity", telemetry.roaster_rh, "A93"),
        ],
    )]);
    event.extensions = extensions(&[("matanga:roasterOperator", json!(telemetry.operator))]);
    document(now, vec![EPCISEvent::TransformationEvent(event)])
}

/// Event 4: grinding roasted nuts with salt and stabilizer oil into paste.
#[allow(clippy::too_many_arguments)]
fn grinding(
    now: DateTime<Utc>,
    run_id: i64,
    t: DateTime<FixedOffset>,
    telemetry: &Telemetry,
    roasted_lot: &str,
    salt_lot: &str,
    oil_lot: &str,
    paste_lot: &str,
) -> EPCISDocument {
    let mut event = transformation(t, "grinding", run_id, RP_MILLING);
    event.biz_step = Some(BizStep::Custom(format!(
        "{CONTEXT_MATANGA}bizstep/transforming"
    )));
    event.disposition = Some(Disposition::Custom("in_progress".to_string()));
    event.input_quantity_list = Some(vec![
        quantity(roasted_lot, telemetry.roasted_quantity),
        quantity(salt_lot, telemetry.salt_quantity),
        quantity(oil_lot, telemetry.oil_quantity),
    ]);
    event.output_quantity_list = Some(vec![quantity(paste_lot, telemetry.paste_quantity)]);
    event.sensor_element_list = Some(vec![sensor_element(
        t,
        "urn:epc:id:giai:6009876.grinder-01",
        None,
        vec![
            measurement("DynamicViscosity", telemetry.paste_viscosity, "P52"),
            measurement("Length", telemetry.paste_particle_size, "4H"),
        ],
    )]);
    event.extensions = extensions(&[("matanga:grindingRecipe", json!("recipe:creamy-smooth"))]);
    document(now, vec![EPCISEvent::TransformationEvent(event)])
}

/// Event 5: bottling into serialized jars, the second critical control
/// point (CCP2).
fn bottling(
    now: DateTime<Utc>,
    run_id: i64,
    t: DateTime<FixedOffset>,
    telemetry: &Telemetry,
    paste_lot: &str,
    jars: &[String],
) -> EPCISDocument {
    let mut event = transformation(t, "bottling", run_id, RP_FILLING);
    event.biz_step = Some(BizStep::Custom("packing".to_string()));
    event.disposition = Some(Disposition::Custom("sellable_accessible".to_string()));
    event.input_quantity_list = Some(vec![quantity(paste_lot, telemetry.paste_quantity)]);
    event.output_e_p_c_list = Some(
        jars.iter()
            .map(|jar| Epc::try_from(jar.as_str()).expect("valid jar EPC"))
            .collect(),
    );
    event.sensor_element_list = Some(vec![sensor_element(
        t,
        "urn:epc:id:giai:6009876.filler-sealer-01",
        None,
        vec![
            measurement("Temperature", telemetry.filler_temp, "CEL"),
            measurement("Mass", telemetry.jar_weight, "KGM"),
            string_reading("Voltage", "PASSED"),
        ],
    )]);
    event.extensions = extensions(&[("matanga:packagingLine", json!("line-creamy-01"))]);
    document(now, vec![EPCISEvent::TransformationEvent(event)])
}

/// Event 6: jars are aggregated into a shipping case.
fn aggregation(
    now: DateTime<Utc>,
    run_id: i64,
    t: DateTime<FixedOffset>,
    case_id: &str,
    jars: &[String],
) -> EPCISDocument {
    let mut event = AggregationEvent::new(t.with_timezone(&Utc), "+02:00".to_string(), Action::Add);
    event.event_id = Some(event_id("case-aggregation", run_id));
    event.biz_step = Some(BizStep::Custom("packing".to_string()));
    event.disposition = Some(Disposition::Custom("sellable_accessible".to_string()));
    event.read_point = Some(ReadPoint::from(RP_FILLING.to_string()));
    event.biz_location = Some(BizLocation::from(SITE.to_string()));
    event.parent_id = Some(Epc::try_from(case_id).expect("valid case EPC"));
    event.child_e_p_cs = Some(
        jars.iter()
            .map(|jar| Epc::try_from(jar.as_str()).expect("valid jar EPC"))
            .collect(),
    );
    event.extensions = extensions(&[("matanga:sealIntegrity", json!("PASSED"))]);
    document(now, vec![EPCISEvent::AggregationEvent(event)])
}
