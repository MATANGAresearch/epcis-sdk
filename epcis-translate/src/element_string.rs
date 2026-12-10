//! GS1 Element String (barcode HRI & raw FNC1 scanner payload) parsers and formatters.
//!
//! Supports both parenthesized human-readable interpretation (HRI) strings such as
//! `"(01)04012345987652(21)12345"` and raw FNC1 (`\x1D`-delimited) barcode scanner
//! strings (optionally prefixed with an ISO/IEC 15424 symbology identifier like `]C1`
//! or `]d2`).

use crate::{
    Cpi, Gdti, Giai, Ginc, Grai, Gsin, Gsrn, Gsrnp, Itip, Lgtin, ParseError, Pgln, Sgcn, Sgln,
    Sgtin, Sscc, Upui, is_ascii_digits, verify_check_digit,
};
#[cfg(feature = "alloc")]
use alloc::string::String;
use core::fmt;

const GS: char = '\x1D';

/// Known GS1 Application Identifiers supported by key parsing, longest first for
/// prefix-free matching in raw FNC1 scanner mode.
///
/// Value is `Some(fixed_len)` for fixed-length AIs or `None` for variable-length AIs
/// terminated by `\x1D` or end-of-string.
const FNC1_AI_TABLE: &[(&str, Option<usize>)] = &[
    ("8003", None),
    ("8004", None),
    ("8006", Some(18)),
    ("8010", None),
    ("8011", None),
    ("8017", Some(18)),
    ("8018", Some(18)),
    ("235", None),
    ("253", None),
    ("254", None),
    ("255", None),
    ("401", None),
    ("402", Some(17)),
    ("414", Some(13)),
    ("417", Some(13)),
    ("00", Some(18)),
    ("01", Some(14)),
    ("10", None),
    ("21", None),
];

/// Zero-allocation iterator over `(AI, value)` pairs in a GS1 Element String.
#[derive(Debug, Clone)]
pub struct Gs1ElementString<'a> {
    rest: &'a str,
    hri_mode: bool,
}

impl<'a> Gs1ElementString<'a> {
    /// Creates an iterator over a GS1 Element String (parenthesized HRI or FNC1-delimited).
    ///
    /// Optional ISO/IEC 15424 symbology identifiers (`]C1`, `]d2`, `]Q3`, `]e0`, `]J1`)
    /// are stripped automatically.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::MissingField`] if the input is empty after stripping
    /// any symbology identifier.
    pub fn new(input: &'a str) -> Result<Self, ParseError> {
        let trimmed = strip_symbology_id(input);
        if trimmed.is_empty() {
            return Err(ParseError::MissingField);
        }
        let hri_mode = trimmed.starts_with('(');
        Ok(Self {
            rest: trimmed,
            hri_mode,
        })
    }
}

impl<'a> Iterator for Gs1ElementString<'a> {
    type Item = Result<(&'a str, &'a str), ParseError>;

    fn next(&mut self) -> Option<Self::Item> {
        while self.rest.starts_with(GS) {
            self.rest = &self.rest[1..];
        }
        if self.rest.is_empty() {
            return None;
        }

        if self.hri_mode {
            let Some(after_open) = self.rest.strip_prefix('(') else {
                self.rest = "";
                return Some(Err(ParseError::InvalidFormat));
            };
            let Some(close_idx) = after_open.find(')') else {
                self.rest = "";
                return Some(Err(ParseError::InvalidFormat));
            };
            let ai = &after_open[..close_idx];
            if ai.is_empty() || !is_ascii_digits(ai) {
                self.rest = "";
                return Some(Err(ParseError::InvalidFormat));
            }
            let after_close = &after_open[close_idx + 1..];
            let next_delim = after_close.find(['(', GS]).unwrap_or(after_close.len());
            let value = &after_close[..next_delim];
            if value.is_empty() {
                self.rest = "";
                return Some(Err(ParseError::MissingField));
            }
            self.rest = &after_close[next_delim..];
            Some(Ok((ai, value)))
        } else {
            for &(ai, fixed_len) in FNC1_AI_TABLE {
                if let Some(after_ai) = self.rest.strip_prefix(ai) {
                    if let Some(len) = fixed_len {
                        let Some((value, tail)) = after_ai.split_at_checked(len) else {
                            self.rest = "";
                            return Some(Err(ParseError::MissingField));
                        };
                        self.rest = tail;
                        return Some(Ok((ai, value)));
                    }
                    let end = after_ai.find(GS).unwrap_or(after_ai.len());
                    let value = &after_ai[..end];
                    if value.is_empty() {
                        self.rest = "";
                        return Some(Err(ParseError::MissingField));
                    }
                    self.rest = if end < after_ai.len() {
                        &after_ai[end + 1..]
                    } else {
                        ""
                    };
                    return Some(Ok((ai, value)));
                }
            }
            self.rest = "";
            Some(Err(ParseError::InvalidFormat))
        }
    }
}

