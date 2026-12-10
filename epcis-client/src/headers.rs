//! Standard GS1 EPCIS 2.0 HTTP headers and pagination token extraction.

/// GS1 EPCIS protocol version header.
pub const HEADER_EPCIS_VERSION: &str = "GS1-EPCIS-Version";
/// GS1 CBV vocabulary version header.
pub const HEADER_CBV_VERSION: &str = "GS1-CBV-Version";
/// EPC representation preference header for requests/responses.
pub const HEADER_EPC_FORMAT: &str = "GS1-EPC-Format";
/// CBV XML representation preference header.
pub const HEADER_CBV_XML_FORMAT: &str = "GS1-CBV-XML-Format";
/// Capture atomicity/error handling header (`proceed` or `rollback`).
pub const HEADER_CAPTURE_ERROR_BEHAVIOUR: &str = "GS1-Capture-Error-Behaviour";
/// Vendor/user extensions header (`prefix=<uri>,...`).
pub const HEADER_EXTENSIONS: &str = "GS1-Extensions";
/// Cursor pagination continuation header.
pub const HEADER_NEXT_PAGE_TOKEN: &str = "GS1-Next-Page-Token";
/// Link relation header for cursor pagination (`rel="next"`).
pub const HEADER_LINK: &str = "Link";

/// `GS1-EPC-Format` negotiation values per EPCIS 2.0 §12.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EpcFormat {
    /// `Always_EPC_URN`
    AlwaysEpcUrn,
    /// `Always_GS1_Digital_Link`
    AlwaysGs1DigitalLink,
    /// `Never_Translates`
    NeverTranslates,
}

impl EpcFormat {
    /// Returns the wire header value string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AlwaysEpcUrn => "Always_EPC_URN",
            Self::AlwaysGs1DigitalLink => "Always_GS1_Digital_Link",
            Self::NeverTranslates => "Never_Translates",
        }
    }
}

/// `GS1-CBV-XML-Format` negotiation values per EPCIS 2.0 §12.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CbvFormat {
    /// `Always_URN`
    AlwaysUrn,
    /// `Always_Web_URI`
    AlwaysWebUri,
    /// `Never_Translates`
    NeverTranslates,
}

impl CbvFormat {
    /// Returns the wire header value string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AlwaysUrn => "Always_URN",
            Self::AlwaysWebUri => "Always_Web_URI",
            Self::NeverTranslates => "Never_Translates",
        }
    }
}

/// `GS1-Capture-Error-Behaviour` header values per EPCIS 2.0 §12.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaptureErrorBehaviour {
    /// Persist valid events in the capture document even if later events fail (`proceed`).
    Proceed,
    /// Roll back the entire capture batch if any event fails validation (`rollback`).
    Rollback,
}

impl CaptureErrorBehaviour {
    /// Returns the wire header value string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Proceed => "proceed",
            Self::Rollback => "rollback",
        }
    }
}

/// Typed GS1 EPCIS 2.0 protocol HTTP headers builder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpcisHeaders {
    /// `GS1-EPCIS-Version` (defaults to `"2.0"`).
    pub epcis_version: String,
    /// `GS1-CBV-Version` (defaults to `"2.0"`).
    pub cbv_version: String,
    /// `GS1-EPC-Format` preference.
    pub epc_format: Option<EpcFormat>,
    /// `GS1-CBV-XML-Format` preference.
    pub cbv_format: Option<CbvFormat>,
    /// `GS1-Capture-Error-Behaviour` setting.
    pub capture_error_behaviour: Option<CaptureErrorBehaviour>,
    /// `GS1-Extensions` prefix/URI bindings.
    pub extensions: Vec<(String, String)>,
}

impl Default for EpcisHeaders {
    fn default() -> Self {
        Self {
            epcis_version: "2.0".to_string(),
            cbv_version: "2.0".to_string(),
            epc_format: None,
            cbv_format: None,
            capture_error_behaviour: None,
            extensions: Vec::new(),
        }
    }
}

