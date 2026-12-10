//! EPCIS 2.0 §12.2 REST Query builder with RFC 3986 percent-encoding.

use chrono::{DateTime, SecondsFormat, Utc};
use epcis_models::Action;
use std::fmt::Write as _;

/// Builder for GS1 EPCIS 2.0 `/events` query parameters (§12.2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventQuery {
    /// `eventType` filter (e.g. `ObjectEvent`, `AggregationEvent`).
    pub event_type: Vec<String>,
    /// `GE_eventTime` inclusive lower bound.
    pub ge_event_time: Option<DateTime<Utc>>,
    /// `LT_eventTime` exclusive upper bound.
    pub lt_event_time: Option<DateTime<Utc>>,
    /// `GE_recordTime` inclusive lower bound.
    pub ge_record_time: Option<DateTime<Utc>>,
    /// `LT_recordTime` exclusive upper bound.
    pub lt_record_time: Option<DateTime<Utc>>,
    /// `EQ_action` filter (`ADD`, `OBSERVE`, `DELETE`).
    pub eq_action: Vec<Action>,
    /// `EQ_bizStep` filter.
    pub eq_biz_step: Vec<String>,
    /// `EQ_disposition` filter.
    pub eq_disposition: Vec<String>,
    /// `EQ_readPoint` filter.
    pub eq_read_point: Vec<String>,
    /// `EQ_bizLocation` filter.
    pub eq_biz_location: Vec<String>,
    /// `MATCH_epc` pattern/URI list.
    pub match_epc: Vec<String>,
    /// `MATCH_anyEPC` pattern/URI list (including `parentID` and `childEPCs`).
    pub match_any_epc: Vec<String>,
    /// `MATCH_epcClass` pattern/URI list.
    pub match_epc_class: Vec<String>,
    /// `EQ_eventID` exact hash/UUID filter.
    pub eq_event_id: Vec<String>,
    /// `perPage` page size limit.
    pub per_page: Option<usize>,
    /// `nextPageToken` cursor token.
    pub next_page_token: Option<String>,
    /// Additional raw `(param, value)` EPCIS query filters (e.g. `EQ_bizTransaction_po`).
    pub custom_params: Vec<(String, String)>,
}

impl EventQuery {
    /// Creates an empty [`EventQuery`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filters by `eventType` (e.g. `"ObjectEvent"`).
    #[must_use]
    pub fn with_event_type(mut self, event_type: impl Into<String>) -> Self {
        self.event_type.push(event_type.into());
        self
    }

    /// Sets `GE_eventTime`.
    #[must_use]
    pub const fn with_ge_event_time(mut self, ts: DateTime<Utc>) -> Self {
        self.ge_event_time = Some(ts);
        self
    }

    /// Sets `LT_eventTime`.
    #[must_use]
    pub const fn with_lt_event_time(mut self, ts: DateTime<Utc>) -> Self {
        self.lt_event_time = Some(ts);
        self
    }

    /// Sets `GE_recordTime`.
    #[must_use]
    pub const fn with_ge_record_time(mut self, ts: DateTime<Utc>) -> Self {
        self.ge_record_time = Some(ts);
        self
    }

    /// Sets `LT_recordTime`.
    #[must_use]
    pub const fn with_lt_record_time(mut self, ts: DateTime<Utc>) -> Self {
        self.lt_record_time = Some(ts);
        self
    }

    /// Filters by `EQ_action`.
    #[must_use]
    pub fn with_eq_action(mut self, action: Action) -> Self {
        self.eq_action.push(action);
        self
    }

    /// Filters by `EQ_bizStep`.
    #[must_use]
    pub fn with_eq_biz_step(mut self, biz_step: impl Into<String>) -> Self {
        self.eq_biz_step.push(biz_step.into());
        self
    }

    /// Filters by `EQ_disposition`.
    #[must_use]
    pub fn with_eq_disposition(mut self, disposition: impl Into<String>) -> Self {
        self.eq_disposition.push(disposition.into());
        self
    }

    /// Filters by `EQ_readPoint`.
    #[must_use]
    pub fn with_eq_read_point(mut self, read_point: impl Into<String>) -> Self {
        self.eq_read_point.push(read_point.into());
        self
    }

    /// Filters by `EQ_bizLocation`.
    #[must_use]
    pub fn with_eq_biz_location(mut self, biz_location: impl Into<String>) -> Self {
        self.eq_biz_location.push(biz_location.into());
        self
    }