fn strip_symbology_id(input: &str) -> &str {
    for prefix in ["]C1", "]d2", "]Q3", "]e0", "]J1"] {
        if let Some(rest) = input.strip_prefix(prefix) {
            return rest;
        }
    }
    input
}

/// Decoded GS1 identifier key borrowing directly from an input string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gs1Key<'a> {
    /// Serialized Global Trade Item Number (`01` + `21`)
    Sgtin(Sgtin<'a>),
    /// Serial Shipping Container Code (`00`)
    Sscc(Sscc<'a>),
    /// Global Location Number (`414` + optional `254`)
    Sgln(Sgln<'a>),
    /// Global Returnable Asset Identifier (`8003`)
    Grai(Grai<'a>),
    /// Global Individual Asset Identifier (`8004`)
    Giai(Giai<'a>),
    /// Party Global Location Number (`417`)
    Pgln(Pgln<'a>),
    /// Global Document Type Identifier (`253`)
    Gdti(Gdti<'a>),
    /// Global Service Relation Number — Recipient (`8018`)
    Gsrn(Gsrn<'a>),
    /// Global Service Relation Number — Provider (`8017`)
    Gsrnp(Gsrnp<'a>),
    /// Serialized Global Coupon Number (`255`)
    Sgcn(Sgcn<'a>),
    /// Global Identification Number for Consignment (`401`)
    Ginc(Ginc<'a>),
    /// Global Shipment Identification Number (`402`)
    Gsin(Gsin<'a>),
    /// Individual Trade Item Piece (`8006` + `21`)
    Itip(Itip<'a>),
    /// Unit Pack Identifier (`01` + `235`)
    Upui(Upui<'a>),
    /// Component / Part Identifier (`8010` + `8011`)
    Cpi(Cpi<'a>),
    /// Lot-level GTIN (`01` + `10`)
    Lgtin(Lgtin<'a>),
}

impl Gs1Key<'_> {
    /// Writes the canonical EPC URN to any [`core::fmt::Write`] target without allocation.
    ///
    /// # Errors
    ///
    /// Returns [`core::fmt::Error`] if writing to `f` fails.
    pub fn write_urn(&self, f: &mut impl fmt::Write) -> fmt::Result {
        match self {
            Self::Sgtin(k) => k.write_urn(f),
            Self::Sscc(k) => k.write_urn(f),
            Self::Sgln(k) => k.write_urn(f),
            Self::Grai(k) => k.write_urn(f),
            Self::Giai(k) => k.write_urn(f),
            Self::Pgln(k) => k.write_urn(f),
            Self::Gdti(k) => k.write_urn(f),
            Self::Gsrn(k) => k.write_urn(f),
            Self::Gsrnp(k) => k.write_urn(f),
            Self::Sgcn(k) => k.write_urn(f),
            Self::Ginc(k) => k.write_urn(f),
            Self::Gsin(k) => k.write_urn(f),
            Self::Itip(k) => k.write_urn(f),
            Self::Upui(k) => k.write_urn(f),
            Self::Cpi(k) => k.write_urn(f),
            Self::Lgtin(k) => k.write_urn(f),
        }
    }

    /// Writes the GS1 Digital Link URL to any [`core::fmt::Write`] target without allocation.
    ///
    /// # Errors
    ///
    /// Returns [`core::fmt::Error`] if writing to `f` fails.
    pub fn write_digital_link(&self, base_url: &str, f: &mut impl fmt::Write) -> fmt::Result {
        match self {
            Self::Sgtin(k) => k.write_digital_link(base_url, f),
            Self::Sscc(k) => k.write_digital_link(base_url, f),
            Self::Sgln(k) => k.write_digital_link(base_url, f),
            Self::Grai(k) => k.write_digital_link(base_url, f),
            Self::Giai(k) => k.write_digital_link(base_url, f),
            Self::Pgln(k) => k.write_digital_link(base_url, f),
            Self::Gdti(k) => k.write_digital_link(base_url, f),
            Self::Gsrn(k) => k.write_digital_link(base_url, f),
            Self::Gsrnp(k) => k.write_digital_link(base_url, f),
            Self::Sgcn(k) => k.write_digital_link(base_url, f),
            Self::Ginc(k) => k.write_digital_link(base_url, f),
            Self::Gsin(k) => k.write_digital_link(base_url, f),
            Self::Itip(k) => k.write_digital_link(base_url, f),
            Self::Upui(k) => k.write_digital_link(base_url, f),
            Self::Cpi(k) => k.write_digital_link(base_url, f),
            Self::Lgtin(k) => k.write_digital_link(base_url, f),
        }
    }

    /// Writes the parenthesized GS1 Element String (HRI) representation without allocation.
    ///
    /// # Errors
    ///
    /// Returns [`core::fmt::Error`] if writing to `f` fails.
    pub fn write_element_string(&self, f: &mut impl fmt::Write) -> fmt::Result {
        self.write_barcode_inner(f, true)
    }

    /// Writes the raw FNC1 (`\x1D`-delimited) GS1 Element String representation without allocation.
    ///
    /// # Errors
    ///
    /// Returns [`core::fmt::Error`] if writing to `f` fails.
    pub fn write_fnc1_string(&self, f: &mut impl fmt::Write) -> fmt::Result {
        self.write_barcode_inner(f, false)
    }

    // Flat 16-variant GS1 AI dispatch table.
    #[allow(clippy::too_many_lines)]
    fn write_barcode_inner(&self, f: &mut impl fmt::Write, hri: bool) -> fmt::Result {
        let (o, c) = if hri { ("(", ")") } else { ("", "") };
        match self {
            Self::Sgtin(k) => write_gtin_pair(
                f,
                o,
                c,
                k.indicator,
                k.company_prefix,
                k.item_ref,
                "21",
                k.serial_number,
            ),
            Self::Lgtin(k) => write_gtin_pair(
                f,
                o,
                c,
                k.indicator,
                k.company_prefix,
                k.item_ref,
                "10",
                k.lot,
            ),
            Self::Upui(k) => write_gtin_pair(
                f,
                o,
                c,
                k.indicator,
                k.company_prefix,
                k.item_ref,
                "235",
                k.serial_number,
            ),
            Self::Sscc(k) => write_cd_parts(
                f,
                o,
                c,
                "00",
                &[k.extension_digit, k.company_prefix, k.serial_ref],
                "",
            ),
            Self::Sgln(k) => {
                write_cd_parts(
                    f,
                    o,
                    c,
                    "414",
                    &[k.company_prefix, k.location_reference],
                    "",
                )?;
                if k.extension == "0" {
                    Ok(())
                } else {
                    write!(f, "{o}254{c}{}", k.extension)
                }
            }
            Self::Grai(k) => write_cd_parts(
                f,
                o,
                c,
                "8003",
                &["0", k.company_prefix, k.asset_type],
                k.serial_number,
            ),
            Self::Giai(k) => write!(
                f,
                "{o}8004{c}{}{}",
                k.company_prefix, k.individual_asset_reference
            ),
            Self::Pgln(k) => write_cd_parts(f, o, c, "417", &[k.company_prefix, k.party_ref], ""),
            Self::Gdti(k) => write_cd_parts(
                f,
                o,
                c,
                "253",
                &[k.company_prefix, k.doc_type],
                k.serial_number,
            ),
            Self::Gsrn(k) => {
                write_cd_parts(f, o, c, "8018", &[k.company_prefix, k.service_ref], "")
            }
            Self::Gsrnp(k) => {
                write_cd_parts(f, o, c, "8017", &[k.company_prefix, k.service_ref], "")
            }
            Self::Sgcn(k) => write_cd_parts(
                f,
                o,
                c,
                "255",
                &[k.company_prefix, k.coupon_ref],
                k.serial_number,
            ),
            Self::Ginc(k) => write!(f, "{o}401{c}{}{}", k.company_prefix, k.consignment_ref),
            Self::Gsin(k) => write_cd_parts(f, o, c, "402", &[k.company_prefix, k.shipper_ref], ""),
            Self::Itip(k) => {
                let cd = crate::calculate_check_digit_parts(&[
                    k.indicator,
                    k.company_prefix,
                    k.item_ref,
                ]);
                write!(
                    f,
                    "{o}8006{c}{}{}{}{cd}{}{}{o}21{c}{}",
                    k.indicator, k.company_prefix, k.item_ref, k.piece, k.total, k.serial_number
                )
            }
            Self::Cpi(k) => {
                let sep = if hri { "" } else { "\x1D" };
                write!(
                    f,
                    "{o}8010{c}{}{}{sep}{o}8011{c}{}",
                    k.company_prefix, k.part_ref, k.serial_number
                )
            }
        }
    }

    /// Converts the key to its canonical EPC URN string.
    #[cfg(feature = "alloc")]
    #[must_use]
    pub fn to_urn(&self) -> String {
        let mut s = String::new();
        let _ = self.write_urn(&mut s);
        s
    }

    /// Converts the key to a GS1 Digital Link URL string.
    #[cfg(feature = "alloc")]
    #[must_use]
    pub fn to_digital_link(&self, base_url: &str) -> String {
        let mut s = String::new();
        let _ = self.write_digital_link(base_url, &mut s);
        s
    }

    /// Converts the key to a parenthesized GS1 Element String (HRI).
    #[cfg(feature = "alloc")]
    #[must_use]
    pub fn to_element_string(&self) -> String {
        let mut s = String::new();
        let _ = self.write_element_string(&mut s);
        s
    }

    /// Converts the key to a raw FNC1 (`\x1D`-delimited) GS1 Element String.
    #[cfg(feature = "alloc")]
    #[must_use]
    pub fn to_fnc1_string(&self) -> String {
        let mut s = String::new();
        let _ = self.write_fnc1_string(&mut s);
        s
    }
}

impl fmt::Display for Gs1Key<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_urn(f)
    }
}

#[allow(clippy::too_many_arguments)]
fn write_gtin_pair(
    f: &mut impl fmt::Write,
    o: &str,
    c: &str,
    indicator: &str,
    company_prefix: &str,
    item_ref: &str,
    qual_ai: &str,
    qual_val: &str,
) -> fmt::Result {
    let cd = crate::calculate_check_digit_parts(&[indicator, company_prefix, item_ref]);
    write!(
        f,
        "{o}01{c}{indicator}{company_prefix}{item_ref}{cd}{o}{qual_ai}{c}{qual_val}"
    )
}

fn write_cd_parts(
    f: &mut impl fmt::Write,
    o: &str,
    c: &str,
    ai: &str,
    parts: &[&str],
    suffix: &str,
) -> fmt::Result {
    let cd = crate::calculate_check_digit_parts(parts);
    write!(f, "{o}{ai}{c}")?;
    for part in parts {
        f.write_str(part)?;
    }
    write!(f, "{cd}{suffix}")
}

/// Parses a GS1 Element String (parenthesized HRI or raw FNC1 scanner payload) into a
/// typed [`Gs1Key`] using `prefix_len` to split the GS1 Company Prefix.
///
/// # Errors
///
/// Returns [`ParseError`] if the element string is malformed, has an invalid check digit,
/// or lacks a supported EPCIS key combination.
#[allow(clippy::too_many_lines, clippy::similar_names)]
pub fn parse_element_string<'a>(
    input: &'a str,
    prefix_len: usize,
) -> Result<Gs1Key<'a>, ParseError> {
    let mut ai_00: Option<&'a str> = None;
    let mut ai_01: Option<&'a str> = None;
    let mut ai_10: Option<&'a str> = None;
    let mut ai_21: Option<&'a str> = None;
    let mut ai_235: Option<&'a str> = None;
    let mut ai_253: Option<&'a str> = None;
    let mut ai_254: Option<&'a str> = None;
    let mut ai_255: Option<&'a str> = None;
    let mut ai_401: Option<&'a str> = None;
    let mut ai_402: Option<&'a str> = None;
    let mut ai_414: Option<&'a str> = None;
    let mut ai_417: Option<&'a str> = None;
    let mut ai_8003: Option<&'a str> = None;
    let mut ai_8004: Option<&'a str> = None;
    let mut ai_8006: Option<&'a str> = None;
    let mut ai_8010: Option<&'a str> = None;
    let mut ai_8011: Option<&'a str> = None;
    let mut ai_8017: Option<&'a str> = None;
    let mut ai_8018: Option<&'a str> = None;

    for pair in Gs1ElementString::new(input)? {
        let (ai, val) = pair?;
        match ai {
            "00" => ai_00 = Some(val),
            "01" => ai_01 = Some(val),
            "10" => ai_10 = Some(val),
            "21" => ai_21 = Some(val),
            "235" => ai_235 = Some(val),
            "253" => ai_253 = Some(val),
            "254" => ai_254 = Some(val),
            "255" => ai_255 = Some(val),
            "401" => ai_401 = Some(val),
            "402" => ai_402 = Some(val),
            "414" => ai_414 = Some(val),
            "417" => ai_417 = Some(val),
            "8003" => ai_8003 = Some(val),
            "8004" => ai_8004 = Some(val),
            "8006" => ai_8006 = Some(val),
            "8010" => ai_8010 = Some(val),
            "8011" => ai_8011 = Some(val),
            "8017" => ai_8017 = Some(val),
            "8018" => ai_8018 = Some(val),
            _ => {}
        }
    }

    if let Some(gtin) = ai_01 {
        if gtin.len() != 14 || !is_ascii_digits(gtin) {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(gtin)?;
        if prefix_len >= 13 {
            return Err(ParseError::InvalidFormat);
        }
        let indicator = &gtin[0..1];
        let company_prefix = &gtin[1..=prefix_len];
        let item_ref = &gtin[1 + prefix_len..13];

        if let Some(serial_number) = ai_21 {
            return Ok(Gs1Key::Sgtin(Sgtin {
                company_prefix,
                indicator,
                item_ref,
                serial_number,
            }));
        }
        if let Some(serial_number) = ai_235 {
            return Ok(Gs1Key::Upui(Upui {
                company_prefix,
                indicator,
                item_ref,
                serial_number,
            }));
        }
        if let Some(lot) = ai_10 {
            return Ok(Gs1Key::Lgtin(Lgtin {
                company_prefix,
                indicator,
                item_ref,
                lot,
            }));
        }
        return Err(ParseError::MissingField);
    }

    if let Some(itip) = ai_8006 {
        let serial_number = ai_21.ok_or(ParseError::MissingField)?;
        if itip.len() != 18 || !is_ascii_digits(itip) {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(&itip[..14])?;
        if prefix_len >= 13 {
            return Err(ParseError::InvalidFormat);
        }
        return Ok(Gs1Key::Itip(Itip {
            indicator: &itip[0..1],
            company_prefix: &itip[1..=prefix_len],
            item_ref: &itip[1 + prefix_len..13],
            piece: &itip[14..16],
            total: &itip[16..18],
            serial_number,
        }));
    }

    if let Some(cpid) = ai_8010 {
        let serial_number = ai_8011.ok_or(ParseError::MissingField)?;
        let Some((company_prefix, part_ref)) = cpid.split_at_checked(prefix_len) else {
            return Err(ParseError::InvalidFormat);
        };
        if !is_ascii_digits(company_prefix)
            || part_ref.is_empty()
            || !is_ascii_digits(serial_number)
        {
            return Err(ParseError::InvalidFormat);
        }
        return Ok(Gs1Key::Cpi(Cpi {
            company_prefix,
            part_ref,
            serial_number,
        }));
    }

    if let Some(sscc) = ai_00 {
        if sscc.len() != 18 || !is_ascii_digits(sscc) {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(sscc)?;
        if prefix_len >= 17 {
            return Err(ParseError::InvalidFormat);
        }
        return Ok(Gs1Key::Sscc(Sscc {
            extension_digit: &sscc[0..1],
            company_prefix: &sscc[1..=prefix_len],
            serial_ref: &sscc[1 + prefix_len..17],
        }));
    }

    if let Some(gln) = ai_414 {
        if gln.len() != 13 || !is_ascii_digits(gln) {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(gln)?;
        if prefix_len >= 12 {
            return Err(ParseError::InvalidFormat);
        }
        return Ok(Gs1Key::Sgln(Sgln {
            company_prefix: &gln[0..prefix_len],
            location_reference: &gln[prefix_len..12],
            extension: ai_254.unwrap_or("0"),
        }));
    }

    if let Some(gln) = ai_417 {
        if gln.len() != 13 || !is_ascii_digits(gln) {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(gln)?;
        if prefix_len >= 12 {
            return Err(ParseError::InvalidFormat);
        }
        return Ok(Gs1Key::Pgln(Pgln {
            company_prefix: &gln[0..prefix_len],
            party_ref: &gln[prefix_len..12],
        }));
    }

    if let Some(grai) = ai_8003 {
        let Some((grai_id, serial_number)) = grai.split_at_checked(14) else {
            return Err(ParseError::InvalidFormat);
        };
        if !is_ascii_digits(grai_id) || prefix_len >= 12 {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(grai_id)?;
        return Ok(Gs1Key::Grai(Grai {
            company_prefix: &grai_id[1..=prefix_len],
            asset_type: &grai_id[1 + prefix_len..13],
            serial_number,
        }));
    }

    if let Some(raw_giai) = ai_8004 {
        let Some((company_prefix, individual_asset_reference)) =
            raw_giai.split_at_checked(prefix_len)
        else {
            return Err(ParseError::InvalidFormat);
        };
        if !is_ascii_digits(company_prefix) || individual_asset_reference.is_empty() {
            return Err(ParseError::InvalidFormat);
        }
        return Ok(Gs1Key::Giai(Giai {
            company_prefix,
            individual_asset_reference,
        }));
    }

    if let Some(gdti) = ai_253 {
        let Some((gdti_id, serial_number)) = gdti.split_at_checked(13) else {
            return Err(ParseError::InvalidFormat);
        };
        if !is_ascii_digits(gdti_id) || prefix_len >= 12 {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(gdti_id)?;
        return Ok(Gs1Key::Gdti(Gdti {
            company_prefix: &gdti_id[0..prefix_len],
            doc_type: &gdti_id[prefix_len..12],
            serial_number,
        }));
    }

    if let Some(gsrn) = ai_8018 {
        if gsrn.len() != 18 || !is_ascii_digits(gsrn) {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(gsrn)?;
        if prefix_len >= 17 {
            return Err(ParseError::InvalidFormat);
        }
        return Ok(Gs1Key::Gsrn(Gsrn {
            company_prefix: &gsrn[0..prefix_len],
            service_ref: &gsrn[prefix_len..17],
        }));
    }

    if let Some(gsrnp) = ai_8017 {
        if gsrnp.len() != 18 || !is_ascii_digits(gsrnp) {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(gsrnp)?;
        if prefix_len >= 17 {
            return Err(ParseError::InvalidFormat);
        }
        return Ok(Gs1Key::Gsrnp(Gsrnp {
            company_prefix: &gsrnp[0..prefix_len],
            service_ref: &gsrnp[prefix_len..17],
        }));
    }

    if let Some(sgcn) = ai_255 {
        let Some((gcn_id, serial_number)) = sgcn.split_at_checked(13) else {
            return Err(ParseError::InvalidFormat);
        };
        if !is_ascii_digits(gcn_id) || !is_ascii_digits(serial_number) || prefix_len >= 12 {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(gcn_id)?;
        return Ok(Gs1Key::Sgcn(Sgcn {
            company_prefix: &gcn_id[0..prefix_len],
            coupon_ref: &gcn_id[prefix_len..12],
            serial_number,
        }));
    }

    if let Some(ginc) = ai_401 {
        let Some((company_prefix, consignment_ref)) = ginc.split_at_checked(prefix_len) else {
            return Err(ParseError::InvalidFormat);
        };
        if !is_ascii_digits(company_prefix) || consignment_ref.is_empty() {
            return Err(ParseError::InvalidFormat);
        }
        return Ok(Gs1Key::Ginc(Ginc {
            company_prefix,
            consignment_ref,
        }));
    }

    if let Some(gsin) = ai_402 {
        if gsin.len() != 17 || !is_ascii_digits(gsin) {
            return Err(ParseError::InvalidFormat);
        }
        verify_check_digit(gsin)?;
        if prefix_len >= 16 {
            return Err(ParseError::InvalidFormat);
        }
        return Ok(Gs1Key::Gsin(Gsin {
            company_prefix: &gsin[0..prefix_len],
            shipper_ref: &gsin[prefix_len..16],
        }));
    }

    Err(ParseError::InvalidFormat)
}
