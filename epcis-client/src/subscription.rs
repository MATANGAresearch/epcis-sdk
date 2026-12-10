//! EPCIS 2.0 Standing Query Subscription models (§12.3).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Cron-like schedule definition for standing EPCIS 2.0 subscriptions.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Schedule {
    /// Seconds expression (`0-59`, ranges, or comma lists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second: Option<String>,
    /// Minutes expression.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minute: Option<String>,
    /// Hours expression.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hour: Option<String>,
    /// Day-of-month expression.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_of_month: Option<String>,
    /// Month expression.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub month: Option<String>,
    /// Day-of-week expression.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_of_week: Option<String>,
}

/// Request payload for creating a standing EPCIS 2.0 subscription (`POST /queries/{name}/subscriptions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionControls {
    /// Webhook callback URI that receives query result pushes.
    pub dest: String,
    /// Periodic schedule (`schedule` and `trigger` are mutually exclusive in EPCIS 2.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Schedule>,
    /// Event-driven trigger URI (e.g. `"ANY"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<String>,
    /// Lower bound for initial query delivery.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_record_time: Option<DateTime<Utc>>,
    /// Whether to deliver empty `EPCISQueryDocument` notifications on schedule ticks.
    #[serde(default)]
    pub report_if_empty: bool,
    /// Optional client-provided `signatureToken` passed back by webhook notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_token: Option<String>,
}

impl SubscriptionControls {
    /// Creates webhook subscription controls targeting `dest`.
    #[must_use]
    pub fn new(dest: impl Into<String>) -> Self {
        Self {
            dest: dest.into(),
            schedule: None,
            trigger: None,
            initial_record_time: None,
            report_if_empty: false,
            signature_token: None,
        }
    }

    /// Sets the periodic [`Schedule`].
    #[must_use]
    pub fn with_schedule(mut self, schedule: Schedule) -> Self {
        self.schedule = Some(schedule);
        self
    }

    /// Sets an event-driven trigger URI.
    #[must_use]
    pub fn with_trigger(mut self, trigger: impl Into<String>) -> Self {
        self.trigger = Some(trigger.into());
        self
    }

    /// Sets `initialRecordTime`.
    #[must_use]
    pub const fn with_initial_record_time(mut self, ts: DateTime<Utc>) -> Self {
        self.initial_record_time = Some(ts);
        self
    }

    /// Sets `reportIfEmpty`.
    #[must_use]
    pub const fn with_report_if_empty(mut self, report_if_empty: bool) -> Self {
        self.report_if_empty = report_if_empty;
        self
    }

    /// Sets `signatureToken`.
    #[must_use]
    pub fn with_signature_token(mut self, token: impl Into<String>) -> Self {
        self.signature_token = Some(token.into());
        self
    }
}

/// Representation of a registered standing query subscription (`GET /queries/{name}/subscriptions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subscription {
    /// Server-assigned `subscriptionID`.
    #[serde(rename = "subscriptionID")]
    pub subscription_id: String,
    /// Webhook callback URI.
    pub dest: String,
    /// Configured periodic schedule, if scheduled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Schedule>,
    /// Configured trigger condition, if trigger-based.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<String>,
    /// Initial record time bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_record_time: Option<DateTime<Utc>>,
    /// Whether empty ticks are reported.
    #[serde(default)]
    pub report_if_empty: bool,
    /// Creation timestamp reported by the repository.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
}
