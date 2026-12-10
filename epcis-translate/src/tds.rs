//! GS1 Tag Data Standard (TDS 2.0) 96-bit UHF RFID binary & hex encoders/decoders.
//!
//! Operates completely without heap allocation (`#![no_std]` compatible) using bit-packed
//! 96-bit (`[u8; 12]` / `u128`) representations for `SGTIN-96`, `SSCC-96`, `SGLN-96`,
//! `GRAI-96`, and `GIAI-96`.

use crate::{
    Giai, Grai, ParseError, Sgln, Sgtin, Sscc, calculate_check_digit_parts, is_ascii_digits,
};
#[cfg(feature = "alloc")]
use alloc::string::String;
use core::fmt;

const HEADER_SGTIN_96: u8 = 0x30;
const HEADER_SSCC_96: u8 = 0x31;
const HEADER_SGLN_96: u8 = 0x32;
const HEADER_GRAI_96: u8 = 0x33;
const HEADER_GIAI_96: u8 = 0x34;

/// `(company_prefix_bits, company_prefix_digits, item_or_ref_bits, item_or_ref_digits)`
type PartitionRow = (u8, u8, u8, u8);

const SGTIN_PARTITIONS: [PartitionRow; 7] = [
    (40, 12, 4, 1),
    (37, 11, 7, 2),
    (34, 10, 10, 3),
    (30, 9, 14, 4),
    (27, 8, 17, 5),
    (24, 7, 20, 6),
    (20, 6, 24, 7),
];

const SSCC_PARTITIONS: [PartitionRow; 7] = [
    (40, 12, 18, 5),
    (37, 11, 21, 6),
    (34, 10, 24, 7),
    (30, 9, 28, 8),
    (27, 8, 31, 9),
    (24, 7, 34, 10),
    (20, 6, 38, 11),
];

const SGLN_PARTITIONS: [PartitionRow; 7] = [
    (40, 12, 1, 0),
    (37, 11, 4, 1),
    (34, 10, 7, 2),
    (30, 9, 11, 3),
    (27, 8, 14, 4),
    (24, 7, 17, 5),
    (20, 6, 21, 6),
];

const GRAI_PARTITIONS: [PartitionRow; 7] = [
    (40, 12, 4, 0),
    (37, 11, 7, 1),
    (34, 10, 10, 2),
    (30, 9, 14, 3),
    (27, 8, 17, 4),
    (24, 7, 20, 5),
    (20, 6, 24, 6),
];

const GIAI_PARTITIONS: [PartitionRow; 7] = [
    (40, 12, 42, 12),
    (37, 11, 45, 13),
    (34, 10, 48, 14),
    (30, 9, 52, 15),
    (27, 8, 55, 16),
    (24, 7, 58, 17),
    (20, 6, 62, 18),
];

/// Decoded GS1 TDS 96-bit UHF RFID EPC tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tds96 {
    /// SGTIN-96 (`0x30`)
    Sgtin96 {
        /// 3-bit filter value (0..=7)
        filter: u8,
        /// 3-bit partition index (0..=6)
        partition: u8,
        /// Numeric GS1 Company Prefix
        company_prefix: u64,
        /// Indicator + Item Reference combined decimal value
        indicator_and_item_ref: u64,
        /// 38-bit numeric serial number
        serial: u64,
    },
    /// SSCC-96 (`0x31`)
    Sscc96 {
        /// 3-bit filter value (0..=7)
        filter: u8,
        /// 3-bit partition index (0..=6)
        partition: u8,
        /// Numeric GS1 Company Prefix
        company_prefix: u64,
        /// Extension digit + Serial Reference combined decimal value
        ext_and_serial_ref: u64,
    },
    /// SGLN-96 (`0x32`)
    Sgln96 {
        /// 3-bit filter value (0..=7)
        filter: u8,
        /// 3-bit partition index (0..=6)
        partition: u8,
        /// Numeric GS1 Company Prefix
        company_prefix: u64,
        /// Location Reference decimal value
        location_reference: u64,
        /// 41-bit numeric extension
        extension: u64,
    },
    /// GRAI-96 (`0x33`)
    Grai96 {
        /// 3-bit filter value (0..=7)
        filter: u8,
        /// 3-bit partition index (0..=6)
        partition: u8,
        /// Numeric GS1 Company Prefix
        company_prefix: u64,
        /// Asset Type decimal value
        asset_type: u64,
        /// 38-bit numeric serial number
        serial: u64,
    },
    /// GIAI-96 (`0x34`)
    Giai96 {
        /// 3-bit filter value (0..=7)
        filter: u8,
        /// 3-bit partition index (0..=6)
        partition: u8,
        /// Numeric GS1 Company Prefix
        company_prefix: u64,
        /// Numeric Individual Asset Reference
        individual_asset_reference: u64,
    },
}

