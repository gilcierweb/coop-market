//! Manual Pix BR Code (EMV MPM) payload generator.
//!
//! The cooperative can receive Pix without a payment service provider: the
//! operator configures the cooperative Pix key and the portal renders the
//! generated BR Code as a QR code. Confirmation is administrative (or arrives
//! later through the PSP webhook), so this module only builds the payload and
//! never performs a network call.
//!
//! Reference: Banco Central do Brasil, Manual de Padroes para Iniciacao do
//! Pix (BR Code). The implementation covers the static-merchant-with-amount
//! shape used by this application.

use crate::config::app_config::AppConfig;

/// Operator Pix settings used to build charges.
#[derive(Debug, Clone)]
pub struct PixSettings {
    pub key: String,
    pub merchant_name: String,
    pub merchant_city: String,
}

impl PixSettings {
    pub fn from_config(config: &AppConfig) -> Self {
        Self {
            key: config.pix_key.trim().to_string(),
            merchant_name: config.pix_merchant_name.clone(),
            merchant_city: config.pix_merchant_city.clone(),
        }
    }

    /// Empty keys make Pix placement fail before any order is persisted.
    pub fn is_configured(&self) -> bool {
        !self.key.is_empty()
    }
}

/// One Pix charge. `txid` must be 1 to 25 ASCII letters/digits; the order
/// pickup code satisfies that contract.
#[derive(Debug, Clone, Copy)]
pub struct PixCharge<'a> {
    pub key: &'a str,
    pub merchant_name: &'a str,
    pub merchant_city: &'a str,
    pub amount_cents: i64,
    pub txid: &'a str,
}

/// Builds the complete BR Code string, including the trailing CRC16 field.
pub fn build_br_code(charge: &PixCharge<'_>) -> Result<String, String> {
    let key = charge.key.trim();
    if key.is_empty() {
        return Err("pix key is not configured".to_string());
    }
    if charge.amount_cents <= 0 {
        return Err("pix charge amount must be positive".to_string());
    }
    let txid = sanitize_txid(charge.txid)?;
    let merchant_name = sanitize_ascii(charge.merchant_name, 25, "COOPERATIVA");
    let merchant_city = sanitize_ascii(charge.merchant_city, 15, "FORTALEZA");
    let amount = format_amount(charge.amount_cents);

    let gui = tlv("00", "br.gov.bcb.pix")?;
    let key_field = tlv("01", key)?;
    let merchant_account = tlv("26", &format!("{gui}{key_field}"))?;

    let txid_field = tlv("05", &txid)?;
    let additional_data = tlv("62", &txid_field)?;

    let payload = [
        tlv("00", "01")?,
        tlv("01", "12")?,
        merchant_account,
        tlv("52", "0000")?,
        tlv("53", "986")?,
        tlv("54", &amount)?,
        tlv("58", "BR")?,
        tlv("59", &merchant_name)?,
        tlv("60", &merchant_city)?,
        additional_data,
    ]
    .join("");

    // The CRC is computed over the payload plus the CRC field id and length,
    // but without the checksum itself.
    let crc_input = format!("{payload}6304");
    let checksum = crc16_ccitt_false(crc_input.as_bytes());
    Ok(format!("{crc_input}{checksum:04X}"))
}

/// Formats cents as the EMV amount string with two decimal places and no
/// thousands separator (1234 cents -> "12.34").
pub fn format_amount(amount_cents: i64) -> String {
    format!("{}.{:02}", amount_cents / 100, (amount_cents % 100).abs())
}

/// One EMV TLV field: two-digit id, two-digit byte length, value.
fn tlv(id: &str, value: &str) -> Result<String, String> {
    let length = value.len();
    if length > 99 {
        return Err(format!("EMV field {id} exceeds the 99-byte limit"));
    }
    Ok(format!("{id}{length:02}{value}"))
}

/// Maps the accented Latin characters common in Brazilian and Spanish
/// merchant names to their ASCII base, so "João" survives sanitizing as
/// "JOAO" instead of collapsing to "JOO". Characters outside the map pass
/// through and are filtered by the caller.
fn transliterate_ascii(character: char) -> char {
    match character {
        'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
        'Ç' => 'C',
        'Ñ' => 'N',
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'A',
        'é' | 'è' | 'ê' | 'ë' => 'E',
        'í' | 'ì' | 'î' | 'ï' => 'I',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'O',
        'ú' | 'ù' | 'û' | 'ü' => 'U',
        'ç' => 'C',
        'ñ' => 'N',
        other => other,
    }
}

