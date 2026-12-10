//! C ABI shared and static library bindings for `epcis-sdk`.

#![allow(unsafe_code)]

use epcis_hash::{
    CbvVersion, HashAlgorithm, HashOptions, XmlEventPrehashStream, canonicalize_json_with_options,
    compute_hash_from_prehash_with_options,
};
use epcis_translate::{
    Cpi, Gdti, Giai, Ginc, Grai, Gsin, Gsrn, Gsrnp, Itip, Lgtin, Pgln, Sgcn, Sgln, Sgtin, Sscc,
    Tds96, Upui, parse_element_string,
};
use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char};
use std::io::BufReader;
use std::ptr;
use std::str::FromStr;

thread_local! {
    static LAST_ERROR: RefCell<Option<CString>> = const { RefCell::new(None) };
}

fn clear_last_error() {
    LAST_ERROR.with(|slot| {
        *slot.borrow_mut() = None;
    });
}

fn set_last_error(msg: impl Into<String>) {
    let sanitized = msg.into().replace('\0', "\\0");
    let cstr = CString::new(sanitized).unwrap_or_else(|_| {
        CString::new("epcis-ffi internal error").expect("static error string is valid")
    });
    LAST_ERROR.with(|slot| {
        *slot.borrow_mut() = Some(cstr);
    });
}

unsafe fn read_c_str<'a>(ptr: *const c_char, param: &str) -> Result<&'a str, String> {
    if ptr.is_null() {
        return Err(format!("null pointer passed for '{param}'"));
    }
    // SAFETY: Caller guarantees non-null pointer references a valid NUL-terminated C string.
    let cstr = unsafe { CStr::from_ptr(ptr) };
    cstr.to_str()
        .map_err(|e| format!("invalid UTF-8 in '{param}': {e}"))
}

unsafe fn read_optional_c_str<'a>(
    ptr: *const c_char,
    param: &str,
) -> Result<Option<&'a str>, String> {
    if ptr.is_null() {
        return Ok(None);
    }
    // SAFETY: Caller guarantees non-null pointer references a valid NUL-terminated C string.
    let s = unsafe { read_c_str(ptr, param)? };
    let trimmed = s.trim();
    if trimmed.is_empty() {
        Ok(None)
    } else {
        Ok(Some(trimmed))
    }
}

fn into_c_string_ptr(result: Result<String, String>) -> *mut c_char {
    match result {
        Ok(s) => match CString::new(s) {
            Ok(cstr) => {
                clear_last_error();
                cstr.into_raw()
            }
            Err(e) => {
                set_last_error(format!("output contained interior NUL byte: {e}"));
                ptr::null_mut()
            }
        },
        Err(err) => {
            set_last_error(err);
            ptr::null_mut()
        }
    }
}

fn urn_to_dl_impl(urn: &str, base_url: &str) -> Result<String, String> {
    if let Ok(k) = Sgtin::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Sscc::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Sgln::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Grai::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Giai::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Pgln::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Lgtin::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Gsrn::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Gsrnp::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Gdti::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Cpi::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Sgcn::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Ginc::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Gsin::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Itip::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    if let Ok(k) = Upui::from_urn(urn) {
        return Ok(k.to_digital_link(base_url));
    }
    Err(format!("unsupported or malformed EPC URN: '{urn}'"))
}

fn dl_to_urn_impl(dl: &str, prefix_len: usize) -> Result<String, String> {
    if let Ok(k) = Sgtin::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Sscc::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Sgln::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Grai::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Giai::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Pgln::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Lgtin::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Gsrn::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Gsrnp::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Gdti::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Cpi::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Sgcn::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Ginc::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Gsin::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Itip::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    if let Ok(k) = Upui::from_digital_link(dl, prefix_len) {
        return Ok(k.to_urn());
    }
    Err(format!(
        "unsupported, invalid check digit, or malformed Digital Link URL: '{dl}'"
    ))
}

