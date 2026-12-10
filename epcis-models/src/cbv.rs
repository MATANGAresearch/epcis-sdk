//! Core Business Vocabulary (CBV) standard enums and helper representations.

use serde::{Deserialize, Serialize, Serializer};
use std::borrow::Cow;
use std::str::FromStr;
use strum::{AsRefStr, Display, EnumString, IntoStaticStr};

/// Standard business step (bizStep) values as defined by GS1 CBV.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, AsRefStr, IntoStaticStr)]
#[non_exhaustive]
pub enum StandardBizStep {
    /// accepting
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:accepting")]
    Accepting,
    /// arriving
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:arriving")]
    Arriving,
    /// assembling
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:assembling")]
    Assembling,
    /// collecting
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:collecting")]
    Collecting,
    /// commissioning
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:commissioning")]
    Commissioning,
    /// consigning
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:consigning")]
    Consigning,
    /// `creating_class_instance`
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:creating_class_instance")]
    CreatingClassInstance,
    /// `cycle_counting`
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:cycle_counting")]
    CycleCounting,
    /// decommissioning
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:decommissioning")]
    Decommissioning,
    /// departing
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:departing")]
    Departing,
    /// destroying
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:destroying")]
    Destroying,
    /// disassembling
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:disassembling")]
    Disassembling,
    /// dispensing
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:dispensing")]
    Dispensing,
    /// encoding
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:encoding")]
    Encoding,
    /// `entering_exiting`
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:entering_exiting")]
    EnteringExiting,
    /// holding
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:holding")]
    Holding,
    /// inspecting
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:inspecting")]
    Inspecting,
    /// installing
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:installing")]
    Installing,
    /// killing
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:killing")]
    Killing,
    /// loading
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:loading")]
    Loading,
    /// other
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:other")]
    Other,
    /// packing
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:packing")]
    Packing,
    /// picking
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:picking")]
    Picking,
    /// receiving
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:receiving")]
    Receiving,
    /// removing
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:removing")]
    Removing,
    /// repackaging
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:repackaging")]
    Repackaging,
    /// repairing
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:repairing")]
    Repairing,
    /// replacing
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:replacing")]
    Replacing,
    /// reselling (legacy alias; `RetailSelling` is the official CBV 2.0 name)
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:reselling")]
    Reselling,
    /// reserving
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:reserving")]
    Reserving,
    /// `retail_selling`
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:retail_selling")]
    RetailSelling,
    /// sampling
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:sampling")]
    Sampling,
    /// `sensor_reporting`
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:sensor_reporting")]
    SensorReporting,
    /// shipping
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:shipping")]
    Shipping,
    /// `staging_outbound`
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:staging_outbound")]
    StagingOutbound,
    /// `stock_taking`
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:stock_taking")]
    StockTaking,
    /// stocking
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:stocking")]
    Stocking,
    /// storing
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:storing")]
    Storing,
    /// transporting
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:transporting")]
    Transporting,
    /// unloading
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:unloading")]
    Unloading,
    /// unpacking
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:unpacking")]
    Unpacking,
    /// `void_shipping`
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:void_shipping")]
    VoidShipping,
    /// voiding (legacy alias; `VoidShipping` is the official CBV 2.0 name)
    #[strum(serialize = "urn:epcglobal:cbv:bizstep:voiding")]
    Voiding,
}

impl StandardBizStep {
    const URN_PREFIX: &str = "urn:epcglobal:cbv:bizstep:";
    const WEB_URI_PREFIX: &str = "https://ref.gs1.org/cbv/BizStep-";

    /// Returns the short bare-string identifier (e.g. `"shipping"`).
    #[must_use]
    pub fn short_name(self) -> &'static str {
        let s: &'static str = self.into();
        s.strip_prefix(Self::URN_PREFIX).unwrap_or(s)
    }

    /// Returns the CBV 2.0 Web URI (e.g. `"https://ref.gs1.org/cbv/BizStep-shipping"`).
    #[must_use]
    pub fn web_uri(self) -> String {
        format!("{}{}", Self::WEB_URI_PREFIX, self.short_name())
    }

    /// Parses a standard business step from a legacy URN, Web URI, `cbv:` CURIE,
    /// or bare JSON-LD string.
    ///
    /// # Errors
    ///
    /// Returns [`strum::ParseError`] if the value is not a recognized standard CBV business step.
    pub fn from_cbv_str(s: &str) -> Result<Self, strum::ParseError> {
        let normalized: Cow<'_, str> = if let Some(short) = s.strip_prefix(Self::WEB_URI_PREFIX) {
            Cow::Owned(format!("{}{short}", Self::URN_PREFIX))
        } else if let Some(short) = s.strip_prefix("cbv:BizStep-") {
            Cow::Owned(format!("{}{short}", Self::URN_PREFIX))
        } else if !s.contains(':') && !s.contains('/') && !s.is_empty() {
            Cow::Owned(format!("{}{s}", Self::URN_PREFIX))
        } else {
            Cow::Borrowed(s)
        };
        Self::from_str(&normalized)
    }
}

