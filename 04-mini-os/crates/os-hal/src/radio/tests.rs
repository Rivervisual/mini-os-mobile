use super::config::{merge_saved_conf, new_network_block_for, parse_saved_blocks, render_conf};
use super::net::with_fallback_dns;
use super::*;


    #[test]
    fn test_fallback_dns_is_added_once() {
        let once = with_fallback_dns("nameserver 10.0.0.1\n").unwrap();
        assert_eq!(once, "nameserver 10.0.0.1\nnameserver 1.1.1.1\nnameserver 8.8.8.8\n");
        assert_eq!(with_fallback_dns(&once), None);
    }

    #[test]
    fn test_saved_conf_keeps_other_networks_and_reuses_password() {
        let a = merge_saved_conf("", "Rumah ", "rahasia123");
        let ab = merge_saved_conf(&a, "Kafe", "");
        let again = merge_saved_conf(&ab, "Rumah ", "");
        let blocks = parse_saved_blocks(&again);
        assert_eq!(blocks.len(), 2);
        let (ssid, lines) = &blocks[1];
        assert_eq!(ssid, "Rumah ");
        assert!(lines.contains(&"psk=\"rahasia123\"".to_string()));
        assert!(lines.contains(&"priority=3".to_string()));
    }

    #[test]
    fn test_saved_conf_replaces_password_and_escapes_quotes() {
        let a = merge_saved_conf("", "a\"b", "lama1234");
        let b = merge_saved_conf(&a, "a\"b", "baru1234");
        let blocks = parse_saved_blocks(&b);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].0, "a\"b");
        assert!(blocks[0].1.contains(&"psk=\"baru1234\"".to_string()));
    }

    #[test]
    fn test_render_conf_drops_forgotten_network() {
        let saved = merge_saved_conf(&merge_saved_conf("", "A", "sandi-aaaa"), "B", "sandi-bbbb");
        let mut blocks = parse_saved_blocks(&saved);
        blocks.retain(|(s, _)| s != "A");
        let conf = render_conf(blocks);
        assert!(!conf.contains("ssid=\"A\"") && conf.contains("ssid=\"B\""));
    }

    #[test]
    fn test_parse_nonempty_unique() {
        let raw = "HomeWiFi\n\nHomeWiFi\nOffice5G\n  \n";
        assert_eq!(parse_nonempty_unique(raw), vec!["HomeWiFi", "Office5G"]);
    }

    #[test]
    fn test_parse_iw_scan_filters_garbage_and_preserves_trailing_space() {
        let raw = "\
BSS fe:1b:00:06:ac:65(on wlan0)
\tsignal: -87.00 dBm
\tSSID: \\x00\\x00\\x00\\x00
BSS fe:1b:40:67:6a:60(on wlan0)
\tsignal: -79.00 dBm
\tSSID: <invalid: 61 bytes: 16 01 00 11>
BSS aa:bb:cc:dd:ee:01(on wlan0)
\tsignal: -55.00 dBm
\tRSN: version 1
\tSSID: Rivervisual 
BSS aa:bb:cc:dd:ee:02(on wlan0)
\tsignal: -72.00 dBm
\tSSID: Rivervisual 
";
        let nets = parse_iw_scan(raw);
        assert_eq!(nets.len(), 1);
        assert_eq!(nets[0].ssid, "Rivervisual ");
        assert_eq!(nets[0].signal_dbm, -55);
        assert!(nets[0].secured);
    }

    #[test]
    fn test_parse_wpa_scan_results_filters_hidden_and_sorts() {
        let raw = "\
bssid / frequency / signal level / flags / ssid
fe:1b:60:05:89:18\t2412\t-86\t[SAE-H2E][WEP][IBSS]\t\\x00\\x00\\x00\\x00
aa:11:22:33:44:55\t2437\t-70\t[ESS]\tGuestNet
aa:11:22:33:44:66\t2462\t-48\t[WPA2-PSK-CCMP][ESS]\tHome5G
";
        let nets = parse_wpa_scan_results(raw);
        assert_eq!(nets.len(), 2);
        assert_eq!(nets[0].ssid, "Home5G");
        assert!(nets[0].secured);
        assert_eq!(nets[1].ssid, "GuestNet");
        assert!(!nets[1].secured);
    }

    #[test]
    fn test_pmf_workaround_only_for_wcnss() {
        let wcnss = new_network_block_for("Rumah", "rahasia123", true);
        assert!(wcnss.contains(&"key_mgmt=WPA-PSK".to_string()));
        assert!(wcnss.contains(&"ieee80211w=0".to_string()));

        let generic = new_network_block_for("Rumah", "rahasia123", false);
        assert!(!generic.contains(&"ieee80211w=0".to_string()));
        assert!(generic.contains(&"key_mgmt=WPA-PSK SAE".to_string()));
    }
