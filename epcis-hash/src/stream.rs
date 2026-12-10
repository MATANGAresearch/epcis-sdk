//! Streaming event pre-hash and hash iterators for large XML and NDJSON EPCIS payloads.
//!
//! [`XmlEventPrehashStream`] and [`NdjsonEventPrehashStream`] process one EPCIS event
//! at a time in `O(1)` memory relative to document size, making them suitable for
//! constrained `IoT` gateways and multi-gigabyte event streams.

use crate::{
    CbvVersion, EpcisHashError, HashAlgorithm, HashOptions, canonicalize_json_event_with_options,
    compute_hash_from_prehash_with_options, extract_namespaces_from_json, register_ignore_fields,
    seed_default_namespaces,
};
#[cfg(feature = "xml")]
use crate::{
    ContextNode, canonicalize_xml_event_node_with_options, is_epcis_event_name,
    strip_epcis_namespace, xml_attach_child_node, xml_build_element_node, xml_collect_namespaces,
    xml_resolve_name,
};
#[cfg(feature = "xml")]
use quick_xml::Reader;
#[cfg(feature = "xml")]
use quick_xml::events::Event;
use serde_json::Value;
#[cfg(feature = "xml")]
use std::borrow::Cow;
use std::collections::{BTreeMap, VecDeque};
use std::io::BufRead;

/// Adapter iterator converting streamed canonical pre-hash strings into `ni:///...` hash URNs.
pub struct EventHashStream<S> {
    inner: S,
    options: HashOptions,
}

impl<S> Iterator for EventHashStream<S>
where
    S: Iterator<Item = Result<String, EpcisHashError>>,
{
    type Item = Result<String, EpcisHashError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next().map(|res| {
            res.map(|prehash| compute_hash_from_prehash_with_options(&prehash, self.options))
        })
    }
}

/// Streaming canonical pre-hash iterator over newline-delimited JSON (NDJSON) EPCIS events.
///
/// Each non-empty line may be a standalone EPCIS event JSON object (with optional `@context`)
/// or an `EPCISDocument` / `EPCISQueryDocument` wrapper.
pub struct NdjsonEventPrehashStream<R: BufRead> {
    reader: R,
    line_buf: String,
    namespaces: BTreeMap<String, String>,
    cbv_version: CbvVersion,
    pending_events: VecDeque<Value>,
    pending_ns: BTreeMap<String, String>,
    done: bool,
}

impl<R: BufRead> NdjsonEventPrehashStream<R> {
    /// Creates a new streaming NDJSON pre-hash iterator with default GS1 namespaces and CBV 2.0 rules.
    #[must_use]
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            line_buf: String::new(),
            namespaces: seed_default_namespaces(),
            cbv_version: CbvVersion::Cbv2_0,
            pending_events: VecDeque::new(),
            pending_ns: BTreeMap::new(),
            done: false,
        }
    }

    /// Sets the CBV canonicalization rules version used when emitting pre-hash strings.
    #[must_use]
    pub fn with_cbv_version(mut self, version: CbvVersion) -> Self {
        self.cbv_version = version;
        self
    }

    /// Adds or overrides JSON-LD namespace prefix mappings (`prefix -> URI`) for extension elements.
    #[must_use]
    pub fn with_namespaces(mut self, namespaces: BTreeMap<String, String>) -> Self {
        for (k, v) in namespaces {
            self.namespaces.insert(k, v);
        }
        self
    }

    /// Adapts this pre-hash stream into a stream of `ni:///...` hash URNs using `algorithm`.
    #[must_use]
    pub fn hash_events(self, algorithm: HashAlgorithm) -> EventHashStream<Self> {
        let options = HashOptions::new(self.cbv_version, algorithm);
        EventHashStream {
            inner: self,
            options,
        }
    }

    /// Adapts this pre-hash stream into a stream of `ni:///...` hash URNs using full [`HashOptions`].
    #[must_use]
    pub fn hash_events_with_options(mut self, options: HashOptions) -> EventHashStream<Self> {
        self.cbv_version = options.cbv_version;
        EventHashStream {
            inner: self,
            options,
        }
    }
}