fn pow10_u64(exp: u8) -> Result<u64, ParseError> {
    10_u64
        .checked_pow(u32::from(exp))
        .ok_or(ParseError::InvalidFormat)
}

fn mask_u128(bits: u8) -> u128 {
    if bits >= 128 {
        u128::MAX
    } else {
        (1_u128 << bits) - 1
    }
}

fn extract_u64(word: u128, shift: u8, bits: u8) -> u64 {
    debug_assert!(bits <= 64);
    u64::try_from((word >> shift) & mask_u128(bits)).unwrap_or(0)
}

fn extract_u8(word: u128, shift: u8, bits: u8) -> u8 {
    debug_assert!(bits <= 8);
    u8::try_from((word >> shift) & mask_u128(bits)).unwrap_or(0)
}

fn parse_decimal_u64(s: &str) -> Result<u64, ParseError> {
    if !is_ascii_digits(s) {
        return Err(ParseError::InvalidFormat);
    }
    s.parse::<u64>().map_err(|_| ParseError::InvalidFormat)
}

fn partition_for_cp_len(cp_len: usize) -> Result<u8, ParseError> {
    match cp_len {
        12 => Ok(0),
        11 => Ok(1),
        10 => Ok(2),
        9 => Ok(3),
        8 => Ok(4),
        7 => Ok(5),
        6 => Ok(6),
        _ => Err(ParseError::InvalidFormat),
    }
}

fn format_zero_padded(f: &mut impl fmt::Write, val: u64, width: u8) -> fmt::Result {
    if width == 0 {
        return Ok(());
    }
    let w = usize::from(width);
    write!(f, "{val:0w$}")
}

fn format_padded_buf(val: u64, width: u8, buf: &mut [u8; 20]) -> &str {
    let w = usize::from(width);
    let mut n = val;
    for i in (0..w).rev() {
        buf[i] = b'0' + u8::try_from(n % 10).unwrap_or(0);
        n /= 10;
    }
    core::str::from_utf8(&buf[..w]).unwrap_or("")
}

