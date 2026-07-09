# epcis-simulator

Digital-twin EPCIS event generator for **Skippy Foods**, a fictional peanut
butter producer — the Rust counterpart of the Python `skippy-simulator`
deployment, built on this workspace's typed [`epcis-models`](../epcis-models).
Inspired by the [OpenEPCIS test data generator](https://github.com/openepcis/epcis-testdata-generator).

Every run simulates a production shift at the Babelegi facility (GS1 company
prefix `6009876`) and captures seven EPCIS 2.0 documents:

| # | Payload | Event | Highlights |
|---|---------|-------|-----------|
| 0 | Master data | — | Site + read-point vocabulary (`EPCISHeader`) |
| 1 | Receipt | ObjectEvent (ADD) | Raw lot LGTIN, intake moisture/humidity sensors |
| 2 | QA lab | ObjectEvent (OBSERVE) | Microbiology screen, release status extension |
| 3 | Roasting (CCP1) | TransformationEvent | Raw → roasted lot, temp/speed/RH telemetry |
| 4 | Grinding | TransformationEvent | Roasted + salt + oil → paste, viscosity/particle size |
| 5 | Bottling (CCP2) | TransformationEvent | Paste → serialized jar SGTINs, fill weight |
| 6 | Aggregation | AggregationEvent | Jars packed into a case SGTIN |

Telemetry is randomized within realistic operational envelopes each run
(mass balance holds: paste = roasted + salt + oil; roasting loses ~3%).
Quantities, lots, and serials are tied to the run id (unix timestamp).

## Running

```bash
# Print one run's documents without sending
cargo run -p epcis-simulator -- --once --dry-run

# Continuous capture against a local OpenEPCIS
cargo run -p epcis-simulator -- --capture-url http://localhost:8080/capture
```

Flags map to env vars for container use: `CAPTURE_URL`, `INTERVAL_SECS`
(default 600, matching production).

## Deploying

`deploy/Dockerfile` builds a distroless image from the workspace root;
`deploy/skippy-simulator.yaml` mirrors the production Deployment (namespace
`openepcis`, same resource envelope) with the script ConfigMap replaced by
the compiled binary.

## Divergence from the Python original

Master data attributes are emitted with the `attribute` key per the EPCIS
2.0 JSON schema (the Python script used a non-standard `value` key), and
jar serials use `-` instead of `_` for GS1 serial-charset safety. All other
identifiers, ranges, and extension fields match.