fn parse_hash_options(cbv: Option<&str>, algo: Option<&str>) -> Result<HashOptions, String> {
    let cbv_version = match cbv {
        Some(v) => CbvVersion::from_str(v).map_err(|e| e.to_string())?,
        None => CbvVersion::Cbv2_0,
    };
    let algorithm = match algo {
        Some(a) => HashAlgorithm::from_str(a).map_err(|e| e.to_string())?,
        None => HashAlgorithm::Sha256,
    };
    Ok(HashOptions::new(cbv_version, algorithm))
}

/// Frees a string returned by any `epcis_*` function in this library.
///
/// # Safety
///
/// `ptr` must either be `NULL` or a pointer previously returned by this library
/// that has not already been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epcis_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: Caller guarantees `ptr` came from `CString::into_raw` and is freed at most once.
        unsafe {
            drop(CString::from_raw(ptr));
        }
    }
}

/// Returns a thread-local NUL-terminated error message describing the last failed call
/// on the current thread, or `NULL` if the last call succeeded.
///
/// The returned pointer must NOT be passed to [`epcis_string_free`] and remains valid
/// only until the next `epcis_*` call on the same thread.
#[unsafe(no_mangle)]
pub extern "C" fn epcis_last_error() -> *const c_char {
    LAST_ERROR.with(|slot| match *slot.borrow() {
        Some(ref cstr) => cstr.as_ptr(),
        None => ptr::null(),
    })
}

/// Translates a GS1 EPC URN into a GS1 Digital Link URL.
///
/// # Safety
///
/// `urn` and `base_url` must be non-null pointers to valid NUL-terminated UTF-8 strings.
/// Returns `NULL` on failure (check [`epcis_last_error`]); otherwise caller owns the returned
/// string and must free it with [`epcis_string_free`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epcis_urn_to_digital_link(
    urn: *const c_char,
    base_url: *const c_char,
) -> *mut c_char {
    let res = (|| {
        // SAFETY: Validated by function contract.
        let urn_str = unsafe { read_c_str(urn, "urn")? };
        // SAFETY: Validated by function contract.
        let base_str = unsafe { read_c_str(base_url, "base_url")? };
        urn_to_dl_impl(urn_str, base_str)
    })();
    into_c_string_ptr(res)
}

/// Translates a GS1 Digital Link URL into a canonical EPC URN using `prefix_len`.
///
/// # Safety
///
/// `dl` must be a non-null pointer to a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epcis_digital_link_to_urn(
    dl: *const c_char,
    prefix_len: usize,
) -> *mut c_char {
    let res = (|| {
        // SAFETY: Validated by function contract.
        let dl_str = unsafe { read_c_str(dl, "dl")? };
        dl_to_urn_impl(dl_str, prefix_len)
    })();
    into_c_string_ptr(res)
}

/// Decodes a 24-character hex-encoded GS1 TDS 96-bit UHF RFID EPC tag into an EPC URN.
///
/// # Safety
///
/// `hex` must be a non-null pointer to a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epcis_tds96_hex_to_urn(hex: *const c_char) -> *mut c_char {
    let res = (|| {
        // SAFETY: Validated by function contract.
        let hex_str = unsafe { read_c_str(hex, "hex")? };
        let tag = Tds96::from_hex(hex_str).map_err(|e| e.to_string())?;
        Ok(tag.to_urn())
    })();
    into_c_string_ptr(res)
}

/// Parses a GS1 Element String (parenthesized HRI or raw FNC1 `\x1D` scanner payload) into an EPC URN.
///
/// # Safety
///
/// `element_string` must be a non-null pointer to a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epcis_element_string_to_urn(
    element_string: *const c_char,
    prefix_len: usize,
) -> *mut c_char {
    let res = (|| {
        // SAFETY: Validated by function contract.
        let es_str = unsafe { read_c_str(element_string, "element_string")? };
        let key = parse_element_string(es_str, prefix_len).map_err(|e| e.to_string())?;
        Ok(key.to_urn())
    })();
    into_c_string_ptr(res)
}

