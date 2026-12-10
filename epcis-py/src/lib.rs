use epcis_hash::{
    CbvVersion, HashAlgorithm, HashOptions, XmlEventPrehashStream, canonicalize_json_with_options,
    compute_hash_from_prehash_with_options,
};
use epcis_translate::{
    Cpi, Gdti, Giai, Ginc, Grai, Gsin, Gsrn, Gsrnp, Itip, Lgtin, Pgln, Sgcn, Sgln, Sgtin, Sscc,
    Tds96, Upui, parse_element_string,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::io::BufReader;
use std::str::FromStr;

#[pyfunction]
#[pyo3(signature = (urn, base_url="https://id.gs1.org"))]
fn urn_to_digital_link(urn: &str, base_url: &str) -> PyResult<String> {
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
    Err(PyValueError::new_err(format!(
        "unsupported or invalid EPC URN: '{urn}'"
    )))
}

#[pyfunction]
#[pyo3(signature = (dl, prefix_len=7))]
fn digital_link_to_urn(dl: &str, prefix_len: usize) -> PyResult<String> {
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
    Err(PyValueError::new_err(format!(
        "unsupported or invalid Digital Link URL: '{dl}'"
    )))
}

#[pyfunction]
fn tds96_hex_to_urn(hex: &str) -> PyResult<String> {
    let tag = Tds96::from_hex(hex).map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(tag.to_urn())
}

#[pyfunction]
#[pyo3(signature = (element_string, prefix_len=7))]
fn element_string_to_urn(element_string: &str, prefix_len: usize) -> PyResult<String> {
    let key = parse_element_string(element_string, prefix_len)
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(key.to_urn())
}

fn parse_py_options(cbv_version: &str, algorithm: &str) -> PyResult<HashOptions> {
    let ver = CbvVersion::from_str(cbv_version).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let algo =
        HashAlgorithm::from_str(algorithm).map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(HashOptions::new(ver, algo))
}

#[pyfunction]
#[pyo3(signature = (json_str, cbv_version="2.0", algorithm="sha-256"))]
fn hash_json_events(json_str: &str, cbv_version: &str, algorithm: &str) -> PyResult<Vec<String>> {
    let opts = parse_py_options(cbv_version, algorithm)?;
    let val: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let pre = canonicalize_json_with_options(&val, opts.cbv_version)
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(pre
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| compute_hash_from_prehash_with_options(l, opts))
        .collect())
}

#[pyfunction]
#[pyo3(signature = (xml_str, cbv_version="2.0", algorithm="sha-256"))]
fn hash_xml_events(xml_str: &str, cbv_version: &str, algorithm: &str) -> PyResult<Vec<String>> {
    let opts = parse_py_options(cbv_version, algorithm)?;
    XmlEventPrehashStream::new(BufReader::new(xml_str.as_bytes()))
        .hash_events_with_options(opts)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pymodule]
fn epcis_sdk(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(urn_to_digital_link, m)?)?;
    m.add_function(wrap_pyfunction!(digital_link_to_urn, m)?)?;
    m.add_function(wrap_pyfunction!(tds96_hex_to_urn, m)?)?;
    m.add_function(wrap_pyfunction!(element_string_to_urn, m)?)?;
    m.add_function(wrap_pyfunction!(hash_json_events, m)?)?;
    m.add_function(wrap_pyfunction!(hash_xml_events, m)?)?;
    Ok(())
}