impl Tds96 {
    /// Decodes a 12-byte (96-bit) big-endian RFID EPC payload.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] if the header, partition, or encoded field bounds are invalid.
    #[allow(clippy::too_many_lines)]
    pub fn from_bytes(bytes: [u8; 12]) -> Result<Self, ParseError> {
        let mut buf = [0_u8; 16];
        buf[4..16].copy_from_slice(&bytes);
        let word = u128::from_be_bytes(buf);

        let header = extract_u8(word, 88, 8);
        let filter = extract_u8(word, 85, 3);
        let partition = extract_u8(word, 82, 3);
        if partition > 6 {
            return Err(ParseError::InvalidFormat);
        }
        let idx = usize::from(partition);

        match header {
            HEADER_SGTIN_96 => {
                let (m_bits, l_digits, n_bits, k_digits) = SGTIN_PARTITIONS[idx];
                let cp_shift = 82 - m_bits;
                let ref_shift = cp_shift - n_bits;
                let company_prefix = extract_u64(word, cp_shift, m_bits);
                let indicator_and_item_ref = extract_u64(word, ref_shift, n_bits);
                let serial = extract_u64(word, 0, 38);
                if company_prefix >= pow10_u64(l_digits)?
                    || indicator_and_item_ref >= pow10_u64(k_digits)?
                {
                    return Err(ParseError::InvalidFormat);
                }
                Ok(Self::Sgtin96 {
                    filter,
                    partition,
                    company_prefix,
                    indicator_and_item_ref,
                    serial,
                })
            }
            HEADER_SSCC_96 => {
                let (m_bits, l_digits, n_bits, k_digits) = SSCC_PARTITIONS[idx];
                let cp_shift = 82 - m_bits;
                let ref_shift = cp_shift - n_bits;
                let company_prefix = extract_u64(word, cp_shift, m_bits);
                let ext_and_serial_ref = extract_u64(word, ref_shift, n_bits);
                let reserved = extract_u64(word, 0, 24);
                if reserved != 0
                    || company_prefix >= pow10_u64(l_digits)?
                    || ext_and_serial_ref >= pow10_u64(k_digits)?
                {
                    return Err(ParseError::InvalidFormat);
                }
                Ok(Self::Sscc96 {
                    filter,
                    partition,
                    company_prefix,
                    ext_and_serial_ref,
                })
            }
            HEADER_SGLN_96 => {
                let (m_bits, l_digits, n_bits, k_digits) = SGLN_PARTITIONS[idx];
                let cp_shift = 82 - m_bits;
                let ref_shift = cp_shift - n_bits;
                let company_prefix = extract_u64(word, cp_shift, m_bits);
                let location_reference = extract_u64(word, ref_shift, n_bits);
                let extension = extract_u64(word, 0, 41);
                if company_prefix >= pow10_u64(l_digits)?
                    || location_reference >= pow10_u64(k_digits)?
                {
                    return Err(ParseError::InvalidFormat);
                }
                Ok(Self::Sgln96 {
                    filter,
                    partition,
                    company_prefix,
                    location_reference,
                    extension,
                })
            }
            HEADER_GRAI_96 => {
                let (m_bits, l_digits, n_bits, k_digits) = GRAI_PARTITIONS[idx];
                let cp_shift = 82 - m_bits;
                let ref_shift = cp_shift - n_bits;
                let company_prefix = extract_u64(word, cp_shift, m_bits);
                let asset_type = extract_u64(word, ref_shift, n_bits);
                let serial = extract_u64(word, 0, 38);
                if company_prefix >= pow10_u64(l_digits)? || asset_type >= pow10_u64(k_digits)? {
                    return Err(ParseError::InvalidFormat);
                }
                Ok(Self::Grai96 {
                    filter,
                    partition,
                    company_prefix,
                    asset_type,
                    serial,
                })
            }
            HEADER_GIAI_96 => {
                let (m_bits, l_digits, n_bits, k_max_digits) = GIAI_PARTITIONS[idx];
                let cp_shift = 82 - m_bits;
                let company_prefix = extract_u64(word, cp_shift, m_bits);
                let individual_asset_reference = extract_u64(word, 0, n_bits);
                if company_prefix >= pow10_u64(l_digits)?
                    || individual_asset_reference >= pow10_u64(k_max_digits)?
                {
                    return Err(ParseError::InvalidFormat);
                }
                Ok(Self::Giai96 {
                    filter,
                    partition,
                    company_prefix,
                    individual_asset_reference,
                })
            }
            _ => Err(ParseError::InvalidPrefix),
        }
    }

    /// Decodes a 24-character hexadecimal RFID EPC string (case-insensitive, optional `0x` prefix).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] if `hex` is not 24 valid hex characters or fails TDS validation.
    pub fn from_hex(hex: &str) -> Result<Self, ParseError> {
        let s = hex
            .strip_prefix("0x")
            .or_else(|| hex.strip_prefix("0X"))
            .unwrap_or(hex);
        let b = s.as_bytes();
        if b.len() != 24 {
            return Err(ParseError::InvalidFormat);
        }
        let mut bytes = [0_u8; 12];
        for i in 0..12 {
            let hi = hex_nibble(b[i * 2])?;
            let lo = hex_nibble(b[i * 2 + 1])?;
            bytes[i] = (hi << 4) | lo;
        }
        Self::from_bytes(bytes)
    }