/// Computes newline-delimited canonical `ni:///...` event hashes for an EPCIS JSON/JSON-LD payload.
///
/// Passing `NULL` or `""` for `cbv_version` defaults to `"CBV2.0"`; passing `NULL` or `""`
/// for `algorithm` defaults to `"sha-256"`.
///
/// # Safety
///
/// `json` must be a non-null NUL-terminated UTF-8 string; optional strings must be `NULL` or valid UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epcis_hash_json_events(
    json: *const c_char,
    cbv_version: *const c_char,
    algorithm: *const c_char,
) -> *mut c_char {
    let res = (|| {
        // SAFETY: Validated by function contract.
        let json_str = unsafe { read_c_str(json, "json")? };
        // SAFETY: Validated by function contract.
        let cbv = unsafe { read_optional_c_str(cbv_version, "cbv_version")? };
        // SAFETY: Validated by function contract.
        let algo = unsafe { read_optional_c_str(algorithm, "algorithm")? };
        let opts = parse_hash_options(cbv, algo)?;
        let json_val: serde_json::Value =
            serde_json::from_str(json_str).map_err(|e| e.to_string())?;
        let prehashes = canonicalize_json_with_options(&json_val, opts.cbv_version)
            .map_err(|e| e.to_string())?;
        Ok(prehashes
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| compute_hash_from_prehash_with_options(l, opts))
            .collect::<Vec<_>>()
            .join("\n"))
    })();
    into_c_string_ptr(res)
}