fn normalize_cbv_input<'a>(
    s: &'a str,
    canonical_prefix: &str,
    alt_prefixes: &[&str],
) -> Cow<'a, str> {
    for prefix in alt_prefixes {
        if let Some(short) = s.strip_prefix(prefix) {
            return Cow::Owned(format!("{canonical_prefix}{short}"));
        }
    }
    if !s.contains(':') && !s.contains('/') && !s.is_empty() {
        Cow::Owned(format!("{canonical_prefix}{s}"))
    } else {
        Cow::Borrowed(s)
    }
}

macro_rules! impl_cbv_wrapper {
    ($Wrapper:ident, $Standard:ident) => {
        impl $Wrapper {
            /// Returns the string representation of this vocabulary value.
            #[must_use]
            pub fn as_str(&self) -> &str {
                match self {
                    Self::Standard(s) => s.as_ref(),
                    Self::Custom(c) => c.as_str(),
                }
            }

            #[must_use]
            fn parse_lossless(s: &str) -> Self {
                match <$Standard>::from_cbv_str(s) {
                    Ok(standard) => Self::Standard(standard),
                    Err(_) => Self::Custom(s.to_string()),
                }
            }
        }

        impl AsRef<str> for $Wrapper {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl std::fmt::Display for $Wrapper {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl From<$Standard> for $Wrapper {
            fn from(value: $Standard) -> Self {
                Self::Standard(value)
            }
        }

        impl From<&str> for $Wrapper {
            fn from(s: &str) -> Self {
                Self::parse_lossless(s)
            }
        }

        impl From<String> for $Wrapper {
            fn from(s: String) -> Self {
                match <$Standard>::from_cbv_str(&s) {
                    Ok(standard) => Self::Standard(standard),
                    Err(_) => Self::Custom(s),
                }
            }
        }

        impl FromStr for $Wrapper {
            type Err = std::convert::Infallible;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ok(Self::parse_lossless(s))
            }
        }

        impl PartialEq<&str> for $Wrapper {
            fn eq(&self, other: &&str) -> bool {
                self.as_str() == *other
                    || matches!(
                        (self, <$Standard>::from_cbv_str(other)),
                        (Self::Standard(a), Ok(b)) if *a == b
                    )
            }
        }

        impl PartialEq<str> for $Wrapper {
            fn eq(&self, other: &str) -> bool {
                self == &other
            }
        }

        impl Serialize for $Wrapper {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $Wrapper {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let s = crate::document::deserialize_string_or_map_text(deserializer)?;
                Ok(Self::from(s))
            }
        }
    };
}

/// A business step that can either be a standard GS1 CBV value or a custom URI.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BizStep {
    /// A standard GS1 CBV business step.
    Standard(StandardBizStep),
    /// A custom business step URI.
    Custom(String),
}

impl_cbv_wrapper!(BizStep, StandardBizStep);