    /// Encodes an [`Sgtin`] into an SGTIN-96 tag with the given 3-bit `filter` (`0..=7`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] if `filter > 7`, the company prefix length is not `6..=12`,
    /// or the serial number is not a 38-bit unsigned decimal integer.
    pub fn encode_sgtin96(filter: u8, sgtin: Sgtin<'_>) -> Result<Self, ParseError> {
        if filter > 7 {
            return Err(ParseError::InvalidFormat);
        }
        let partition = partition_for_cp_len(sgtin.company_prefix.len())?;
        let (_, _, _, k_digits) = SGTIN_PARTITIONS[usize::from(partition)];
        if 1 + sgtin.item_ref.len() != usize::from(k_digits) {
            return Err(ParseError::InvalidFormat);
        }
        let company_prefix = parse_decimal_u64(sgtin.company_prefix)?;
        let indicator = parse_decimal_u64(sgtin.indicator)?;
        let item_ref = if sgtin.item_ref.is_empty() {
            0
        } else {
            parse_decimal_u64(sgtin.item_ref)?
        };
        let indicator_and_item_ref = indicator
            .checked_mul(pow10_u64(k_digits - 1)?)
            .and_then(|v| v.checked_add(item_ref))
            .ok_or(ParseError::InvalidFormat)?;
        let serial = parse_decimal_u64(sgtin.serial_number)?;
        if serial >= (1_u64 << 38) {
            return Err(ParseError::InvalidFormat);
        }
        Ok(Self::Sgtin96 {
            filter,
            partition,
            company_prefix,
            indicator_and_item_ref,
            serial,
        })
    }

    /// Encodes an [`Sscc`] into an SSCC-96 tag with the given 3-bit `filter` (`0..=7`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] if `filter > 7` or the company prefix/serial reference lengths do not fit SSCC-96.
    pub fn encode_sscc96(filter: u8, sscc: Sscc<'_>) -> Result<Self, ParseError> {
        if filter > 7 {
            return Err(ParseError::InvalidFormat);
        }
        let partition = partition_for_cp_len(sscc.company_prefix.len())?;
        let (_, _, _, k_digits) = SSCC_PARTITIONS[usize::from(partition)];
        if 1 + sscc.serial_ref.len() != usize::from(k_digits) {
            return Err(ParseError::InvalidFormat);
        }
        let company_prefix = parse_decimal_u64(sscc.company_prefix)?;
        let ext = parse_decimal_u64(sscc.extension_digit)?;
        let serial_ref = parse_decimal_u64(sscc.serial_ref)?;
        let ext_and_serial_ref = ext
            .checked_mul(pow10_u64(k_digits - 1)?)
            .and_then(|v| v.checked_add(serial_ref))
            .ok_or(ParseError::InvalidFormat)?;
        Ok(Self::Sscc96 {
            filter,
            partition,
            company_prefix,
            ext_and_serial_ref,
        })
    }

    /// Encodes an [`Sgln`] into an SGLN-96 tag with the given 3-bit `filter` (`0..=7`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] if `filter > 7` or fields exceed SGLN-96 bit widths.
    pub fn encode_sgln96(filter: u8, sgln: Sgln<'_>) -> Result<Self, ParseError> {
        if filter > 7 {
            return Err(ParseError::InvalidFormat);
        }
        let partition = partition_for_cp_len(sgln.company_prefix.len())?;
        let (_, _, _, k_digits) = SGLN_PARTITIONS[usize::from(partition)];
        if sgln.location_reference.len() != usize::from(k_digits) {
            return Err(ParseError::InvalidFormat);
        }
        let company_prefix = parse_decimal_u64(sgln.company_prefix)?;
        let location_reference = if k_digits == 0 {
            0
        } else {
            parse_decimal_u64(sgln.location_reference)?
        };
        let extension = parse_decimal_u64(sgln.extension)?;
        if extension >= (1_u64 << 41) {
            return Err(ParseError::InvalidFormat);
        }
        Ok(Self::Sgln96 {
            filter,
            partition,
            company_prefix,
            location_reference,
            extension,
        })
    }