impl EpcisHeaders {
    /// Overrides `GS1-EPCIS-Version`.
    #[must_use]
    pub fn with_epcis_version(mut self, version: impl Into<String>) -> Self {
        self.epcis_version = version.into();
        self
    }

    /// Overrides `GS1-CBV-Version`.
    #[must_use]
    pub fn with_cbv_version(mut self, version: impl Into<String>) -> Self {
        self.cbv_version = version.into();
        self
    }

    /// Sets `GS1-EPC-Format`.
    #[must_use]
    pub const fn with_epc_format(mut self, format: EpcFormat) -> Self {
        self.epc_format = Some(format);
        self
    }

    /// Sets `GS1-CBV-XML-Format`.
    #[must_use]
    pub const fn with_cbv_format(mut self, format: CbvFormat) -> Self {
        self.cbv_format = Some(format);
        self
    }

    /// Sets `GS1-Capture-Error-Behaviour`.
    #[must_use]
    pub const fn with_capture_error_behaviour(mut self, behaviour: CaptureErrorBehaviour) -> Self {
        self.capture_error_behaviour = Some(behaviour);
        self
    }

    /// Registers a `prefix=uri` binding for `GS1-Extensions`.
    #[must_use]
    pub fn with_extension(
        mut self,
        prefix: impl Into<String>,
        namespace_uri: impl Into<String>,
    ) -> Self {
        self.extensions.push((prefix.into(), namespace_uri.into()));
        self
    }

    /// Serializes configured headers as `(name, value)` pairs for HTTP transport dispatch.
    #[must_use]
    pub fn to_header_pairs(&self, include_capture_headers: bool) -> Vec<(String, String)> {
        let mut out = vec![
            (HEADER_EPCIS_VERSION.to_string(), self.epcis_version.clone()),
            (HEADER_CBV_VERSION.to_string(), self.cbv_version.clone()),
        ];
        if let Some(fmt) = self.epc_format {
            out.push((HEADER_EPC_FORMAT.to_string(), fmt.as_str().to_string()));
        }
        if let Some(fmt) = self.cbv_format {
            out.push((HEADER_CBV_XML_FORMAT.to_string(), fmt.as_str().to_string()));
        }
        if include_capture_headers && let Some(beh) = self.capture_error_behaviour {
            out.push((
                HEADER_CAPTURE_ERROR_BEHAVIOUR.to_string(),
                beh.as_str().to_string(),
            ));
        }
        if !self.extensions.is_empty() {
            let joined = self
                .extensions
                .iter()
                .map(|(p, uri)| format!("{p}={uri}"))
                .collect::<Vec<_>>()
                .join(", ");
            out.push((HEADER_EXTENSIONS.to_string(), joined));
        }
        out
    }
}

/// Extracts `nextPageToken` from `GS1-Next-Page-Token` or an RFC 8288 `Link` header (`rel="next"`).
#[must_use]
pub fn extract_next_page_token(headers: &[(String, String)]) -> Option<String> {
    for (name, val) in headers {
        if name.eq_ignore_ascii_case(HEADER_NEXT_PAGE_TOKEN) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    for (name, val) in headers {
        if name.eq_ignore_ascii_case(HEADER_LINK) {
            for link_part in val.split(',') {
                if (link_part.contains("rel=\"next\"") || link_part.contains("rel=next"))
                    && let Some(start) = link_part.find('<')
                    && let Some(end) = link_part[start + 1..].find('>')
                {
                    let url = &link_part[start + 1..start + 1 + end];
                    if let Some((_, query)) = url.split_once('?') {
                        for pair in query.split('&') {
                            if let Some((k, v)) = pair.split_once('=')
                                && k == "nextPageToken"
                                && !v.is_empty()
                            {
                                return Some(v.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    None
}
