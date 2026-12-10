//! EPCIS 2.0 Capture Job status and response models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Overall lifecycle state of an asynchronous EPCIS 2.0 capture job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaptureJobStatus {
    /// Capture job is still executing on the server.
    Running,
    /// Capture job completed with zero errors.
    Completed,
    /// Capture job finished with errors.
    Failed,
}

/// RFC 7807 problem/error detail entry reported inside an EPCIS 2.0 [`CaptureJob`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureError {
    /// Problem type URI.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Short human-readable summary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// HTTP-equivalent status code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    /// Detailed explanation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Zero-based index of the failing event within the submitted capture document.
    #[serde(rename = "sequenceInEPCISDoc", skip_serializing_if = "Option::is_none")]
    pub sequence_in_epcis_doc: Option<u64>,
}

/// Asynchronous capture job status returned by `GET /capture/{captureID}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureJob {
    /// Unique identifier of the capture job (`captureID`).
    #[serde(rename = "captureID")]
    pub capture_id: String,
    /// Timestamp when the capture job was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
    /// Timestamp when the capture job finished.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<DateTime<Utc>>,
    /// `true` while the repository is still ingesting the payload.
    #[serde(default)]
    pub running: bool,
    /// `true` once ingestion succeeded without error.
    #[serde(default)]
    pub success: bool,
    /// Error behaviour header applied to this job (`proceed` or `rollback`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture_error_behaviour: Option<String>,
    /// Any event-level validation or persistence errors recorded by the repository.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<CaptureError>,
}

impl CaptureJob {
    /// Derives the high-level [`CaptureJobStatus`] from `running` and `success`.
    #[must_use]
    pub const fn status(&self) -> CaptureJobStatus {
        if self.running {
            CaptureJobStatus::Running
        } else if self.success {
            CaptureJobStatus::Completed
        } else {
            CaptureJobStatus::Failed
        }
    }
}

/// Response returned when submitting an EPCIS document or single event for capture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureResponse {
    /// Capture job identifier parsed from `Location` header or response payload, if async.
    pub capture_id: Option<String>,
    /// `Location` header value returned by `POST /capture` or `POST /events`.
    pub location: Option<String>,
    /// Inline [`CaptureJob`] if the repository returned JSON directly.
    pub job: Option<CaptureJob>,
}