    /// Encodes a [`Grai`] into a GRAI-96 tag with the given 3-bit `filter` (`0..=7`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] if `filter > 7` or fields exceed GRAI-96 bit widths.
    pub fn encode_grai96(filter: u8, grai: Grai<'_>) -> Result<Self, ParseError> {
        if filter > 7 {
            return Err(ParseError::InvalidFormat);
        }
        let partition = partition_for_cp_len(grai.company_prefix.len())?;
        let (_, _, _, k_digits) = GRAI_PARTITIONS[usize::from(partition)];
        if grai.asset_type.len() != usize::from(k_digits) {
            return Err(ParseError::InvalidFormat);
        }
        let company_prefix = parse_decimal_u64(grai.company_prefix)?;
        let asset_type = if k_digits == 0 {
            0
        } else {
            parse_decimal_u64(grai.asset_type)?
        };
        let serial = parse_decimal_u64(grai.serial_number)?;
        if serial >= (1_u64 << 38) {
            return Err(ParseError::InvalidFormat);
        }
        Ok(Self::Grai96 {
            filter,
            partition,
            company_prefix,
            asset_type,
            serial,
        })
    }

    /// Encodes a [`Giai`] into a GIAI-96 tag with the given 3-bit `filter` (`0..=7`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] if `filter > 7` or fields exceed GIAI-96 bit widths.
    pub fn encode_giai96(filter: u8, giai: Giai<'_>) -> Result<Self, ParseError> {
        if filter > 7 {
            return Err(ParseError::InvalidFormat);
        }
        let partition = partition_for_cp_len(giai.company_prefix.len())?;
        let (_, _, n_bits, k_max_digits) = GIAI_PARTITIONS[usize::from(partition)];
        let company_prefix = parse_decimal_u64(giai.company_prefix)?;
        let individual_asset_reference = parse_decimal_u64(giai.individual_asset_reference)?;
        if u128::from(individual_asset_reference) >= (1_u128 << n_bits)
            || individual_asset_reference >= pow10_u64(k_max_digits)?
        {
            return Err(ParseError::InvalidFormat);
        }
        Ok(Self::Giai96 {
            filter,
            partition,
            company_prefix,
            individual_asset_reference,
        })
    }

    /// Encodes the tag into its 12-byte big-endian binary representation.
    #[must_use]
    pub fn to_bytes(&self) -> [u8; 12] {
        let word: u128 = match *self {
            Self::Sgtin96 {
                filter,
                partition,
                company_prefix,
                indicator_and_item_ref,
                serial,
            } => {
                let (m_bits, _, n_bits, _) = SGTIN_PARTITIONS[usize::from(partition)];
                let cp_shift = 82 - m_bits;
                let ref_shift = cp_shift - n_bits;
                (u128::from(HEADER_SGTIN_96) << 88)
                    | (u128::from(filter & 0x7) << 85)
                    | (u128::from(partition & 0x7) << 82)
                    | (u128::from(company_prefix) << cp_shift)
                    | (u128::from(indicator_and_item_ref) << ref_shift)
                    | u128::from(serial)
            }
            Self::Sscc96 {
                filter,
                partition,
                company_prefix,
                ext_and_serial_ref,
            } => {
                let (m_bits, _, n_bits, _) = SSCC_PARTITIONS[usize::from(partition)];
                let cp_shift = 82 - m_bits;
                let ref_shift = cp_shift - n_bits;
                (u128::from(HEADER_SSCC_96) << 88)
                    | (u128::from(filter & 0x7) << 85)
                    | (u128::from(partition & 0x7) << 82)
                    | (u128::from(company_prefix) << cp_shift)
                    | (u128::from(ext_and_serial_ref) << ref_shift)
            }
            Self::Sgln96 {
                filter,
                partition,
                company_prefix,
                location_reference,
                extension,
            } => {
                let (m_bits, _, n_bits, _) = SGLN_PARTITIONS[usize::from(partition)];
                let cp_shift = 82 - m_bits;
                let ref_shift = cp_shift - n_bits;
                (u128::from(HEADER_SGLN_96) << 88)
                    | (u128::from(filter & 0x7) << 85)
                    | (u128::from(partition & 0x7) << 82)
                    | (u128::from(company_prefix) << cp_shift)
                    | (u128::from(location_reference) << ref_shift)
                    | u128::from(extension)
            }
            Self::Grai96 {
                filter,
                partition,
                company_prefix,
                asset_type,
                serial,
            } => {
                let (m_bits, _, n_bits, _) = GRAI_PARTITIONS[usize::from(partition)];
                let cp_shift = 82 - m_bits;
                let ref_shift = cp_shift - n_bits;
                (u128::from(HEADER_GRAI_96) << 88)
                    | (u128::from(filter & 0x7) << 85)
                    | (u128::from(partition & 0x7) << 82)
                    | (u128::from(company_prefix) << cp_shift)
                    | (u128::from(asset_type) << ref_shift)
                    | u128::from(serial)
            }
            Self::Giai96 {
                filter,
                partition,
                company_prefix,
                individual_asset_reference,
            } => {
                let (m_bits, _, _, _) = GIAI_PARTITIONS[usize::from(partition)];
                let cp_shift = 82 - m_bits;
                (u128::from(HEADER_GIAI_96) << 88)
                    | (u128::from(filter & 0x7) << 85)
                    | (u128::from(partition & 0x7) << 82)
                    | (u128::from(company_prefix) << cp_shift)
                    | u128::from(individual_asset_reference)
            }
        };
        let be = word.to_be_bytes();
        let mut out = [0_u8; 12];
        out.copy_from_slice(&be[4..16]);
        out
    }