/// Standard disposition values as defined by GS1 CBV.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, AsRefStr, IntoStaticStr)]
#[non_exhaustive]
pub enum StandardDisposition {
    /// active
    #[strum(serialize = "urn:epcglobal:cbv:disp:active")]
    Active,
    /// available
    #[strum(serialize = "urn:epcglobal:cbv:disp:available")]
    Available,
    /// `completeness_inferred`
    #[strum(serialize = "urn:epcglobal:cbv:disp:completeness_inferred")]
    CompletenessInferred,
    /// `completeness_verified`
    #[strum(serialize = "urn:epcglobal:cbv:disp:completeness_verified")]
    CompletenessVerified,
    /// conformant
    #[strum(serialize = "urn:epcglobal:cbv:disp:conformant")]
    Conformant,
    /// `container_closed`
    #[strum(serialize = "urn:epcglobal:cbv:disp:container_closed")]
    ContainerClosed,
    /// `container_open`
    #[strum(serialize = "urn:epcglobal:cbv:disp:container_open")]
    ContainerOpen,
    /// damaged
    #[strum(serialize = "urn:epcglobal:cbv:disp:damaged")]
    Damaged,
    /// destroyed
    #[strum(serialize = "urn:epcglobal:cbv:disp:destroyed")]
    Destroyed,
    /// dispensed
    #[strum(serialize = "urn:epcglobal:cbv:disp:dispensed")]
    Dispensed,
    /// disposed
    #[strum(serialize = "urn:epcglobal:cbv:disp:disposed")]
    Disposed,
    /// encoded
    #[strum(serialize = "urn:epcglobal:cbv:disp:encoded")]
    Encoded,
    /// expired
    #[strum(serialize = "urn:epcglobal:cbv:disp:expired")]
    Expired,
    /// `in_progress`
    #[strum(serialize = "urn:epcglobal:cbv:disp:in_progress")]
    InProgress,
    /// `in_transit`
    #[strum(serialize = "urn:epcglobal:cbv:disp:in_transit")]
    InTransit,
    /// inactive
    #[strum(serialize = "urn:epcglobal:cbv:disp:inactive")]
    Inactive,
    /// `mismatch_class`
    #[strum(serialize = "urn:epcglobal:cbv:disp:mismatch_class")]
    MismatchClass,
    /// `mismatch_instance`
    #[strum(serialize = "urn:epcglobal:cbv:disp:mismatch_instance")]
    MismatchInstance,
    /// `mismatch_quantity`
    #[strum(serialize = "urn:epcglobal:cbv:disp:mismatch_quantity")]
    MismatchQuantity,
    /// `needs_replacement`
    #[strum(serialize = "urn:epcglobal:cbv:disp:needs_replacement")]
    NeedsReplacement,
    /// `no_pedigree_match`
    #[strum(serialize = "urn:epcglobal:cbv:disp:no_pedigree_match")]
    NoPedigreeMatch,
    /// `non_conformant`
    #[strum(serialize = "urn:epcglobal:cbv:disp:non_conformant")]
    NonConformant,
    /// `non_sellable`
    #[strum(serialize = "urn:epcglobal:cbv:disp:non_sellable")]
    NonSellable,
    /// `non_sellable_other`
    #[strum(serialize = "urn:epcglobal:cbv:disp:non_sellable_other")]
    NonSellableOther,
    /// `non_disposed`
    #[strum(serialize = "urn:epcglobal:cbv:disp:non_disposed")]
    NonDisposed,
    /// `partially_dispensed`
    #[strum(serialize = "urn:epcglobal:cbv:disp:partially_dispensed")]
    PartiallyDispensed,
    /// `parts_damaged`
    #[strum(serialize = "urn:epcglobal:cbv:disp:parts_damaged")]
    PartsDamaged,
    /// `pedigree_match`
    #[strum(serialize = "urn:epcglobal:cbv:disp:pedigree_match")]
    PedigreeMatch,
    /// recalled
    #[strum(serialize = "urn:epcglobal:cbv:disp:recalled")]
    Recalled,
    /// `receiving_unconfirmed`
    #[strum(serialize = "urn:epcglobal:cbv:disp:receiving_unconfirmed")]
    ReceivingUnconfirmed,
    /// reserved
    #[strum(serialize = "urn:epcglobal:cbv:disp:reserved")]
    Reserved,
    /// reshelved
    #[strum(serialize = "urn:epcglobal:cbv:disp:reshelved")]
    Reshelved,
    /// `retail_sold`
    #[strum(serialize = "urn:epcglobal:cbv:disp:retail_sold")]
    RetailSold,
    /// returned
    #[strum(serialize = "urn:epcglobal:cbv:disp:returned")]
    Returned,
    /// `sellable_accessible`
    #[strum(serialize = "urn:epcglobal:cbv:disp:sellable_accessible")]
    SellableAccessible,
    /// `sellable_not_accessible`
    #[strum(serialize = "urn:epcglobal:cbv:disp:sellable_not_accessible")]
    SellableNotAccessible,
    /// stolen
    #[strum(serialize = "urn:epcglobal:cbv:disp:stolen")]
    Stolen,
    /// unavailable
    #[strum(serialize = "urn:epcglobal:cbv:disp:unavailable")]
    Unavailable,
    /// unknown
    #[strum(serialize = "urn:epcglobal:cbv:disp:unknown")]
    Unknown,
}

impl StandardDisposition {
    const URN_PREFIX: &str = "urn:epcglobal:cbv:disp:";
    const WEB_URI_PREFIX: &str = "https://ref.gs1.org/cbv/Disp-";

    /// Returns the short bare-string identifier (e.g. `"in_transit"`).
    #[must_use]
    pub fn short_name(self) -> &'static str {
        let s: &'static str = self.into();
        s.strip_prefix(Self::URN_PREFIX).unwrap_or(s)
    }

    /// Returns the CBV 2.0 Web URI (e.g. `"https://ref.gs1.org/cbv/Disp-in_transit"`).
    #[must_use]
    pub fn web_uri(self) -> String {
        format!("{}{}", Self::WEB_URI_PREFIX, self.short_name())
    }

    /// Parses a standard disposition from a legacy URN, Web URI, `cbv:` CURIE,
    /// or bare JSON-LD string.
    ///
    /// # Errors
    ///
    /// Returns [`strum::ParseError`] if the value is not a recognized standard CBV disposition.
    pub fn from_cbv_str(s: &str) -> Result<Self, strum::ParseError> {
        let normalized: Cow<'_, str> = if let Some(short) = s.strip_prefix(Self::WEB_URI_PREFIX) {
            Cow::Owned(format!("{}{short}", Self::URN_PREFIX))
        } else if let Some(short) = s.strip_prefix("cbv:Disp-") {
            Cow::Owned(format!("{}{short}", Self::URN_PREFIX))
        } else if !s.contains(':') && !s.contains('/') && !s.is_empty() {
            Cow::Owned(format!("{}{s}", Self::URN_PREFIX))
        } else {
            Cow::Borrowed(s)
        };
        Self::from_str(&normalized)
    }
}

/// A disposition that can either be a standard GS1 CBV value or a custom URI.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Disposition {
    /// A standard GS1 CBV disposition.
    Standard(StandardDisposition),
    /// A custom disposition URI.
    Custom(String),
}

impl_cbv_wrapper!(Disposition, StandardDisposition);

