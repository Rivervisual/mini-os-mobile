//! Probe node hardware read-only khusus Qualcomm Snapdragon (`msm8937` / `land` dan seri QCOM lainnya).

use std::path::Path;

pub fn has_kgsl_gpu() -> bool {
    Path::new("/dev/kgsl-3d0").exists()
}

pub fn has_wcnss_wlan() -> bool {
    Path::new("/sys/class/wcnss/wcnss_wlan/dev").exists()
}

pub fn is_modem_dev(name: &str) -> bool {
    name.starts_with("smd")
}

pub fn is_keys_input(lowercase_name: &str) -> bool {
    lowercase_name.contains("qpnp_pon")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_qcom_names() {
        assert!(is_modem_dev("smd7"));
        assert!(!is_modem_dev("ttyC0"));
        assert!(is_keys_input("qpnp_pon"));
        assert!(!is_keys_input("mtk-kpd"));
    }
}
