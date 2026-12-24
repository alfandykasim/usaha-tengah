//! Serial number. Serial = "UK1." + base64url(teks || tanda tangan Ed25519 64 byte),
//! teks = "v1|<nama usaha>|<YYYY-MM-DD berakhir>". Kunci privat hanya di komputer pemilik
//! aplikasi (alat `buat-serial` di crates/core); aplikasi dan server memeriksa dengan kunci publik.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};

/// Kunci publik pembuat serial (pasangan ~/.usahaku/serial-signing.key).
pub const PUBLIC_KEY: [u8; 32] = include!("license_pubkey.in");
pub const PREFIX: &str = "UK1.";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("Serial number tidak valid. Periksa lagi huruf & angkanya.")]
pub struct SerialError;

/// Teks serial → (nama, tanggal berakhir), bila tanda tangannya cocok dengan `key`.
pub fn parse_serial(serial: &str, key: &[u8; 32]) -> Result<(String, String), SerialError> {
    let s: String = serial.chars().filter(|c| !c.is_whitespace()).collect();
    let body = s.strip_prefix(PREFIX).ok_or(SerialError)?;
    let raw = B64.decode(body).map_err(|_| SerialError)?;
    if raw.len() <= 64 {
        return Err(SerialError);
    }
    let (text, sig) = raw.split_at(raw.len() - 64);
    let vk = VerifyingKey::from_bytes(key).map_err(|_| SerialError)?;
    let sig = Signature::from_slice(sig).map_err(|_| SerialError)?;
    vk.verify(text, &sig).map_err(|_| SerialError)?;
    let text = String::from_utf8_lossy(text);
    let parts: Vec<&str> = text.split('|').collect();
    match parts.as_slice() {
        ["v1", name, exp] if exp.len() == 10 => Ok((name.to_string(), exp.to_string())),
        _ => Err(SerialError),
    }
}

/// Susun serial dari kunci privat (dipakai alat pembuat serial & tes).
pub fn make_serial(name: &str, expires: &str, secret: &[u8; 32]) -> String {
    use ed25519_dalek::Signer;
    let text = format!("v1|{}|{expires}", name.replace('|', "/"));
    let sig = ed25519_dalek::SigningKey::from_bytes(secret).sign(text.as_bytes());
    format!("{PREFIX}{}", B64.encode([text.as_bytes(), &sig.to_bytes()].concat()))
}

#[cfg(test)]
mod tests {
    use super::*;
    const SK: [u8; 32] = [7; 32];
    fn pk() -> [u8; 32] {
        ed25519_dalek::SigningKey::from_bytes(&SK).verifying_key().to_bytes()
    }

    #[test]
    fn roundtrip_and_tamper() {
        let s = make_serial("Toko Ani", "2030-01-31", &SK);
        assert_eq!(parse_serial(&format!(" {s}\n"), &pk()).unwrap(), ("Toko Ani".into(), "2030-01-31".into()));
        let mut t = s.clone().into_bytes();
        let i = t.len() - 5;
        t[i] = if t[i] == b'A' { b'B' } else { b'A' };
        assert!(parse_serial(&String::from_utf8(t).unwrap(), &pk()).is_err());
        assert!(parse_serial(&s, &PUBLIC_KEY).is_err() || PUBLIC_KEY == pk());
        assert!(parse_serial("ABC", &pk()).is_err());
        assert!(parse_serial("UK1.", &pk()).is_err());
    }
}