/// Standard business transaction type (BTT) values as defined by GS1 CBV 2.0 §7.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, AsRefStr, IntoStaticStr)]
#[non_exhaustive]
pub enum StandardBizTransactionType {
    /// Bill of Lading (`bol`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:bol")]
    Bol,
    /// Certificate (`cert`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:cert")]
    Cert,
    /// Despatch Advice (`desadv`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:desadv")]
    Desadv,
    /// Invoice (`inv`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:inv")]
    Inv,
    /// Pedigree (`pedigree`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:pedigree")]
    Pedigree,
    /// Purchase Order (`po`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:po")]
    Po,
    /// Purchase Order Confirmation (`poc`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:poc")]
    Poc,
    /// Production Order (`prodorder`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:prodorder")]
    Prodorder,
    /// Receiving Advice (`recadv`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:recadv")]
    Recadv,
    /// Return Merchandise Authorization (`rma`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:rma")]
    Rma,
    /// Test Procedure (`testprd`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:testprd")]
    Testprd,
    /// Test Result (`testres`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:testres")]
    Testres,
    /// Upstream EPCIS Event (`upevt`)
    #[strum(serialize = "urn:epcglobal:cbv:btt:upevt")]
    Upevt,
}

impl StandardBizTransactionType {
    const URN_PREFIX: &str = "urn:epcglobal:cbv:btt:";
    const WEB_URI_PREFIX: &str = "https://ref.gs1.org/cbv/BTT-";

    /// Returns the short bare-string identifier (e.g. `"po"`).
    #[must_use]
    pub fn short_name(self) -> &'static str {
        let s: &'static str = self.into();
        s.strip_prefix(Self::URN_PREFIX).unwrap_or(s)
    }

    /// Returns the CBV 2.0 Web URI (e.g. `"https://ref.gs1.org/cbv/BTT-po"`).
    #[must_use]
    pub fn web_uri(self) -> String {
        format!("{}{}", Self::WEB_URI_PREFIX, self.short_name())
    }

    /// Parses a standard business transaction type from URN, Web URI, CURIE, or bare string.
    ///
    /// # Errors
    ///
    /// Returns [`strum::ParseError`] if `s` is not a standard CBV BTT value.
    pub fn from_cbv_str(s: &str) -> Result<Self, strum::ParseError> {
        let normalized =
            normalize_cbv_input(s, Self::URN_PREFIX, &[Self::WEB_URI_PREFIX, "cbv:BTT-"]);
        Self::from_str(&normalized)
    }
}

/// A business transaction type (`type` field on [`crate::BizTransaction`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BizTransactionType {
    /// A standard GS1 CBV business transaction type.
    Standard(StandardBizTransactionType),
    /// A custom business transaction type URI.
    Custom(String),
}

impl_cbv_wrapper!(BizTransactionType, StandardBizTransactionType);

/// Standard source/destination type (SDT) values as defined by GS1 CBV 2.0 §7.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, AsRefStr, IntoStaticStr)]
#[non_exhaustive]
pub enum StandardSourceDestType {
    /// Party owning the objects (`owning_party`)
    #[strum(serialize = "urn:epcglobal:cbv:sdt:owning_party")]
    OwningParty,
    /// Party possessing the objects (`possessing_party`)
    #[strum(serialize = "urn:epcglobal:cbv:sdt:possessing_party")]
    PossessingParty,
    /// Physical location (`location`)
    #[strum(serialize = "urn:epcglobal:cbv:sdt:location")]
    Location,
}

impl StandardSourceDestType {
    const URN_PREFIX: &str = "urn:epcglobal:cbv:sdt:";
    const WEB_URI_PREFIX: &str = "https://ref.gs1.org/cbv/SDT-";

    /// Returns the short bare-string identifier (e.g. `"owning_party"`).
    #[must_use]
    pub fn short_name(self) -> &'static str {
        let s: &'static str = self.into();
        s.strip_prefix(Self::URN_PREFIX).unwrap_or(s)
    }

    /// Returns the CBV 2.0 Web URI (e.g. `"https://ref.gs1.org/cbv/SDT-owning_party"`).
    #[must_use]
    pub fn web_uri(self) -> String {
        format!("{}{}", Self::WEB_URI_PREFIX, self.short_name())
    }

    /// Parses a standard source/destination type from URN, Web URI, CURIE, or bare string.
    ///
    /// # Errors
    ///
    /// Returns [`strum::ParseError`] if `s` is not a standard CBV SDT value.
    pub fn from_cbv_str(s: &str) -> Result<Self, strum::ParseError> {
        let normalized =
            normalize_cbv_input(s, Self::URN_PREFIX, &[Self::WEB_URI_PREFIX, "cbv:SDT-"]);
        Self::from_str(&normalized)
    }
}

/// A source or destination type (`type` field on [`crate::Source`] / [`crate::Destination`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SourceDestType {
    /// A standard GS1 CBV source/destination type.
    Standard(StandardSourceDestType),
    /// A custom source/destination type URI.
    Custom(String),
}

impl_cbv_wrapper!(SourceDestType, StandardSourceDestType);