/// Computes newline-delimited canonical `ni:///...` event hashes for an EPCIS XML document using streaming O(1) memory.
///
/// Passing `NULL` or `""` for `cbv_version` defaults to `"CBV2.0"`; passing `NULL` or `""`
/// for `algorithm` defaults to `"sha-256"`.
///
/// # Safety
///
/// `xml` must be a non-null NUL-terminated UTF-8 string; optional strings must be `NULL` or valid UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epcis_hash_xml_events(
    xml: *const c_char,
    cbv_version: *const c_char,
    algorithm: *const c_char,
) -> *mut c_char {
    let res = (|| {
        // SAFETY: Validated by function contract.
        let xml_str = unsafe { read_c_str(xml, "xml")? };
        // SAFETY: Validated by function contract.
        let cbv = unsafe { read_optional_c_str(cbv_version, "cbv_version")? };
        // SAFETY: Validated by function contract.
        let algo = unsafe { read_optional_c_str(algorithm, "algorithm")? };
        let opts = parse_hash_options(cbv, algo)?;
        let hashes = XmlEventPrehashStream::new(BufReader::new(xml_str.as_bytes()))
            .hash_events_with_options(opts)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        Ok(hashes.join("\n"))
    })();
    into_c_string_ptr(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take_and_free(ptr: *mut c_char) -> Option<String> {
        if ptr.is_null() {
            return None;
        }
        // SAFETY: `ptr` was returned by this crate's C API.
        let s = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_string();
        // SAFETY: Freeing owned C string once.
        unsafe { epcis_string_free(ptr) };
        Some(s)
    }

    #[test]
    fn test_ffi_translations_and_hashes() {
        let urn = c"urn:epc:id:sgtin:4012345.098765.12345";
        let base = c"https://id.gs1.org";
        // SAFETY: Valid C string literals.
        let dl = take_and_free(unsafe { epcis_urn_to_digital_link(urn.as_ptr(), base.as_ptr()) })
            .unwrap();
        assert_eq!(dl, "https://id.gs1.org/01/04012345987652/21/12345");
        assert!(epcis_last_error().is_null());

        let dl_c = CString::new(dl).unwrap();
        // SAFETY: Valid C string pointer.
        let back = take_and_free(unsafe { epcis_digital_link_to_urn(dl_c.as_ptr(), 7) }).unwrap();
        assert_eq!(back, "urn:epc:id:sgtin:4012345.098765.12345");

        let tag = Tds96::encode_sgtin96(
            3,
            Sgtin::from_urn("urn:epc:id:sgtin:0614141.112345.400").unwrap(),
        )
        .unwrap();
        let hex_c = CString::new(tag.to_hex()).unwrap();
        // SAFETY: Valid C string pointer.
        let tds_urn = take_and_free(unsafe { epcis_tds96_hex_to_urn(hex_c.as_ptr()) }).unwrap();
        assert_eq!(tds_urn, "urn:epc:id:sgtin:0614141.112345.400");

        let es_c = c"(01)04012345987652(21)12345";
        // SAFETY: Valid C string literal.
        let es_urn =
            take_and_free(unsafe { epcis_element_string_to_urn(es_c.as_ptr(), 7) }).unwrap();
        assert_eq!(es_urn, "urn:epc:id:sgtin:4012345.098765.12345");

        let json_c = c"{\"type\":\"ObjectEvent\",\"eventTime\":\"2024-01-01T00:00:00Z\",\"eventTimeZoneOffset\":\"+00:00\",\"action\":\"OBSERVE\"}";
        // SAFETY: Valid C string literals / NULL optional parameters.
        let jhash = take_and_free(unsafe {
            epcis_hash_json_events(json_c.as_ptr(), ptr::null(), c"sha3-256".as_ptr())
        })
        .unwrap();
        assert!(jhash.starts_with("ni:///sha3-256;"));
        assert!(jhash.ends_with("?ver=CBV2.0"));

        let xml_c = c"<epcis:EPCISDocument xmlns:epcis=\"urn:epcglobal:epcis:xsd:2\"><EPCISBody><EventList><ObjectEvent><eventTime>2024-01-01T00:00:00Z</eventTime><eventTimeZoneOffset>+00:00</eventTimeZoneOffset><action>OBSERVE</action></ObjectEvent></EventList></EPCISBody></epcis:EPCISDocument>";
        // SAFETY: Valid C string literals.
        let xhash = take_and_free(unsafe {
            epcis_hash_xml_events(xml_c.as_ptr(), c"2.1".as_ptr(), c"sha-512".as_ptr())
        })
        .unwrap();
        assert!(xhash.starts_with("ni:///sha-512;"));
        assert!(xhash.ends_with("?ver=CBV2.1"));
    }

    #[test]
    fn test_ffi_null_and_invalid_utf8_error_handling() {
        // SAFETY: Passing NULL triggers graceful error without dereferencing.
        let out = unsafe { epcis_urn_to_digital_link(ptr::null(), c"https://id.gs1.org".as_ptr()) };
        assert!(out.is_null());
        let raw_err = epcis_last_error();
        assert!(!raw_err.is_null());
        // SAFETY: `epcis_last_error` returns NUL-terminated error on current thread.
        let msg = unsafe { CStr::from_ptr(raw_err) }.to_str().unwrap();
        assert!(msg.contains("null pointer"));

        // Freeing NULL is a safe no-op.
        // SAFETY: Explicit NULL free contract.
        unsafe { epcis_string_free(ptr::null_mut()) };

        let bad_utf8: [u8; 3] = [0xff, 0xfe, 0x00];
        // SAFETY: Valid NUL-terminated non-UTF-8 byte buffer.
        let out2 = unsafe { epcis_tds96_hex_to_urn(bad_utf8.as_ptr().cast()) };
        assert!(out2.is_null());
        let raw_err2 = epcis_last_error();
        assert!(!raw_err2.is_null());
        // SAFETY: Valid thread-local error pointer.
        let msg2 = unsafe { CStr::from_ptr(raw_err2) }.to_str().unwrap();
        assert!(msg2.contains("UTF-8"));
    }
}
