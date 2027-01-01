//! Backend awal `ModemPort` untuk MediaTek CCCI (`/dev/ttyC*`, `ccmni*`).
//! Fokus saat ini: pembacaan status read-only (probe node + parser respons AT standar)
//! tanpa memblok UI (`os-ui`) dan tanpa menyentuh jalur render.

use crate::ports::{ModemPort, ModemSnapshot, PortError, RatType, SimState};

/// Parse respons `AT+CPIN?` ke `SimState`.
pub fn parse_cpin_response(resp: &str) -> SimState {
    if resp.contains("READY") {
        SimState::Ready
    } else if resp.contains("SIM PIN") || resp.contains("SIM PUK") {
        SimState::LockedPin
    } else if resp.contains("NOT INSERTED") || resp.contains("ERROR") {
        SimState::Absent
    } else {
        SimState::Error
    }
}

/// Konversi nilai RSSI dari `AT+CSQ` (`0..=31`, `99` = tidak diketahui) ke `(dBm, bar 0..=4)`.
pub fn parse_csq_rssi(resp: &str) -> (Option<i32>, u8) {
    let Some(pos) = resp.find("+CSQ:") else {
        return (None, 0);
    };
    let after = resp[pos + 5..].trim();
    let Some(first) = after.split(',').next() else {
        return (None, 0);
    };
    let Ok(rssi) = first.trim().parse::<i32>() else {
        return (None, 0);
    };
    if !(0..=31).contains(&rssi) {
        return (None, 0);
    }
    let dbm = -113 + (rssi * 2);
    let bars = match dbm {
        d if d >= -85 => 4,
        d if d >= -95 => 3,
        d if d >= -105 => 2,
        d if d >= -112 => 1,
        _ => 0,
    };
    (Some(dbm), bars)
}

/// Parse nama operator dari respons `AT+COPS?` (contoh: `+COPS: 0,0,"Telkomsel",7`).
pub fn parse_cops_response(resp: &str) -> (Option<String>, RatType) {
    let Some(pos) = resp.find("+COPS:") else {
        return (None, RatType::Unknown);
    };
    let line = resp[pos + 6..].lines().next().unwrap_or("").trim();
    let parts: Vec<&str> = line.split(',').collect();
    let operator = parts
        .get(2)
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty());
    let rat = match parts.get(3).and_then(|s| s.trim().parse::<u8>().ok()) {
        Some(0 | 1 | 3) => RatType::Gsm2G,
        Some(2 | 4 | 5 | 6) => RatType::Umts3G,
        Some(7) => RatType::Lte4G,
        Some(11 | 12 | 13) => RatType::Nr5G,
        _ => RatType::Unknown,
    };
    (operator, rat)
}

/// Implementasi `ModemPort` untuk MediaTek CCCI (`/dev/ttyC*`).
pub struct MtkModemPort {
    pub tty_path: String,
}

impl Default for MtkModemPort {
    fn default() -> Self {
        Self {
            tty_path: "/dev/ttyC0".into(),
        }
    }
}

impl ModemPort for MtkModemPort {
    fn snapshot(&self, slot: u8) -> Result<ModemSnapshot, PortError> {
        #[cfg(unix)]
        {
            if !std::path::Path::new(&self.tty_path).exists() {
                return Err(PortError::Absent);
            }
            // Saat ini belum mengirim AT langsung karena /dev/ttyC0 bisa dipakai modem/RIL lain;
            // kembalikan snapshot status awal yang aman sampai kepemilikan port CCCI ditetapkan.
            let _ = slot;
            Err(PortError::Unsupported("mtk_ccci_at_owner_pending"))
        }
        #[cfg(not(unix))]
        {
            let _ = slot;
            Err(PortError::Absent)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cpin_response() {
        assert_eq!(parse_cpin_response("+CPIN: READY\r\nOK"), SimState::Ready);
        assert_eq!(parse_cpin_response("+CPIN: SIM PIN\r\n"), SimState::LockedPin);
        assert_eq!(parse_cpin_response("+CME ERROR: 10"), SimState::Absent);
    }

    #[test]
    fn test_parse_csq_rssi() {
        assert_eq!(parse_csq_rssi("+CSQ: 20,99\r\nOK"), (Some(-73), 4));
        assert_eq!(parse_csq_rssi("+CSQ: 12,99\r\nOK"), (Some(-89), 3));
        assert_eq!(parse_csq_rssi("+CSQ: 99,99\r\nOK"), (None, 0));
    }

    #[test]
    fn test_parse_cops_response() {
        assert_eq!(
            parse_cops_response("+COPS: 0,0,\"Telkomsel\",7\r\nOK"),
            (Some("Telkomsel".into()), RatType::Lte4G)
        );
        assert_eq!(
            parse_cops_response("+COPS: 0,0,\"XL\",11\r\nOK"),
            (Some("XL".into()), RatType::Nr5G)
        );
    }
}