/// Standard error declaration reason (ER) values as defined by GS1 CBV 2.0 §7.5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, AsRefStr, IntoStaticStr)]
#[non_exhaustive]
pub enum StandardErrorReason {
    /// Event never happened (`did_not_occur`)
    #[strum(serialize = "urn:epcglobal:cbv:er:did_not_occur")]
    DidNotOccur,
    /// Recorded event data was incorrect (`incorrect_data`)
    #[strum(serialize = "urn:epcglobal:cbv:er:incorrect_data")]
    IncorrectData,
}

impl StandardErrorReason {
    const URN_PREFIX: &str = "urn:epcglobal:cbv:er:";
    const WEB_URI_PREFIX: &str = "https://ref.gs1.org/cbv/ER-";

    /// Returns the short bare-string identifier (e.g. `"incorrect_data"`).
    #[must_use]
    pub fn short_name(self) -> &'static str {
        let s: &'static str = self.into();
        s.strip_prefix(Self::URN_PREFIX).unwrap_or(s)
    }

    /// Returns the CBV 2.0 Web URI (e.g. `"https://ref.gs1.org/cbv/ER-incorrect_data"`).
    #[must_use]
    pub fn web_uri(self) -> String {
        format!("{}{}", Self::WEB_URI_PREFIX, self.short_name())
    }

    /// Parses a standard error reason from URN, Web URI, CURIE, or bare string.
    ///
    /// # Errors
    ///
    /// Returns [`strum::ParseError`] if `s` is not a standard CBV ER value.
    pub fn from_cbv_str(s: &str) -> Result<Self, strum::ParseError> {
        let normalized =
            normalize_cbv_input(s, Self::URN_PREFIX, &[Self::WEB_URI_PREFIX, "cbv:ER-"]);
        Self::from_str(&normalized)
    }
}

/// An error declaration reason (`reason` field on [`crate::ErrorDeclaration`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ErrorReason {
    /// A standard GS1 CBV error reason.
    Standard(StandardErrorReason),
    /// A custom error reason URI.
    Custom(String),
}

impl_cbv_wrapper!(ErrorReason, StandardErrorReason);

/// Standard GS1 Web Vocabulary sensor measurement types for EPCIS 2.0 sensor reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, AsRefStr, IntoStaticStr)]
#[non_exhaustive]
pub enum StandardMeasurementType {
    /// Acceleration (`gs1:Acceleration`)
    #[strum(serialize = "gs1:Acceleration")]
    Acceleration,
    /// Altitude (`gs1:Altitude`)
    #[strum(serialize = "gs1:Altitude")]
    Altitude,
    /// Angle (`gs1:Angle`)
    #[strum(serialize = "gs1:Angle")]
    Angle,
    /// Area (`gs1:Area`)
    #[strum(serialize = "gs1:Area")]
    Area,
    /// Concentration (`gs1:Concentration`)
    #[strum(serialize = "gs1:Concentration")]
    Concentration,
    /// Conductivity (`gs1:Conductivity`)
    #[strum(serialize = "gs1:Conductivity")]
    Conductivity,
    /// Density (`gs1:Density`)
    #[strum(serialize = "gs1:Density")]
    Density,
    /// Dimensionless (`gs1:Dimensionless`)
    #[strum(serialize = "gs1:Dimensionless")]
    Dimensionless,
    /// Electric Current (`gs1:ElectricCurrent`)
    #[strum(serialize = "gs1:ElectricCurrent")]
    ElectricCurrent,
    /// Energy (`gs1:Energy`)
    #[strum(serialize = "gs1:Energy")]
    Energy,
    /// Flow Rate (`gs1:FlowRate`)
    #[strum(serialize = "gs1:FlowRate")]
    FlowRate,
    /// Force (`gs1:Force`)
    #[strum(serialize = "gs1:Force")]
    Force,
    /// Frequency (`gs1:Frequency`)
    #[strum(serialize = "gs1:Frequency")]
    Frequency,
    /// Humidity (`gs1:Humidity`)
    #[strum(serialize = "gs1:Humidity")]
    Humidity,
    /// Illuminance (`gs1:Illuminance`)
    #[strum(serialize = "gs1:Illuminance")]
    Illuminance,
    /// Length (`gs1:Length`)
    #[strum(serialize = "gs1:Length")]
    Length,
    /// Magnetic Flux Density (`gs1:MagneticFluxDensity`)
    #[strum(serialize = "gs1:MagneticFluxDensity")]
    MagneticFluxDensity,
    /// Mass (`gs1:Mass`)
    #[strum(serialize = "gs1:Mass")]
    Mass,
    /// Power (`gs1:Power`)
    #[strum(serialize = "gs1:Power")]
    Power,
    /// Pressure (`gs1:Pressure`)
    #[strum(serialize = "gs1:Pressure")]
    Pressure,
    /// Relative Humidity (`gs1:RelativeHumidity`)
    #[strum(serialize = "gs1:RelativeHumidity")]
    RelativeHumidity,
    /// Resistance (`gs1:Resistance`)
    #[strum(serialize = "gs1:Resistance")]
    Resistance,
    /// Speed (`gs1:Speed`)
    #[strum(serialize = "gs1:Speed")]
    Speed,
    /// Temperature (`gs1:Temperature`)
    #[strum(serialize = "gs1:Temperature")]
    Temperature,
    /// Time (`gs1:Time`)
    #[strum(serialize = "gs1:Time")]
    Time,
    /// Torque (`gs1:Torque`)
    #[strum(serialize = "gs1:Torque")]
    Torque,
    /// Viscosity (`gs1:Viscosity`)
    #[strum(serialize = "gs1:Viscosity")]
    Viscosity,
    /// Voltage (`gs1:Voltage`)
    #[strum(serialize = "gs1:Voltage")]
    Voltage,
    /// Volume (`gs1:Volume`)
    #[strum(serialize = "gs1:Volume")]
    Volume,
}

