//! Skippy Foods digital-twin event generator.
//!
//! Continuously simulates production runs at the fictional Skippy Babelegi
//! peanut butter facility and captures the resulting EPCIS 2.0 events into
//! an `OpenEPCIS` repository — the Rust counterpart of the original Python
//! `skippy-simulator` deployment.

#![deny(missing_docs)]
#![deny(unsafe_code)]
#![warn(clippy::pedantic)]

use chrono::Utc;
use clap::Parser;
use epcis_simulator::skippy;
use std::time::Duration;

/// Digital twin EPCIS event generator for the Skippy Foods demo facility.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// EPCIS capture endpoint to `POST` documents to
    #[arg(
        long,
        env = "CAPTURE_URL",
        default_value = "http://openepcis-rest-api:8080/capture"
    )]
    capture_url: String,

    /// Seconds to sleep between simulation runs
    #[arg(long, env = "INTERVAL_SECS", default_value_t = 600)]
    interval_secs: u64,

    /// Run a single simulation and exit
    #[arg(long)]
    once: bool,

    /// Print the documents instead of `POST`ing them
    #[arg(long)]
    dry_run: bool,
}

fn post_payload(url: &str, name: &str, body: &str) -> bool {
    let result = ureq::post(url)
        .header("Content-Type", "application/json")
        .send(body);
    match result {
        Ok(response) => {
            let status = response.status().as_u16();
            if matches!(status, 200..=202) {
                println!("  \u{2714} Sent {name} - Success (HTTP {status})");
                true
            } else {
                println!("  \u{274c} Failed to send {name} - HTTP {status}");
                false
            }
        }
        Err(err) => {
            println!("  \u{274c} Error sending {name}: {err}");
            false
        }
    }
}

fn run_simulation(args: &Args, rng: &mut fastrand::Rng) {
    let now = Utc::now();
    let run_id = now.timestamp();
    println!(
        "\n--- Starting simulation run: {run_id} at {} ---",
        now.to_rfc3339()
    );

    let telemetry = skippy::Telemetry::sample(rng);
    for payload in skippy::build_run(now, run_id, &telemetry) {
        match serde_json::to_string(&payload.document) {
            Ok(body) => {
                if args.dry_run {
                    println!("--- {} ---\n{body}", payload.name);
                } else {
                    post_payload(&args.capture_url, payload.name, &body);
                }
            }
            Err(err) => println!("  \u{274c} Failed to serialize {}: {err}", payload.name),
        }
    }
    println!("Simulation run {run_id} complete.\n");
}

fn main() {
    let args = Args::parse();
    let mut rng = fastrand::Rng::new();
    println!("Skippy Foods Digital Twin Event Generator started.");

    loop {
        run_simulation(&args, &mut rng);
        if args.once {
            break;
        }
        println!("Sleeping for {} seconds...", args.interval_secs);
        std::thread::sleep(Duration::from_secs(args.interval_secs));
    }
}