    /// Filters by `MATCH_epc`.
    #[must_use]
    pub fn with_match_epc(mut self, epc: impl Into<String>) -> Self {
        self.match_epc.push(epc.into());
        self
    }

    /// Filters by `MATCH_anyEPC`.
    #[must_use]
    pub fn with_match_any_epc(mut self, epc: impl Into<String>) -> Self {
        self.match_any_epc.push(epc.into());
        self
    }

    /// Filters by `MATCH_epcClass`.
    #[must_use]
    pub fn with_match_epc_class(mut self, epc_class: impl Into<String>) -> Self {
        self.match_epc_class.push(epc_class.into());
        self
    }

    /// Filters by `EQ_eventID`.
    #[must_use]
    pub fn with_eq_event_id(mut self, event_id: impl Into<String>) -> Self {
        self.eq_event_id.push(event_id.into());
        self
    }

    /// Sets `perPage`.
    #[must_use]
    pub const fn with_per_page(mut self, per_page: usize) -> Self {
        self.per_page = Some(per_page);
        self
    }

    /// Sets `nextPageToken`.
    #[must_use]
    pub fn with_next_page_token(mut self, token: impl Into<String>) -> Self {
        self.next_page_token = Some(token.into());
        self
    }

    /// Adds a custom `(key, value)` query parameter.
    #[must_use]
    pub fn with_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.custom_params.push((key.into(), value.into()));
        self
    }

    /// Encodes all configured parameters into a URL query string starting with `?` (or empty if unset).
    #[must_use]
    pub fn to_query_string(&self) -> String {
        let mut pairs: Vec<(&str, String)> = Vec::new();
        push_joined(&mut pairs, "eventType", &self.event_type);
        if let Some(ts) = self.ge_event_time {
            pairs.push((
                "GE_eventTime",
                ts.to_rfc3339_opts(SecondsFormat::Millis, true),
            ));
        }
        if let Some(ts) = self.lt_event_time {
            pairs.push((
                "LT_eventTime",
                ts.to_rfc3339_opts(SecondsFormat::Millis, true),
            ));
        }
        if let Some(ts) = self.ge_record_time {
            pairs.push((
                "GE_recordTime",
                ts.to_rfc3339_opts(SecondsFormat::Millis, true),
            ));
        }
        if let Some(ts) = self.lt_record_time {
            pairs.push((
                "LT_recordTime",
                ts.to_rfc3339_opts(SecondsFormat::Millis, true),
            ));
        }
        if !self.eq_action.is_empty() {
            let joined = self
                .eq_action
                .iter()
                .map(|a| match a {
                    Action::Add => "ADD",
                    Action::Observe => "OBSERVE",
                    Action::Delete => "DELETE",
                })
                .collect::<Vec<_>>()
                .join(",");
            pairs.push(("EQ_action", joined));
        }
        push_joined(&mut pairs, "EQ_bizStep", &self.eq_biz_step);
        push_joined(&mut pairs, "EQ_disposition", &self.eq_disposition);
        push_joined(&mut pairs, "EQ_readPoint", &self.eq_read_point);
        push_joined(&mut pairs, "EQ_bizLocation", &self.eq_biz_location);
        push_joined(&mut pairs, "MATCH_epc", &self.match_epc);
        push_joined(&mut pairs, "MATCH_anyEPC", &self.match_any_epc);
        push_joined(&mut pairs, "MATCH_epcClass", &self.match_epc_class);
        push_joined(&mut pairs, "EQ_eventID", &self.eq_event_id);
        if let Some(n) = self.per_page {
            pairs.push(("perPage", n.to_string()));
        }
        if let Some(tok) = &self.next_page_token {
            pairs.push(("nextPageToken", tok.clone()));
        }
        for (k, v) in &self.custom_params {
            pairs.push((k.as_str(), v.clone()));
        }
        if pairs.is_empty() {
            return String::new();
        }
        let mut out = String::from("?");
        for (i, (k, v)) in pairs.iter().enumerate() {
            if i > 0 {
                out.push('&');
            }
            out.push_str(&encode_query_component(k));
            out.push('=');
            out.push_str(&encode_query_component(v));
        }
        out
    }
}

fn push_joined<'a>(pairs: &mut Vec<(&'a str, String)>, key: &'a str, values: &[String]) {
    if !values.is_empty() {
        pairs.push((key, values.join(",")));
    }
}

/// Percent-encodes a string per RFC 3986 unreserved byte rules for URI path/query safety.
#[must_use]
pub fn encode_query_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}