impl StandardMeasurementType {
    const CURIE_PREFIX: &str = "gs1:";
    const WEB_URI_PREFIX: &str = "https://gs1.org/voc/";
    const REF_URI_PREFIX: &str = "https://ref.gs1.org/voc/";

    /// Returns the short bare-string identifier (e.g. `"Temperature"`).
    #[must_use]
    pub fn short_name(self) -> &'static str {
        let s: &'static str = self.into();
        s.strip_prefix(Self::CURIE_PREFIX).unwrap_or(s)
    }

    /// Returns the GS1 Web Vocabulary URI (e.g. `"https://gs1.org/voc/Temperature"`).
    #[must_use]
    pub fn web_uri(self) -> String {
        format!("{}{}", Self::WEB_URI_PREFIX, self.short_name())
    }

    /// Parses a standard measurement type from `gs1:*`, Web URI, or bare name.
    ///
    /// # Errors
    ///
    /// Returns [`strum::ParseError`] if `s` is not a recognized GS1 measurement type.
    pub fn from_cbv_str(s: &str) -> Result<Self, strum::ParseError> {
        let normalized = normalize_cbv_input(
            s,
            Self::CURIE_PREFIX,
            &[Self::WEB_URI_PREFIX, Self::REF_URI_PREFIX],
        );
        Self::from_str(&normalized)
    }
}

/// A sensor measurement type (`type` field on [`crate::SensorReport`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MeasurementType {
    /// A standard GS1 Web Vocabulary measurement type.
    Standard(StandardMeasurementType),
    /// A custom measurement type URI or CURIE.
    Custom(String),
}

impl_cbv_wrapper!(MeasurementType, StandardMeasurementType);

/// Standard EPCIS 2.0 sensor exception alerts (`exception` field on [`crate::SensorReport`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, AsRefStr, IntoStaticStr)]
#[non_exhaustive]
pub enum StandardSensorAlert {
    /// Reading violated an operational alarm threshold (`ALARM_CONDITION`).
    #[strum(serialize = "ALARM_CONDITION")]
    AlarmCondition,
    /// Sensor reported a hardware/measurement error (`ERROR_CONDITION`).
    #[strum(serialize = "ERROR_CONDITION")]
    ErrorCondition,
}

impl StandardSensorAlert {
    /// Parses a standard sensor alert condition.
    ///
    /// # Errors
    ///
    /// Returns [`strum::ParseError`] if `s` is not `ALARM_CONDITION` or `ERROR_CONDITION`.
    pub fn from_cbv_str(s: &str) -> Result<Self, strum::ParseError> {
        Self::from_str(s)
    }
}

/// A sensor exception condition (`exception` field on [`crate::SensorReport`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SensorAlert {
    /// A standard EPCIS 2.0 sensor alert condition.
    Standard(StandardSensorAlert),
    /// A custom sensor exception URI.
    Custom(String),
}

impl_cbv_wrapper!(SensorAlert, StandardSensorAlert);

/// Standard CBV 2.0 §7.6 sensor component identifiers (`component` field on [`crate::SensorReport`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, AsRefStr, IntoStaticStr)]
#[non_exhaustive]
pub enum StandardSensorComponent {
    /// Cartesian X coordinate (`x`)
    #[strum(serialize = "cbv:Comp-x")]
    X,
    /// Cartesian Y coordinate (`y`)
    #[strum(serialize = "cbv:Comp-y")]
    Y,
    /// Cartesian Z coordinate (`z`)
    #[strum(serialize = "cbv:Comp-z")]
    Z,
    /// Axial distance (`axial_distance`)
    #[strum(serialize = "cbv:Comp-axial_distance")]
    AxialDistance,
    /// Azimuth angle (`azimuth`)
    #[strum(serialize = "cbv:Comp-azimuth")]
    Azimuth,
    /// Vertical height (`height`)
    #[strum(serialize = "cbv:Comp-height")]
    Height,
    /// Spherical radius (`spherical_radius`)
    #[strum(serialize = "cbv:Comp-spherical_radius")]
    SphericalRadius,
    /// Polar angle (`polar_angle`)
    #[strum(serialize = "cbv:Comp-polar_angle")]
    PolarAngle,
    /// Elevation angle (`elevation_angle`)
    #[strum(serialize = "cbv:Comp-elevation_angle")]
    ElevationAngle,
    /// UTM easting (`easting`)
    #[strum(serialize = "cbv:Comp-easting")]
    Easting,
    /// UTM northing (`northing`)
    #[strum(serialize = "cbv:Comp-northing")]
    Northing,
    /// WGS84 latitude (`latitude`)
    #[strum(serialize = "cbv:Comp-latitude")]
    Latitude,
    /// WGS84 longitude (`longitude`)
    #[strum(serialize = "cbv:Comp-longitude")]
    Longitude,
    /// WGS84 altitude (`altitude`)
    #[strum(serialize = "cbv:Comp-altitude")]
    Altitude,
}