    /// Writes the 24-character uppercase hexadecimal RFID EPC payload without allocation.
    ///
    /// # Errors
    ///
    /// Returns [`core::fmt::Error`] if writing to `f` fails.
    pub fn write_hex(&self, f: &mut impl fmt::Write) -> fmt::Result {
        for b in self.to_bytes() {
            write!(f, "{b:02X}")?;
        }
        Ok(())
    }

    /// Writes the pure-identity EPC URN to `f` without allocation.
    ///
    /// # Errors
    ///
    /// Returns [`core::fmt::Error`] if writing to `f` fails.
    pub fn write_urn(&self, f: &mut impl fmt::Write) -> fmt::Result {
        match *self {
            Self::Sgtin96 {
                partition,
                company_prefix,
                indicator_and_item_ref,
                serial,
                ..
            } => {
                let (_, l_digits, _, k_digits) = SGTIN_PARTITIONS[usize::from(partition)];
                f.write_str("urn:epc:id:sgtin:")?;
                format_zero_padded(f, company_prefix, l_digits)?;
                f.write_char('.')?;
                format_zero_padded(f, indicator_and_item_ref, k_digits)?;
                write!(f, ".{serial}")
            }
            Self::Sscc96 {
                partition,
                company_prefix,
                ext_and_serial_ref,
                ..
            } => {
                let (_, l_digits, _, k_digits) = SSCC_PARTITIONS[usize::from(partition)];
                f.write_str("urn:epc:id:sscc:")?;
                format_zero_padded(f, company_prefix, l_digits)?;
                f.write_char('.')?;
                format_zero_padded(f, ext_and_serial_ref, k_digits)
            }
            Self::Sgln96 {
                partition,
                company_prefix,
                location_reference,
                extension,
                ..
            } => {
                let (_, l_digits, _, k_digits) = SGLN_PARTITIONS[usize::from(partition)];
                f.write_str("urn:epc:id:sgln:")?;
                format_zero_padded(f, company_prefix, l_digits)?;
                f.write_char('.')?;
                format_zero_padded(f, location_reference, k_digits)?;
                write!(f, ".{extension}")
            }
            Self::Grai96 {
                partition,
                company_prefix,
                asset_type,
                serial,
                ..
            } => {
                let (_, l_digits, _, k_digits) = GRAI_PARTITIONS[usize::from(partition)];
                f.write_str("urn:epc:id:grai:")?;
                format_zero_padded(f, company_prefix, l_digits)?;
                f.write_char('.')?;
                format_zero_padded(f, asset_type, k_digits)?;
                write!(f, ".{serial}")
            }
            Self::Giai96 {
                partition,
                company_prefix,
                individual_asset_reference,
                ..
            } => {
                let (_, l_digits, _, _) = GIAI_PARTITIONS[usize::from(partition)];
                f.write_str("urn:epc:id:giai:")?;
                format_zero_padded(f, company_prefix, l_digits)?;
                write!(f, ".{individual_asset_reference}")
            }
        }
    }

