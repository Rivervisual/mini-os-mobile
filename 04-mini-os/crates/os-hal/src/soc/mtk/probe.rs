//! Probe node hardware read-only khusus MediaTek (`mt6785` / `begonia` dan seri MTK lainnya).

use std::path::Path;

pub fn has_mali_gpu() -> bool {
    Path::new("/dev/mali0").exists()
}

pub fn has_bt_node() -> bool {
    Path::new("/dev/stpbt").exists()
}

pub fn has_gnss_node() -> bool {
    Path::new("/dev/stpgps").exists()
}

pub fn has_fm_node() -> bool {
    Path::new("/dev/fm").exists()
}

pub fn is_modem_dev(name: &str) -> bool {
    name.starts_with("ttyC")
}

pub fn is_keys_input(lowercase_name: &str) -> bool {
    lowercase_name.contains("kpd")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_mtk_names() {
        assert!(is_modem_dev("ttyC0"));
        assert!(!is_modem_dev("smd7"));
        assert!(is_keys_input("mtk-kpd"));
        assert!(!is_keys_input("qpnp_pon"));
    }
}