impl<R: BufRead> Iterator for NdjsonEventPrehashStream<R> {
    type Item = Result<String, EpcisHashError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(val) = self.pending_events.pop_front() {
                return Some(canonicalize_json_event_with_options(
                    &val,
                    self.cbv_version,
                    &self.pending_ns,
                ));
            }
            if self.done {
                return None;
            }
            self.line_buf.clear();
            match self.reader.read_line(&mut self.line_buf) {
                Ok(0) => {
                    self.done = true;
                    return None;
                }
                Ok(_) => {
                    let trimmed = self.line_buf.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let val: Value = match serde_json::from_str(trimmed) {
                        Ok(v) => v,
                        Err(e) => {
                            self.done = true;
                            return Some(Err(EpcisHashError::Json(e)));
                        }
                    };
                    let mut line_ns = self.namespaces.clone();
                    if let Some(ctx) = val.get("@context") {
                        extract_namespaces_from_json(ctx, &mut line_ns);
                    }
                    register_ignore_fields(&val, &mut line_ns);
                    self.pending_ns = line_ns;

                    if let Some(body) = val.get("epcisBody") {
                        if let Some(arr) = body.get("eventList").and_then(Value::as_array) {
                            for item in arr {
                                self.pending_events.push_back(item.clone());
                            }
                        } else if let Some(arr) = body
                            .get("queryResults")
                            .and_then(|q| q.get("resultsBody"))
                            .and_then(|r| r.get("eventList"))
                            .and_then(Value::as_array)
                        {
                            for item in arr {
                                self.pending_events.push_back(item.clone());
                            }
                        } else if let Some(evt) = body.get("event") {
                            self.pending_events.push_back(evt.clone());
                        }
                    } else {
                        self.pending_events.push_back(val);
                    }
                }
                Err(e) => {
                    self.done = true;
                    return Some(Err(EpcisHashError::XmlParse(format!(
                        "failed reading NDJSON stream: {e}"
                    ))));
                }
            }
        }
    }
}

/// Streaming canonical pre-hash iterator over EPCIS 2.0 XML documents (`O(1)` event memory).
#[cfg(feature = "xml")]
pub struct XmlEventPrehashStream<R: BufRead> {
    reader: Reader<R>,
    buf: Vec<u8>,
    ns_stack: Vec<BTreeMap<String, String>>,
    namespaces: BTreeMap<String, String>,
    skip_wrapper_stack: Vec<bool>,
    event_stack: Vec<ContextNode>,
    in_event_list: bool,
    in_ignore_fields: bool,
    cbv_version: CbvVersion,
    done: bool,
}

#[cfg(feature = "xml")]
impl<R: BufRead> XmlEventPrehashStream<R> {
    /// Creates a new streaming XML pre-hash iterator over any buffered reader.
    #[must_use]
    pub fn new(reader: R) -> Self {
        let mut xml_reader = Reader::from_reader(reader);
        xml_reader.config_mut().trim_text(true);
        Self {
            reader: xml_reader,
            buf: Vec::new(),
            ns_stack: Vec::new(),
            namespaces: seed_default_namespaces(),
            skip_wrapper_stack: Vec::new(),
            event_stack: Vec::new(),
            in_event_list: false,
            in_ignore_fields: false,
            cbv_version: CbvVersion::Cbv2_0,
            done: false,
        }
    }

    /// Sets the CBV canonicalization rules version used when emitting pre-hash strings.
    #[must_use]
    pub fn with_cbv_version(mut self, version: CbvVersion) -> Self {
        self.cbv_version = version;
        self
    }

    /// Adapts this pre-hash stream into a stream of `ni:///...` hash URNs using `algorithm`.
    #[must_use]
    pub fn hash_events(self, algorithm: HashAlgorithm) -> EventHashStream<Self> {
        let options = HashOptions::new(self.cbv_version, algorithm);
        EventHashStream {
            inner: self,
            options,
        }
    }

    /// Adapts this pre-hash stream into a stream of `ni:///...` hash URNs using full [`HashOptions`].
    #[must_use]
    pub fn hash_events_with_options(mut self, options: HashOptions) -> EventHashStream<Self> {
        self.cbv_version = options.cbv_version;
        EventHashStream {
            inner: self,
            options,
        }
    }
}

#[cfg(feature = "xml")]
fn is_compat_wrapper(raw_name: &str) -> bool {
    let local = raw_name.rsplit(':').next().unwrap_or(raw_name);
    local == "extension" || local == "baseExtension"
}

#[cfg(feature = "xml")]
fn collect_attrs_utf8(
    attrs: quick_xml::events::attributes::Attributes<'_>,
) -> Vec<(String, String)> {
    attrs
        .flatten()
        .map(|attr| (attr.key.as_ref().to_owned(), attr.value.as_ref().to_owned()))
        .collect()
}

#[cfg(feature = "xml")]
impl<R: BufRead> Iterator for XmlEventPrehashStream<R> {
    type Item = Result<String, EpcisHashError>;

