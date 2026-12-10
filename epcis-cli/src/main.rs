#![allow(missing_docs)]
#![forbid(unsafe_code)]

use clap::Parser;
use epcis_hash::{
    CbvVersion, HashAlgorithm, HashOptions, XmlEventPrehashStream, canonicalize_json_with_options,
    compute_hash_from_prehash_with_options,
};
use epcis_models::{EPCISDocument, EPCISQueryDocument};
use epcis_translate::{
    Cpi, Gdti, Giai, Ginc, Grai, Gs1Key, Gsin, Gsrn, Gsrnp, Itip, Lgtin, Pgln, Sgcn, Sgln, Sgtin,
    Sscc, Tds96, Upui, parse_element_string,
};
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::str::FromStr;

#[derive(Parser, Debug)]
#[allow(clippy::struct_excessive_bools)]
#[command(
    author = "Duma Mtungwa <duma@matangaresearch.com>",
    version,
    about = "EPCIS SDK Command Line Interface",
    long_about = "Generate canonical pre-hashes / ni:/// digests, validate EPCIS 2.0 documents, and translate GS1 EPC URNs, Digital Links, Element Strings, and 96-bit RFID TDS hex."
)]
struct Args {
    /// File path to parse (use "-" or omit to read from standard input)
    file: Option<String>,

    /// Print the canonical pre-hash string instead of the final ni:/// hash URN
    #[arg(short, long)]
    prehash: bool,

    /// Force input format: "json" or "xml"
    #[arg(short, long)]
    enforce_format: Option<String>,

    /// Translate a GS1 identifier (EPC URN, Digital Link, TDS-96 hex, or GS1 Element String)
    #[arg(short, long)]
    translate: Option<String>,

    /// Target output format: convert translated key to 24-hex GS1 TDS-96 RFID tag
    #[arg(long)]
    to_rfid: bool,

    /// 3-bit RFID filter value (0..=7) used with --to-rfid
    #[arg(long, default_value_t = 0)]
    filter: u8,

    /// Target output format: convert translated key to parenthesized GS1 Element String
    #[arg(long)]
    to_element_string: bool,

    /// Validate EPCIS 2.0 document schema and normative rules against GS1 standards
    #[arg(long)]
    validate: bool,

    /// The company prefix length to use for Digital Link and Element String parsing
    #[arg(short = 'l', long, default_value_t = 7)]
    prefix_len: usize,

    /// Use legacy CBV 1.2 rules (omits user extensions from hashing; overridden by --cbv-version)
    #[arg(long)]
    cbv_1_2: bool,

    /// Select CBV canonicalization version: "1.2", "2.0", or "2.1"
    #[arg(long)]
    cbv_version: Option<String>,

    /// Hash algorithm for ni:/// URNs (sha-224, sha-256, sha-384, sha-512, sha3-256, sha3-384, sha3-512)
    #[arg(long, default_value = "sha-256")]
    algorithm: String,

    /// The base URL to use when translating to GS1 Digital Link
    #[arg(long, default_value = "https://id.gs1.org")]
    base_url: String,
}

fn translate_urn_to_dl(key: &str, base_url: &str) -> Result<String, String> {
    if let Ok(k) = Lgtin::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Sgtin::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Sscc::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Sgln::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Grai::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Giai::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Pgln::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Gdti::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Gsrn::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Gsrnp::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Sgcn::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Ginc::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Gsin::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Itip::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Upui::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Cpi::from_urn(key) {
        return Ok(k.to_digital_link(base_url));
    }
    Err(format!("Unsupported or malformed EPC URN: '{key}'"))
}