/// Keeps the EMV fields ASCII (the BR Code length counts bytes), collapses
/// whitespace and enforces the field limit.
fn sanitize_ascii(value: &str, max_bytes: usize, fallback: &str) -> String {
    let mut cleaned = String::with_capacity(value.len());
    let mut previous_space = false;
    for character in value.chars() {
        let character = transliterate_ascii(character);
        if character.is_ascii_alphanumeric() {
            cleaned.push(character.to_ascii_uppercase());
            previous_space = false;
        } else if character.is_ascii_whitespace() && !previous_space && !cleaned.is_empty() {
            cleaned.push(' ');
            previous_space = true;
        }
    }
    let cleaned = cleaned.trim();
    let result = if cleaned.is_empty() {
        fallback
    } else {
        cleaned
    };
    result.chars().take(max_bytes).collect()
}

/// Validates the transaction id against the Pix rule `[A-Za-z0-9]{1,25}`.
fn sanitize_txid(txid: &str) -> Result<String, String> {
    let trimmed = txid.trim();
    if trimmed.is_empty() || trimmed.len() > 25 {
        return Err("pix txid must have between 1 and 25 characters".to_string());
    }
    if !trimmed
        .chars()
        .all(|character| character.is_ascii_alphanumeric())
    {
        return Err("pix txid must contain only letters and digits".to_string());
    }
    Ok(trimmed.to_ascii_uppercase())
}

/// CRC-16/CCITT-FALSE: polynomial 0x1021, initial value 0xFFFF, no reflection,
/// no final xor. This is the checksum the Pix BR Code requires.
pub fn crc16_ccitt_false(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for byte in data {
        crc ^= u16::from(*byte) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_the_standard_check_vector() {
        // CRC-16/CCITT-FALSE of the ASCII string "123456789" is 0x29B1.
        assert_eq!(crc16_ccitt_false(b"123456789"), 0x29B1);
    }

    #[test]
    fn formats_cents_with_two_decimals() {
        assert_eq!(format_amount(0), "0.00");
        assert_eq!(format_amount(5), "0.05");
        assert_eq!(format_amount(1234), "12.34");
        assert_eq!(format_amount(100_000), "1000.00");
    }

    #[test]
    fn builds_a_complete_payload_with_valid_checksum() {
        let payload = build_br_code(&PixCharge {
            key: "12345678901",
            merchant_name: "Cooperativa Teste",
            merchant_city: "Fortaleza",
            amount_cents: 2400,
            txid: "AB12CD34",
        })
        .expect("br code");

        assert!(payload.starts_with("000201"));
        // The BCB GUI value is lowercase by specification.
        assert!(payload.contains("0014br.gov.bcb.pix"));
        assert!(payload.contains("011112345678901"));
        assert!(payload.contains("540524.00"));
        assert!(payload.contains("5802BR"));
        assert!(payload.contains("5917COOPERATIVA TESTE"));
        assert!(payload.contains("6009FORTALEZA"));
        assert!(payload.contains("0508AB12CD34"));

        // The last four characters are the CRC over everything before them.
        let (body, checksum) = payload.split_at(payload.len() - 4);
        let expected = format!("{:04X}", crc16_ccitt_false(body.as_bytes()));
        assert_eq!(checksum, expected);
    }

    #[test]
    fn rejects_empty_key_non_positive_amount_and_bad_txid() {
        let base = PixCharge {
            key: "k",
            merchant_name: "C",
            merchant_city: "F",
            amount_cents: 100,
            txid: "TX1",
        };
        assert!(build_br_code(&PixCharge { key: "", ..base }).is_err());
        assert!(
            build_br_code(&PixCharge {
                amount_cents: 0,
                ..base
            })
            .is_err()
        );
        assert!(
            build_br_code(&PixCharge {
                txid: "has-dash",
                ..base
            })
            .is_err()
        );
        assert!(build_br_code(&PixCharge { txid: "", ..base }).is_err());
    }

    #[test]
    fn sanitizes_non_ascii_merchant_fields_and_truncates() {
        assert_eq!(
            sanitize_ascii("  Jose  da  Silva  ", 25, "X"),
            "JOSE DA SILVA"
        );
        assert_eq!(sanitize_ascii("!!!", 25, "COOP"), "COOP");
        let long = "A".repeat(40);
        assert_eq!(sanitize_ascii(&long, 25, "X").len(), 25);
    }

    #[test]
    fn transliterates_accented_merchant_names() {
        assert_eq!(sanitize_ascii("João", 25, "X"), "JOAO");
        assert_eq!(sanitize_ascii("Açaí", 25, "X"), "ACAI");
        assert_eq!(sanitize_ascii("Cooperativa Ñ", 25, "X"), "COOPERATIVA N");
    }
}