    #[allow(clippy::too_many_lines)]
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        loop {
            self.buf.clear();
            match self.reader.read_event_into(&mut self.buf) {
                Ok(Event::Start(ref e)) => {
                    let raw_name = e.name().as_ref().to_owned();
                    let attrs = collect_attrs_utf8(e.attributes());
                    let current_ns =
                        xml_collect_namespaces(self.ns_stack.last(), &attrs, &mut self.namespaces);
                    self.ns_stack.push(current_ns);

                    if self.event_stack.is_empty() {
                        if is_compat_wrapper(&raw_name) {
                            continue;
                        }
                        let current_ns_ref = self.ns_stack.last().expect("just pushed");
                        let resolved = xml_resolve_name(&raw_name, current_ns_ref);
                        let stripped = strip_epcis_namespace(&resolved);
                        if stripped == "EventList" {
                            self.in_event_list = true;
                        } else if !self.in_event_list && stripped.ends_with("ignoreFields") {
                            self.in_ignore_fields = true;
                        } else if self.in_ignore_fields {
                            self.namespaces
                                .insert(format!("ignore:{resolved}"), "true".to_string());
                        } else if is_epcis_event_name(stripped) {
                            let node = xml_build_element_node(resolved, &attrs, current_ns_ref);
                            self.event_stack.push(node);
                            self.skip_wrapper_stack.push(false);
                        }
                    } else if is_compat_wrapper(&raw_name) {
                        self.skip_wrapper_stack.push(true);
                    } else {
                        let current_ns_ref = self.ns_stack.last().expect("just pushed");
                        let resolved = xml_resolve_name(&raw_name, current_ns_ref);
                        let node = xml_build_element_node(resolved, &attrs, current_ns_ref);
                        self.event_stack.push(node);
                        self.skip_wrapper_stack.push(false);
                    }
                }
                Ok(Event::Empty(ref e)) => {
                    let raw_name = e.name().as_ref().to_owned();
                    if is_compat_wrapper(&raw_name) {
                        continue;
                    }
                    let attrs = collect_attrs_utf8(e.attributes());
                    let current_ns =
                        xml_collect_namespaces(self.ns_stack.last(), &attrs, &mut self.namespaces);
                    let resolved = xml_resolve_name(&raw_name, &current_ns);
                    if self.event_stack.is_empty() {
                        let stripped = strip_epcis_namespace(&resolved);
                        if self.in_ignore_fields {
                            self.namespaces
                                .insert(format!("ignore:{resolved}"), "true".to_string());
                        } else if is_epcis_event_name(stripped) {
                            let node = xml_build_element_node(resolved, &attrs, &current_ns);
                            self.buf.clear();
                            return Some(canonicalize_xml_event_node_with_options(
                                node,
                                self.cbv_version,
                                &self.namespaces,
                            ));
                        }
                    } else {
                        let node = xml_build_element_node(resolved, &attrs, &current_ns);
                        if let Some(parent) = self.event_stack.last_mut() {
                            xml_attach_child_node(parent, node);
                        }
                    }
                }
                Ok(Event::Text(ref e)) => {
                    if let Some(node) = self.event_stack.last_mut() {
                        let decoded = e.as_ref();
                        let unescaped =
                            quick_xml::escape::unescape(decoded).unwrap_or(Cow::Borrowed(decoded));
                        let text = unescaped.trim().to_string();
                        if !text.is_empty() {
                            node.value = Some(text);
                        }
                    }
                }
                Ok(Event::End(ref e)) => {
                    let raw_name = e.name().as_ref().to_owned();
                    let popped_ns = self.ns_stack.pop().unwrap_or_default();

                    if self.event_stack.is_empty() {
                        if !is_compat_wrapper(&raw_name) {
                            let resolved = xml_resolve_name(&raw_name, &popped_ns);
                            let stripped = strip_epcis_namespace(&resolved);
                            if stripped == "EventList" {
                                self.in_event_list = false;
                            } else if stripped.ends_with("ignoreFields") {
                                self.in_ignore_fields = false;
                            }
                        }
                    } else {
                        let skipped = self.skip_wrapper_stack.pop().unwrap_or(false);
                        if !skipped && let Some(finished) = self.event_stack.pop() {
                            if let Some(parent) = self.event_stack.last_mut() {
                                xml_attach_child_node(parent, finished);
                            } else {
                                self.buf.clear();
                                return Some(canonicalize_xml_event_node_with_options(
                                    finished,
                                    self.cbv_version,
                                    &self.namespaces,
                                ));
                            }
                        }
                    }
                }
                Ok(Event::Eof) => {
                    self.done = true;
                    return None;
                }
                Err(e) => {
                    self.done = true;
                    return Some(Err(EpcisHashError::XmlParse(format!("{e:?}"))));
                }
                _ => {}
            }
        }
    }
}