impl StandardSensorComponent {
    const CURIE_PREFIX: &str = "cbv:Comp-";
    const URN_PREFIX: &str = "urn:epcglobal:cbv:comp:";
    const WEB_URI_PREFIX: &str = "https://ref.gs1.org/cbv/Comp-";

    /// Returns the short bare-string identifier (e.g. `"x"`).
    #[must_use]
    pub fn short_name(self) -> &'static str {
        let s: &'static str = self.into();
        s.strip_prefix(Self::CURIE_PREFIX).unwrap_or(s)
    }

    /// Returns the CBV 2.0 Web URI (e.g. `"https://ref.gs1.org/cbv/Comp-x"`).
    #[must_use]
    pub fn web_uri(self) -> String {
        format!("{}{}", Self::WEB_URI_PREFIX, self.short_name())
    }

    /// Parses a standard sensor component from CURIE, Web URI, URN, or bare name.
    ///
    /// # Errors
    ///
    /// Returns [`strum::ParseError`] if `s` is not a recognized CBV sensor component.
    pub fn from_cbv_str(s: &str) -> Result<Self, strum::ParseError> {
        let normalized = normalize_cbv_input(
            s,
            Self::CURIE_PREFIX,
            &[Self::WEB_URI_PREFIX, Self::URN_PREFIX],
        );
        Self::from_str(&normalized)
    }
}

/// A sensor component (`component` field on [`crate::SensorReport`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SensorComponent {
    /// A standard CBV 2.0 sensor component.
    Standard(StandardSensorComponent),
    /// A custom component URI or CURIE.
    Custom(String),
}

impl_cbv_wrapper!(SensorComponent, StandardSensorComponent);

/// Common UN/CEFACT Recommendation 20 unit-of-measure codes for EPCIS quantities and sensors.
pub mod uom {
    /// Degrees Celsius (`°C`)
    pub const CELSIUS: &str = "CEL";
    /// Degrees Fahrenheit (`°F`)
    pub const FAHRENHEIT: &str = "FAH";
    /// Kelvin (`K`)
    pub const KELVIN: &str = "KEL";
    /// Percent (`%`), used for relative humidity and concentration
    pub const PERCENT: &str = "P1";
    /// Kilogram (`kg`)
    pub const KILOGRAM: &str = "KGM";
    /// Gram (`g`)
    pub const GRAM: &str = "GRM";
    /// Milligram (`mg`)
    pub const MILLIGRAM: &str = "MGM";
    /// Pound (`lb`)
    pub const POUND: &str = "LBR";
    /// Metre (`m`)
    pub const METRE: &str = "MTR";
    /// Centimetre (`cm`)
    pub const CENTIMETRE: &str = "CMT";
    /// Millimetre (`mm`)
    pub const MILLIMETRE: &str = "MMT";
    /// Litre (`l`)
    pub const LITRE: &str = "LTR";
    /// Millilitre (`ml`)
    pub const MILLILITRE: &str = "MLT";
    /// Cubic metre (`m³`)
    pub const CUBIC_METRE: &str = "MTQ";
    /// Pascal (`Pa`)
    pub const PASCAL: &str = "PAL";
    /// Kilopascal (`kPa`)
    pub const KILOPASCAL: &str = "KPA";
    /// Bar (`bar`)
    pub const BAR: &str = "BAR";
    /// Lux (`lx`)
    pub const LUX: &str = "LUX";
    /// Volt (`V`)
    pub const VOLT: &str = "VLT";
    /// Ampere (`A`)
    pub const AMPERE: &str = "AMP";
    /// Watt (`W`)
    pub const WATT: &str = "WTT";
    /// Hertz (`Hz`)
    pub const HERTZ: &str = "HTZ";
    /// Second (`s`)
    pub const SECOND: &str = "SEC";
    /// Minute (`min`)
    pub const MINUTE: &str = "MIN";
    /// Hour (`h`)
    pub const HOUR: &str = "HUR";
    /// Angular degree (`°`)
    pub const DEGREE: &str = "DD";
    /// Parts per million (`ppm`)
    pub const PARTS_PER_MILLION: &str = "59";
    /// Each / single item (`EA`)
    pub const EACH: &str = "EA";
    /// Case (`CS`)
    pub const CASE: &str = "CS";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cbv_2_0_biz_steps_all_forms() {
        for (input, expected) in [
            (
                "urn:epcglobal:cbv:bizstep:sensor_reporting",
                StandardBizStep::SensorReporting,
            ),
            (
                "https://ref.gs1.org/cbv/BizStep-sampling",
                StandardBizStep::Sampling,
            ),
            (
                "cbv:BizStep-creating_class_instance",
                StandardBizStep::CreatingClassInstance,
            ),
            ("consigning", StandardBizStep::Consigning),
            ("cycle_counting", StandardBizStep::CycleCounting),
            ("dispensing", StandardBizStep::Dispensing),
            ("encoding", StandardBizStep::Encoding),
            ("replacing", StandardBizStep::Replacing),
            ("reserving", StandardBizStep::Reserving),
            ("retail_selling", StandardBizStep::RetailSelling),
            ("staging_outbound", StandardBizStep::StagingOutbound),
            ("stock_taking", StandardBizStep::StockTaking),
            ("void_shipping", StandardBizStep::VoidShipping),
        ] {
            let parsed = BizStep::from_str(input).unwrap();
            assert_eq!(parsed, BizStep::from(expected));
            assert_eq!(parsed.as_ref(), expected.as_ref());
            assert_eq!(parsed.to_string(), expected.as_ref());
        }

        assert_eq!(
            StandardBizStep::SensorReporting.short_name(),
            "sensor_reporting"
        );
        assert_eq!(
            StandardBizStep::SensorReporting.web_uri(),
            "https://ref.gs1.org/cbv/BizStep-sensor_reporting"
        );
    }