    /// Writes the GS1 Digital Link URL to `f` without allocation.
    ///
    /// # Errors
    ///
    /// Returns [`core::fmt::Error`] if writing to `f` fails.
    pub fn write_digital_link(&self, base_url: &str, f: &mut impl fmt::Write) -> fmt::Result {
        let base = base_url.trim_end_matches('/');
        let mut cp_buf = [0_u8; 20];
        let mut ref_buf = [0_u8; 20];
        match *self {
            Self::Sgtin96 {
                partition,
                company_prefix,
                indicator_and_item_ref,
                serial,
                ..
            } => {
                let (_, l_digits, _, k_digits) = SGTIN_PARTITIONS[usize::from(partition)];
                let cp = format_padded_buf(company_prefix, l_digits, &mut cp_buf);
                let ind_ref = format_padded_buf(indicator_and_item_ref, k_digits, &mut ref_buf);
                let indicator = &ind_ref[..1];
                let item_ref = &ind_ref[1..];
                let cd = calculate_check_digit_parts(&[indicator, cp, item_ref]);
                write!(f, "{base}/01/{indicator}{cp}{item_ref}{cd}/21/{serial}")
            }
            Self::Sscc96 {
                partition,
                company_prefix,
                ext_and_serial_ref,
                ..
            } => {
                let (_, l_digits, _, k_digits) = SSCC_PARTITIONS[usize::from(partition)];
                let cp = format_padded_buf(company_prefix, l_digits, &mut cp_buf);
                let ext_ref = format_padded_buf(ext_and_serial_ref, k_digits, &mut ref_buf);
                let ext = &ext_ref[..1];
                let serial_ref = &ext_ref[1..];
                let cd = calculate_check_digit_parts(&[ext, cp, serial_ref]);
                write!(f, "{base}/00/{ext}{cp}{serial_ref}{cd}")
            }
            Self::Sgln96 {
                partition,
                company_prefix,
                location_reference,
                extension,
                ..
            } => {
                let (_, l_digits, _, k_digits) = SGLN_PARTITIONS[usize::from(partition)];
                let cp = format_padded_buf(company_prefix, l_digits, &mut cp_buf);
                let loc = format_padded_buf(location_reference, k_digits, &mut ref_buf);
                let cd = calculate_check_digit_parts(&[cp, loc]);
                if extension == 0 {
                    write!(f, "{base}/414/{cp}{loc}{cd}")
                } else {
                    write!(f, "{base}/414/{cp}{loc}{cd}/254/{extension}")
                }
            }
            Self::Grai96 {
                partition,
                company_prefix,
                asset_type,
                serial,
                ..
            } => {
                let (_, l_digits, _, k_digits) = GRAI_PARTITIONS[usize::from(partition)];
                let cp = format_padded_buf(company_prefix, l_digits, &mut cp_buf);
                let asset = format_padded_buf(asset_type, k_digits, &mut ref_buf);
                let cd = calculate_check_digit_parts(&["0", cp, asset]);
                write!(f, "{base}/8003/0{cp}{asset}{cd}{serial}")
            }
            Self::Giai96 {
                partition,
                company_prefix,
                individual_asset_reference,
                ..
            } => {
                let (_, l_digits, _, _) = GIAI_PARTITIONS[usize::from(partition)];
                let cp = format_padded_buf(company_prefix, l_digits, &mut cp_buf);
                write!(f, "{base}/8004/{cp}{individual_asset_reference}")
            }
        }
    }

    /// Converts the decoded tag to a 24-character uppercase hexadecimal string.
    #[cfg(feature = "alloc")]
    #[must_use]
    pub fn to_hex(&self) -> String {
        let mut s = String::with_capacity(24);
        let _ = self.write_hex(&mut s);
        s
    }

    /// Converts the decoded tag to its pure-identity EPC URN string.
    #[cfg(feature = "alloc")]
    #[must_use]
    pub fn to_urn(&self) -> String {
        let mut s = String::new();
        let _ = self.write_urn(&mut s);
        s
    }

    /// Converts the decoded tag to a GS1 Digital Link URL string.
    #[cfg(feature = "alloc")]
    #[must_use]
    pub fn to_digital_link(&self, base_url: &str) -> String {
        let mut s = String::new();
        let _ = self.write_digital_link(base_url, &mut s);
        s
    }
}

impl fmt::Display for Tds96 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_urn(f)
    }
}

fn hex_nibble(b: u8) -> Result<u8, ParseError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(ParseError::InvalidFormat),
    }
}