fn translate_dl_to_urn(key: &str, prefix_len: usize) -> Result<String, String> {
    if key.contains("/01/") && key.contains("/235/") {
        return Upui::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse UPUI DL: {e}"));
    }
    if key.contains("/01/") && key.contains("/10/") {
        return Lgtin::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse LGTIN DL: {e}"));
    }
    if key.contains("/01/") {
        Sgtin::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse SGTIN DL: {e}"))
    } else if key.contains("/8006/") {
        Itip::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse ITIP DL: {e}"))
    } else if key.contains("/8010/") {
        Cpi::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse CPI DL: {e}"))
    } else if key.contains("/8017/") {
        Gsrnp::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse GSRNP DL: {e}"))
    } else if key.contains("/8018/") {
        Gsrn::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse GSRN DL: {e}"))
    } else if key.contains("/253/") {
        Gdti::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse GDTI DL: {e}"))
    } else if key.contains("/255/") {
        Sgcn::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse SGCN DL: {e}"))
    } else if key.contains("/401/") {
        Ginc::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse GINC DL: {e}"))
    } else if key.contains("/402/") {
        Gsin::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse GSIN DL: {e}"))
    } else if key.contains("/417/") {
        Pgln::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse PGLN DL: {e}"))
    } else if key.contains("/00/") {
        Sscc::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse SSCC DL: {e}"))
    } else if key.contains("/414/") {
        Sgln::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse SGLN DL: {e}"))
    } else if key.contains("/8003/") {
        Grai::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse GRAI DL: {e}"))
    } else if key.contains("/8004/") {
        Giai::from_digital_link(key, prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Failed to parse GIAI DL: {e}"))
    } else {
        Err("Could not detect GS1 Application Identifier (AI) in Digital Link path".to_string())
    }
}

fn looks_like_tds96_hex(s: &str) -> bool {
    let trimmed = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    trimmed.len() == 24 && trimmed.bytes().all(|b| b.is_ascii_hexdigit())
}

fn looks_like_element_string(s: &str) -> bool {
    s.starts_with('(')
        || s.starts_with(']')
        || s.contains('\x1D')
        || (s.len() > 14 && s.bytes().take(4).all(|b| b.is_ascii_digit()))
}

fn urn_to_element_string(urn: &str) -> Result<String, String> {
    if let Ok(k) = Sgtin::from_urn(urn) {
        return Ok(Gs1Key::Sgtin(k).to_element_string());
    }
    if let Ok(k) = Sscc::from_urn(urn) {
        return Ok(Gs1Key::Sscc(k).to_element_string());
    }
    if let Ok(k) = Sgln::from_urn(urn) {
        return Ok(Gs1Key::Sgln(k).to_element_string());
    }
    if let Ok(k) = Grai::from_urn(urn) {
        return Ok(Gs1Key::Grai(k).to_element_string());
    }
    if let Ok(k) = Giai::from_urn(urn) {
        return Ok(Gs1Key::Giai(k).to_element_string());
    }
    if let Ok(k) = Pgln::from_urn(urn) {
        return Ok(Gs1Key::Pgln(k).to_element_string());
    }
    if let Ok(k) = Lgtin::from_urn(urn) {
        return Ok(Gs1Key::Lgtin(k).to_element_string());
    }
    if let Ok(k) = Gdti::from_urn(urn) {
        return Ok(Gs1Key::Gdti(k).to_element_string());
    }
    if let Ok(k) = Gsrn::from_urn(urn) {
        return Ok(Gs1Key::Gsrn(k).to_element_string());
    }
    if let Ok(k) = Gsrnp::from_urn(urn) {
        return Ok(Gs1Key::Gsrnp(k).to_element_string());
    }
    if let Ok(k) = Sgcn::from_urn(urn) {
        return Ok(Gs1Key::Sgcn(k).to_element_string());
    }
    if let Ok(k) = Ginc::from_urn(urn) {
        return Ok(Gs1Key::Ginc(k).to_element_string());
    }
    if let Ok(k) = Gsin::from_urn(urn) {
        return Ok(Gs1Key::Gsin(k).to_element_string());
    }
    if let Ok(k) = Itip::from_urn(urn) {
        return Ok(Gs1Key::Itip(k).to_element_string());
    }
    if let Ok(k) = Upui::from_urn(urn) {
        return Ok(Gs1Key::Upui(k).to_element_string());
    }
    if let Ok(k) = Cpi::from_urn(urn) {
        return Ok(Gs1Key::Cpi(k).to_element_string());
    }
    Err(format!(
        "Unsupported URN for Element String encoding: '{urn}'"
    ))
}

fn urn_to_rfid_hex(urn: &str, filter: u8) -> Result<String, String> {
    if let Ok(k) = Sgtin::from_urn(urn) {
        return Tds96::encode_sgtin96(filter, k)
            .map(|t| t.to_hex())
            .map_err(|e| format!("Failed to encode SGTIN-96: {e}"));
    }
    if let Ok(k) = Sscc::from_urn(urn) {
        return Tds96::encode_sscc96(filter, k)
            .map(|t| t.to_hex())
            .map_err(|e| format!("Failed to encode SSCC-96: {e}"));
    }
    if let Ok(k) = Sgln::from_urn(urn) {
        return Tds96::encode_sgln96(filter, k)
            .map(|t| t.to_hex())
            .map_err(|e| format!("Failed to encode SGLN-96: {e}"));
    }
    if let Ok(k) = Grai::from_urn(urn) {
        return Tds96::encode_grai96(filter, k)
            .map(|t| t.to_hex())
            .map_err(|e| format!("Failed to encode GRAI-96: {e}"));
    }
    if let Ok(k) = Giai::from_urn(urn) {
        return Tds96::encode_giai96(filter, k)
            .map(|t| t.to_hex())
            .map_err(|e| format!("Failed to encode GIAI-96: {e}"));
    }
    Err(format!(
        "TDS 96-bit RFID encoding supports SGTIN, SSCC, SGLN, GRAI, and GIAI URNs (got '{urn}')"
    ))
}

fn handle_translation(args: &Args, key: &str) -> Result<String, String> {
    if args.to_rfid {
        let urn = if key.starts_with("urn:epc:") {
            key.to_string()
        } else if looks_like_tds96_hex(key) {
            Tds96::from_hex(key)
                .map_err(|e| format!("Invalid TDS-96 hex: {e}"))?
                .to_urn()
        } else if key.starts_with("http") || key.contains('/') {
            translate_dl_to_urn(key, args.prefix_len)?
        } else if looks_like_element_string(key) {
            parse_element_string(key, args.prefix_len)
                .map_err(|e| format!("Invalid Element String: {e}"))?
                .to_urn()
        } else {
            return Err("Unrecognized identifier format for --to-rfid".to_string());
        };
        return urn_to_rfid_hex(&urn, args.filter);
    }

    if args.to_element_string {
        let urn = if key.starts_with("urn:epc:") {
            key.to_string()
        } else if looks_like_tds96_hex(key) {
            Tds96::from_hex(key)
                .map_err(|e| format!("Invalid TDS-96 hex: {e}"))?
                .to_urn()
        } else if key.starts_with("http") || key.contains('/') {
            translate_dl_to_urn(key, args.prefix_len)?
        } else if looks_like_element_string(key) {
            parse_element_string(key, args.prefix_len)
                .map_err(|e| format!("Invalid Element String: {e}"))?
                .to_urn()
        } else {
            return Err("Unrecognized identifier format for --to-element-string".to_string());
        };
        return urn_to_element_string(&urn);
    }

    if key.starts_with("urn:epc:class:lgtin:") || key.starts_with("urn:epc:id:") {
        translate_urn_to_dl(key, &args.base_url)
    } else if looks_like_tds96_hex(key) {
        Tds96::from_hex(key)
            .map(|t| t.to_urn())
            .map_err(|e| format!("Invalid TDS-96 RFID hex: {e}"))
    } else if looks_like_element_string(key) {
        parse_element_string(key, args.prefix_len)
            .map(|k| k.to_urn())
            .map_err(|e| format!("Invalid GS1 Element String: {e}"))
    } else if key.starts_with("http") || key.contains('/') {
        translate_dl_to_urn(key, args.prefix_len)
    } else {
        Err(
            "Invalid key format. Expected EPC URN, GS1 Digital Link, 24-hex TDS-96 RFID, or GS1 Element String"
                .to_string(),
        )
    }
}

fn validate_payload(content: &str, is_xml: bool) -> Result<(), String> {
    let errs = if is_xml {
        if content.contains("EPCISQueryDocument") {
            let doc = EPCISQueryDocument::from_xml(content).map_err(|e| e.to_string())?;
            doc.validate()
        } else {
            let doc = EPCISDocument::from_xml(content).map_err(|e| e.to_string())?;
            doc.validate()
        }
    } else if content.contains("EPCISQueryDocument") {
        let doc: EPCISQueryDocument = serde_json::from_str(content).map_err(|e| e.to_string())?;
        doc.validate()
    } else {
        let doc: EPCISDocument = serde_json::from_str(content).map_err(|e| e.to_string())?;
        doc.validate()
    };

    if let Err(violations) = errs {
        let joined = violations
            .into_iter()
            .map(|v| format!("- {v}"))
            .collect::<Vec<_>>()
            .join("\n");
        return Err(joined);
    }
    Ok(())
}

fn resolve_options(args: &Args) -> Result<HashOptions, Box<dyn std::error::Error>> {
    let cbv_version = if let Some(ref v) = args.cbv_version {
        CbvVersion::from_str(v)?
    } else if args.cbv_1_2 {
        CbvVersion::Cbv1_2
    } else {
        CbvVersion::Cbv2_0
    };
    let algorithm = HashAlgorithm::from_str(&args.algorithm)?;
    Ok(HashOptions::new(cbv_version, algorithm))
}

fn stream_xml_output<R: io::BufRead>(
    reader: R,
    options: HashOptions,
    prehash: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let stream = XmlEventPrehashStream::new(reader).with_cbv_version(options.cbv_version);
    if prehash {
        let mut first = true;
        for res in stream {
            let pre = res?;
            if !first {
                println!();
            }
            print!("{pre}");
            first = false;
        }
    } else {
        for res in stream.hash_events_with_options(options) {
            println!("{}", res?);
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if let Some(ref key) = args.translate {
        match handle_translation(&args, key) {
            Ok(translated) => {
                println!("{translated}");
                return Ok(());
            }
            Err(e) => {
                eprintln!("Translation Error: {e}");
                std::process::exit(1);
            }
        }
    }

    let options = resolve_options(&args)?;

    // For non-validating XML files on disk, stream events in O(1) memory.
    if !args.validate
        && let Some(ref filepath) = args.file
        && filepath != "-"
    {
        let explicit_xml = args
            .enforce_format
            .as_deref()
            .is_some_and(|f| f.eq_ignore_ascii_case("xml"));
        let explicit_json = args
            .enforce_format
            .as_deref()
            .is_some_and(|f| f.eq_ignore_ascii_case("json"));
        let is_xml =
            explicit_xml || (!explicit_json && filepath.to_ascii_lowercase().ends_with(".xml"));
        if is_xml {
            return stream_xml_output(BufReader::new(File::open(filepath)?), options, args.prehash);
        }
    }

    let mut content = String::new();
    match args.file.as_deref() {
        Some("-") | None => {
            io::stdin().read_to_string(&mut content)?;
        }
        Some(filepath) => {
            content = fs::read_to_string(filepath)?;
        }
    }

    let trimmed = content.trim();
    if trimmed.is_empty() {
        eprintln!("Error: Input is empty.");
        std::process::exit(1);
    }

    let is_xml = if let Some(ref format) = args.enforce_format {
        format.eq_ignore_ascii_case("xml")
    } else {
        trimmed.starts_with('<')
    };

    if args.validate {
        if let Err(err) = validate_payload(&content, is_xml) {
            eprintln!("Validation Failed:\n{err}");
            std::process::exit(1);
        }
        println!("Valid EPCIS 2.0 document.");
        return Ok(());
    }

    if is_xml {
        return stream_xml_output(BufReader::new(content.as_bytes()), options, args.prehash);
    }

    let json_val = serde_json::from_str(&content)?;
    let prehashes_str = canonicalize_json_with_options(&json_val, options.cbv_version)?;
    if args.prehash {
        print!("{prehashes_str}");
    } else {
        for line in prehashes_str.lines() {
            if !line.trim().is_empty() {
                let hash = compute_hash_from_prehash_with_options(line, options);
                println!("{hash}");
            }
        }
    }

    Ok(())
}