    #[test]
    fn test_cbv_2_0_dispositions_all_forms() {
        for (input, expected) in [
            (
                "urn:epcglobal:cbv:disp:available",
                StandardDisposition::Available,
            ),
            (
                "https://ref.gs1.org/cbv/Disp-conformant",
                StandardDisposition::Conformant,
            ),
            (
                "cbv:Disp-mismatch_quantity",
                StandardDisposition::MismatchQuantity,
            ),
            (
                "completeness_inferred",
                StandardDisposition::CompletenessInferred,
            ),
            (
                "completeness_verified",
                StandardDisposition::CompletenessVerified,
            ),
            ("mismatch_class", StandardDisposition::MismatchClass),
            ("mismatch_instance", StandardDisposition::MismatchInstance),
            ("needs_replacement", StandardDisposition::NeedsReplacement),
            ("non_conformant", StandardDisposition::NonConformant),
            ("non_sellable_other", StandardDisposition::NonSellableOther),
            (
                "partially_dispensed",
                StandardDisposition::PartiallyDispensed,
            ),
            ("reserved", StandardDisposition::Reserved),
            ("retail_sold", StandardDisposition::RetailSold),
            ("unavailable", StandardDisposition::Unavailable),
        ] {
            let parsed = Disposition::from_str(input).unwrap();
            assert_eq!(parsed, Disposition::from(expected));
            assert_eq!(parsed.as_ref(), expected.as_ref());
            assert_eq!(parsed.to_string(), expected.as_ref());
        }

        assert_eq!(
            StandardDisposition::MismatchQuantity.short_name(),
            "mismatch_quantity"
        );
        assert_eq!(
            StandardDisposition::MismatchQuantity.web_uri(),
            "https://ref.gs1.org/cbv/Disp-mismatch_quantity"
        );
    }

    #[test]
    fn test_cbv_2_0_btt_sdt_er_and_iot_enums() {
        let btt = BizTransactionType::from("https://ref.gs1.org/cbv/BTT-desadv");
        assert_eq!(
            btt,
            BizTransactionType::Standard(StandardBizTransactionType::Desadv)
        );
        assert_eq!(btt, "urn:epcglobal:cbv:btt:desadv");
        assert_eq!(btt, "desadv");

        let sdt = SourceDestType::from("cbv:SDT-owning_party");
        assert_eq!(
            sdt,
            SourceDestType::Standard(StandardSourceDestType::OwningParty)
        );
        assert_eq!(sdt.as_str(), "urn:epcglobal:cbv:sdt:owning_party");

        let er = ErrorReason::from("incorrect_data");
        assert_eq!(
            er,
            ErrorReason::Standard(StandardErrorReason::IncorrectData)
        );
        assert_eq!(er.as_str(), "urn:epcglobal:cbv:er:incorrect_data");

        let mt = MeasurementType::from("https://gs1.org/voc/Temperature");
        assert_eq!(
            mt,
            MeasurementType::Standard(StandardMeasurementType::Temperature)
        );
        assert_eq!(mt.as_str(), "gs1:Temperature");

        let alert = SensorAlert::from("ALARM_CONDITION");
        assert_eq!(
            alert,
            SensorAlert::Standard(StandardSensorAlert::AlarmCondition)
        );

        let comp = SensorComponent::from("https://ref.gs1.org/cbv/Comp-latitude");
        assert_eq!(
            comp,
            SensorComponent::Standard(StandardSensorComponent::Latitude)
        );
        assert_eq!(comp.as_str(), "cbv:Comp-latitude");

        assert_eq!(uom::CELSIUS, "CEL");
        assert_eq!(uom::PERCENT, "P1");
    }
}
