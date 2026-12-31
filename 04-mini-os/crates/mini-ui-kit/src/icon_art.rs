//! Gambar ikon MINI OS di grid 24x24: sudut membulat, ujung garis bulat.
//! Tiap ikon: `body` bentuk tertutup (diisi), `detail` garis di atas badan (dilubangi pada
//! gaya Fill), `free` garis di luar badan. Ketiga gaya dirender dari sumber yang sama.

use crate::icons::MiniIcon;

pub(crate) struct Art {
    pub body: &'static str,
    pub detail: &'static str,
    pub free: &'static str,
}

const fn art(body: &'static str, detail: &'static str, free: &'static str) -> Art {
    Art { body, detail, free }
}

pub(crate) fn art_of(icon: MiniIcon) -> Art {
    match icon {
        MiniIcon::Phone => art(
            r#"<path d="M8.500 4l2 4.500-2 1.800c1.200 2.400 2.800 4 5.200 5.200l1.800-2 4.500 2v3a1.500 1.500 0 0 1-1.500 1.500C11 20 4 13 4 5.500A1.500 1.500 0 0 1 5.500 4z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Messages => art(
            r#"<path d="M6 4h12a3 3 0 0 1 3 3v7a3 3 0 0 1-3 3H10l-5 4v-4.300A3 3 0 0 1 3 14V7a3 3 0 0 1 3-3z"/>"#,
            r#"<path d="M8 9h8M8 12.500h5"/>"#,
            r#""#,
        ),
        MiniIcon::Mail => art(
            r#"<rect x="3" y="5" width="18" height="14" rx="2.5"/>"#,
            r#"<path d="M4 7.500l8 5.500 8-5.500"/>"#,
            r#""#,
        ),
        MiniIcon::Calendar => art(
            r#"<rect x="3" y="5" width="18" height="16" rx="3"/>"#,
            r#"<path d="M3.500 10h17"/><path d="M8 14h.01"/><path d="M12 14h.01"/><path d="M16 14h.01"/><path d="M8 17.5h.01"/><path d="M12 17.5h.01"/>"#,
            r#"<path d="M8 3v3M16 3v3"/>"#,
        ),
        MiniIcon::Clock => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M12 7v5l3.500 2"/>"#,
            r#""#,
        ),
        MiniIcon::Weather => art(
            r#"<path d="M8 20a4.500 4.500 0 0 1-.500-9 5.500 5.500 0 0 1 10.500 1.500A3.800 3.800 0 0 1 17 20z"/>"#,
            r#""#,
            r#"<path d="M7 7.500a3.500 3.500 0 0 1 5.500-2.800M6 2.800v.700M2.800 6h.700M3.700 3.700l.500.500"/>"#,
        ),
        MiniIcon::Media => art(
            r#"<circle cx="6.5" cy="17.5" r="2.8"/><circle cx="17.5" cy="15.5" r="2.8"/>"#,
            r#""#,
            r#"<path d="M9.300 17.500V6l11-2.500v12"/>"#,
        ),
        MiniIcon::Camera => art(
            r#"<path d="M5 7h2.500L9 4.500h6L16.500 7H19a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2z"/>"#,
            r#"<circle cx="12" cy="13" r="3.5"/>"#,
            r#""#,
        ),
        MiniIcon::Photos => art(
            r#"<rect x="3" y="4" width="18" height="16" rx="3"/>"#,
            r#"<circle cx="9" cy="9.5" r="1.5"/><path d="M4 18l5-5 3.500 3.500L15.500 13l5 5"/>"#,
            r#""#,
        ),
        MiniIcon::Notes => art(
            r#"<rect x="4" y="3" width="16" height="18" rx="3"/>"#,
            r#"<path d="M8 8h8M8 12h8M8 16h5"/>"#,
            r#""#,
        ),
        MiniIcon::Tasks => art(
            r#"<rect x="3" y="3" width="18" height="18" rx="4"/>"#,
            r#"<path d="M7.500 12.200l3 3 6-6.400"/>"#,
            r#""#,
        ),
        MiniIcon::Files => art(
            r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#,
            r#"<path d="M3.500 11h17"/>"#,
            r#""#,
        ),
        MiniIcon::Calculator => art(
            r#"<rect x="4" y="3" width="16" height="18" rx="3"/>"#,
            r#"<rect x="7.5" y="6.5" width="9" height="3.5" rx="1"/><path d="M8.5 14h.01"/><path d="M12 14h.01"/><path d="M15.5 14h.01"/><path d="M8.5 17.5h.01"/><path d="M12 17.5h.01"/><path d="M15.5 17.5h.01"/>"#,
            r#""#,
        ),
        MiniIcon::Browser => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M3.500 12h17M12 3c3 3 3 15 0 18-3-3-3-15 0-18z"/>"#,
            r#""#,
        ),
        MiniIcon::Health => art(
            r#"<path d="M12 20C6 16 3 12.500 3 9a4.500 4.500 0 0 1 9-1 4.500 4.500 0 0 1 9 1c0 3.500-3 7-9 11z"/>"#,
            r#"<path d="M6.500 12H9l1.500-3 3 6 1.500-3h2.500"/>"#,
            r#""#,
        ),
        MiniIcon::Settings => art(
            r#"<path d="M18.79 10.31L21.09 10.56L21.09 13.44L18.79 13.69L18.00 15.61L19.44 17.41L17.41 19.44L15.61 18.00L13.69 18.79L13.44 21.09L10.56 21.09L10.31 18.79L8.39 18.00L6.59 19.44L4.56 17.41L6.00 15.61L5.21 13.69L2.91 13.44L2.91 10.56L5.21 10.31L6.00 8.39L4.56 6.59L6.59 4.56L8.39 6.00L10.31 5.21L10.56 2.91L13.44 2.91L13.69 5.21L15.61 6.00L17.41 4.56L19.44 6.59L18.00 8.39z"/>"#,
            r#"<circle cx="12" cy="12" r="3"/>"#,
            r#""#,
        ),
        MiniIcon::Wifi => art(
            r#""#,
            r#""#,
            r#"<path d="M3 9a13 13 0 0 1 18 0M6 12.500a8.500 8.500 0 0 1 12 0M9 16a4.200 4.200 0 0 1 6 0"/><path d="M12 19.5h.01"/>"#,
        ),
        MiniIcon::Signal => art(
            r#""#,
            r#""#,
            r#"<path d="M5 19v-3M10 19v-7M15 19V9M20 19V5"/>"#,
        ),
        MiniIcon::Battery => art(
            r#"<rect x="3" y="7" width="16" height="10" rx="2.5"/>"#,
            r#"<path d="M6.500 10.500v3M10 10.500v3M13.500 10.500v3"/>"#,
            r#"<path d="M21.500 10.500v3"/>"#,
        ),
        MiniIcon::Bluetooth => art(
            r#""#,
            r#""#,
            r#"<path d="M7 7.500l10 9-5 4.500V3l5 4.500-10 9"/>"#,
        ),
        MiniIcon::Moon => art(
            r#"<path d="M20 14.500A8.500 8.500 0 0 1 9.500 4 8.500 8.500 0 1 0 20 14.500z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Sun => art(
            r#"<circle cx="12" cy="12" r="4.2"/>"#,
            r#""#,
            r#"<path d="M19.00 12.00L21.00 12.00"/><path d="M16.95 16.95L18.36 18.36"/><path d="M12.00 19.00L12.00 21.00"/><path d="M7.05 16.95L5.64 18.36"/><path d="M5.00 12.00L3.00 12.00"/><path d="M7.05 7.05L5.64 5.64"/><path d="M12.00 5.00L12.00 3.00"/><path d="M16.95 7.05L18.36 5.64"/>"#,
        ),
        MiniIcon::Volume => art(
            r#"<path d="M4 9.500h3l5-4.500v14l-5-4.500H4z"/>"#,
            r#""#,
            r#"<path d="M15.500 9a4.200 4.200 0 0 1 0 6M18 6.500a8 8 0 0 1 0 11"/>"#,
        ),
        MiniIcon::Lock => art(
            r#"<rect x="4.5" y="10" width="15" height="11" rx="3"/>"#,
            r#"<path d="M12 14.500v2"/>"#,
            r#"<path d="M8 10V7.500a4 4 0 0 1 8 0V10"/>"#,
        ),
        MiniIcon::Search => art(
            r#"<circle cx="10.5" cy="10.5" r="6.5"/>"#,
            r#""#,
            r#"<path d="M15.500 15.500L20.500 20.500"/>"#,
        ),
        MiniIcon::Back => art(
            r#""#,
            r#""#,
            r#"<path d="M20 12H4M10 6l-6 6 6 6"/>"#,
        ),
        MiniIcon::Grid => art(
            r#"<rect x="3.5" y="3.5" width="7" height="7" rx="2"/><rect x="13.5" y="3.5" width="7" height="7" rx="2"/><rect x="3.5" y="13.5" width="7" height="7" rx="2"/><rect x="13.5" y="13.5" width="7" height="7" rx="2"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Layers => art(
            r#"<path d="M12 3.500l9 4.500-9 4.500-9-4.500z"/>"#,
            r#""#,
            r#"<path d="M3 12.500l9 4.500 9-4.500M3 16.500l9 4.500 9-4.500"/>"#,
        ),
        MiniIcon::Plus => art(
            r#""#,
            r#""#,
            r#"<path d="M12 5v14M5 12h14"/>"#,
        ),
        MiniIcon::Check => art(
            r#""#,
            r#""#,
            r#"<path d="M5 12.500l4.500 4.500L19 7"/>"#,
        ),
        MiniIcon::Close => art(
            r#""#,
            r#""#,
            r#"<path d="M6 6l12 12M18 6L6 18"/>"#,
        ),
        MiniIcon::Trash => art(
            r#"<path d="M6 7h12l-1 12a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2z"/>"#,
            r#"<path d="M10 11v6M14 11v6"/>"#,
            r#"<path d="M4 7h16M9 7V4.500a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1V7"/>"#,
        ),
        MiniIcon::Send => art(
            r#"<path d="M21 3L14 21l-3.500-7.500L3 10z"/>"#,
            r#"<path d="M10.500 13.500L15 9"/>"#,
            r#""#,
        ),
        MiniIcon::Play => art(
            r#"<path d="M7 5.500a1 1 0 0 1 1.500-.900l10 6.500a1 1 0 0 1 0 1.800l-10 6.500A1 1 0 0 1 7 18.500z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Pause => art(
            r#"<rect x="6" y="5" width="4" height="14" rx="1.5"/><rect x="14" y="5" width="4" height="14" rx="1.5"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Next => art(
            r#"<path d="M5 6.500l9.500 5.500L5 17.500z"/>"#,
            r#""#,
            r#"<path d="M18.500 6v12"/>"#,
        ),
        MiniIcon::Prev => art(
            r#"<path d="M19 6.500L9.500 12l9.500 5.500z"/>"#,
            r#""#,
            r#"<path d="M5.500 6v12"/>"#,
        ),
        MiniIcon::Pin => art(
            r#"<path d="M8.500 3.500h7l-1 6 3.500 4H6l3.500-4z"/>"#,
            r#""#,
            r#"<path d="M12 13.500V21"/>"#,
        ),
        MiniIcon::Resize => art(
            r#""#,
            r#""#,
            r#"<path d="M14 4h6v6M20 4l-6.500 6.500M10 20H4v-6M4 20l6.500-6.500"/>"#,
        ),
        MiniIcon::Up => art(
            r#""#,
            r#""#,
            r#"<path d="M6 15l6-6 6 6"/>"#,
        ),
        MiniIcon::Down => art(
            r#""#,
            r#""#,
            r#"<path d="M6 9l6 6 6-6"/>"#,
        ),
        MiniIcon::Right => art(
            r#""#,
            r#""#,
            r#"<path d="M9 6l6 6-6 6"/>"#,
        ),
        MiniIcon::Left => art(
            r#""#,
            r#""#,
            r#"<path d="M15 6l-6 6 6 6"/>"#,
        ),
        MiniIcon::Eye => art(
            r#"<path d="M3 12c2.2-4 5.2-6 9-6s6.800 2 9 6c-2.200 4-5.200 6-9 6s-6.800-2-9-6z"/>"#,
            r#"<circle cx="12" cy="12" r="3"/>"#,
            r#""#,
        ),
        MiniIcon::Edit => art(
            r#"<path d="M15.500 4.500a2.100 2.100 0 0 1 3 0l1 1a2.100 2.100 0 0 1 0 3L9 19l-5 1 1-5z"/>"#,
            r#"<path d="M13.500 6.500l4 4"/>"#,
            r#""#,
        ),
        MiniIcon::Shutter => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<circle cx="12" cy="12" r="5"/>"#,
            r#""#,
        ),
        MiniIcon::Star => art(
            r#"<path d="M12.00 3.20L14.59 8.84L20.75 9.56L16.18 13.76L17.41 19.84L12.00 16.80L6.59 19.84L7.82 13.76L3.25 9.56L9.41 8.84z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Refresh => art(
            r#""#,
            r#""#,
            r#"<path d="M19.500 9A8 8 0 0 0 5 8.500M4.500 15A8 8 0 0 0 19 15.500M5 4v4.500h4.500M19 20v-4.500h-4.500"/>"#,
        ),
        MiniIcon::Water => art(
            r#"<path d="M12 3.500c3.500 4.500 6.500 7.500 6.500 11a6.500 6.500 0 0 1-13 0c0-3.500 3-6.500 6.500-11z"/>"#,
            r#"<path d="M9 15a3 3 0 0 0 2.500 2.500"/>"#,
            r#""#,
        ),
        MiniIcon::FolderPlus => art(
            r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#,
            r#"<path d="M12 10.500v6M9 13.500h6"/>"#,
            r#""#,
        ),
        MiniIcon::Mic => art(
            r#"<rect x="9" y="3" width="6" height="11" rx="3"/>"#,
            r#""#,
            r#"<path d="M5.500 11a6.500 6.500 0 0 0 13 0M12 17.500V21M8.500 21h7"/>"#,
        ),
        MiniIcon::Reply => art(
            r#""#,
            r#""#,
            r#"<path d="M9 6L4 11l5 5M4 11h10a6 6 0 0 1 6 6v2"/>"#,
        ),
        MiniIcon::Bookmark => art(
            r#"<path d="M6 5a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v16l-6-4-6 4z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Sliders => art(
            r#"<circle cx="15" cy="6" r="2.3"/><circle cx="8" cy="12" r="2.3"/><circle cx="16" cy="18" r="2.3"/>"#,
            r#""#,
            r#"<path d="M3 6h9.500M17.500 6H21M3 12h2.500M10.500 12H21M3 18h10.500M18.500 18H21"/>"#,
        ),
        MiniIcon::Hand => art(
            r#"<path d="M8 13V6a1.500 1.500 0 0 1 3 0v4.500V4.500a1.500 1.500 0 0 1 3 0v6-4a1.500 1.500 0 0 1 3 0v6-2a1.500 1.500 0 0 1 3 0V15a6 6 0 0 1-6 6h-1.500a5 5 0 0 1-4-2L4 14.500a1.600 1.600 0 0 1 2.500-2z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Android => art(
            r#"<rect x="4" y="8" width="16" height="12" rx="4"/>"#,
            r#"<path d="M9 13.5h.01"/><path d="M15 13.5h.01"/><path d="M9.500 17h5"/>"#,
            r#"<path d="M12 8V4.500"/><path d="M12 3.5h.01"/><path d="M2 12.500v3M22 12.500v3"/>"#,
        ),
        MiniIcon::Windows => art(
            r#"<rect x="3" y="4" width="18" height="16" rx="3"/>"#,
            r#"<path d="M3.500 9h17"/><path d="M6.5 6.5h.01"/><path d="M9.5 6.5h.01"/>"#,
            r#""#,
        ),
        MiniIcon::Terminal => art(
            r#"<rect x="3" y="4" width="18" height="16" rx="3"/>"#,
            r#"<path d="M7 9l3 3-3 3M13 15h4"/>"#,
            r#""#,
        ),
        MiniIcon::Cpu => art(
            r#"<rect x="6" y="6" width="12" height="12" rx="2"/>"#,
            r#"<rect x="9.5" y="9.5" width="5" height="5" rx="1"/>"#,
            r#"<path d="M9 3v3M15 3v3M9 18v3M15 18v3M3 9h3M3 15h3M18 9h3M18 15h3"/>"#,
        ),
        MiniIcon::Home => art(
            r#"<path d="M4 10.500L12 4l8 6.500V19a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/>"#,
            r#"<path d="M10 20.500v-5h4v5"/>"#,
            r#""#,
        ),
        MiniIcon::Power => art(
            r#""#,
            r#""#,
            r#"<path d="M12 3v8M7.500 5.800a8 8 0 1 0 9 0"/>"#,
        ),
        MiniIcon::Restart => art(
            r#""#,
            r#""#,
            r#"<path d="M5 10a7.500 7.500 0 1 1 0 4.500M4 4.500V10h5.500"/>"#,
        ),
        MiniIcon::Unlock => art(
            r#"<rect x="4.5" y="10" width="15" height="11" rx="3"/>"#,
            r#"<path d="M12 14.500v2"/>"#,
            r#"<path d="M8 10V7a4 4 0 0 1 7.800-1.200"/>"#,
        ),
        MiniIcon::Flashlight => art(
            r#"<path d="M7 3h10v4l-2.500 3.500V20a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1v-9.500L7 7z"/>"#,
            r#"<path d="M7.500 7h9M12 13v2"/>"#,
            r#""#,
        ),
        MiniIcon::Airplane => art(
            r#"<path d="M10.500 4.500a1.500 1.500 0 0 1 3 0V9l7.500 4.500v2l-7.500-2.200V18l2.500 1.800V21L12 20l-4 1v-1.200l2.500-1.800v-4.700L3 15.500v-2L10.500 9z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Rotate => art(
            r#"<rect x="8" y="8" width="8" height="8" rx="1.5"/>"#,
            r#""#,
            r#"<path d="M4 9a8.500 8.500 0 0 1 8-5.500M10 1.800l2 1.700-2 1.800M20 15a8.500 8.500 0 0 1-8 5.500M14 22.200l-2-1.700 2-1.800"/>"#,
        ),
        MiniIcon::Location => art(
            r#"<path d="M12 21c-4.500-4.500-7-8-7-11a7 7 0 0 1 14 0c0 3-2.500 6.500-7 11z"/>"#,
            r#"<circle cx="12" cy="10" r="2.5"/>"#,
            r#""#,
        ),
        MiniIcon::BatteryCharging => art(
            r#"<rect x="3" y="7" width="16" height="10" rx="2.5"/>"#,
            r#"<path d="M12 8.500l-3 4h4l-3 4"/>"#,
            r#"<path d="M21.500 10.500v3"/>"#,
        ),
        MiniIcon::Share => art(
            r#"<circle cx="17.5" cy="5.5" r="2.8"/><circle cx="6.5" cy="12" r="2.8"/><circle cx="17.5" cy="18.5" r="2.8"/>"#,
            r#""#,
            r#"<path d="M9 10.600l6-3.600M9 13.400l6 3.600"/>"#,
        ),
        MiniIcon::Copy => art(
            r#"<rect x="9" y="9" width="12" height="12" rx="2.5"/>"#,
            r#""#,
            r#"<path d="M15 6V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h1"/>"#,
        ),
        MiniIcon::Paste => art(
            r#"<rect x="5" y="5" width="14" height="16" rx="2.5"/>"#,
            r#"<rect x="9" y="3" width="6" height="4" rx="1"/><path d="M9 12h6M9 16h4"/>"#,
            r#""#,
        ),
        MiniIcon::Cut => art(
            r#"<circle cx="6" cy="6.5" r="2.8"/><circle cx="6" cy="17.5" r="2.8"/>"#,
            r#""#,
            r#"<path d="M8.300 8.200L20 17M8.300 15.800L20 7"/>"#,
        ),
        MiniIcon::Download => art(
            r#""#,
            r#""#,
            r#"<path d="M12 3v12M7 10.500l5 5 5-5M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"/>"#,
        ),
        MiniIcon::Upload => art(
            r#""#,
            r#""#,
            r#"<path d="M12 15.500V4M7 8.500l5-5 5 5M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"/>"#,
        ),
        MiniIcon::Filter => art(
            r#"<path d="M4 5h16l-6 7.500V19l-4 2v-8.500z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Minus => art(
            r#""#,
            r#""#,
            r#"<path d="M5 12h14"/>"#,
        ),
        MiniIcon::More => art(
            r#"<circle cx="5" cy="12" r="1.5"/><circle cx="12" cy="12" r="1.5"/><circle cx="19" cy="12" r="1.5"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Menu => art(
            r#""#,
            r#""#,
            r#"<path d="M4 6.500h16M4 12h16M4 17.500h16"/>"#,
        ),
        MiniIcon::Info => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M12 11v5.500"/><path d="M12 7.5h.01"/>"#,
            r#""#,
        ),
        MiniIcon::Warning => art(
            r#"<path d="M10.300 4.500a2 2 0 0 1 3.400 0l7.500 13a2 2 0 0 1-1.700 3h-15a2 2 0 0 1-1.700-3z"/>"#,
            r#"<path d="M12 9.500v4"/><path d="M12 17h.01"/>"#,
            r#""#,
        ),
        MiniIcon::Bell => art(
            r#"<path d="M6 16v-5a6 6 0 0 1 12 0v5l1.500 2h-15z"/>"#,
            r#""#,
            r#"<path d="M10 21h4M12 3v2"/>"#,
        ),
        MiniIcon::BellOff => art(
            r#"<path d="M6 16v-5a6 6 0 0 1 12 0v5l1.500 2h-15z"/>"#,
            r#"<path d="M4 4l16 16"/>"#,
            r#"<path d="M10 21h4M3 3l18 18"/>"#,
        ),
        MiniIcon::Alarm => art(
            r#"<circle cx="12" cy="13" r="7.5"/>"#,
            r#"<path d="M12 9v4l2.500 1.500"/>"#,
            r#"<path d="M3 6.500L6.500 3M21 6.500L17.500 3M6 21l1.500-2M18 21l-1.500-2"/>"#,
        ),
        MiniIcon::EyeOff => art(
            r#"<path d="M3 12c2.2-4 5.2-6 9-6s6.800 2 9 6c-2.200 4-5.200 6-9 6s-6.800-2-9-6z"/>"#,
            r#"<circle cx="12" cy="12" r="3"/><path d="M4 4l16 16"/>"#,
            r#"<path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::Folder => art(
            r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::File => art(
            r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
            r#"<path d="M14 3.500V8h4.500"/>"#,
            r#""#,
        ),
        MiniIcon::Heart => art(
            r#"<path d="M12 20C6 16 3 12.500 3 9a4.500 4.500 0 0 1 9-1 4.500 4.500 0 0 1 9 1c0 3.500-3 7-9 11z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::User => art(
            r#"<circle cx="12" cy="8" r="4.2"/><path d="M4.500 21v-1a6 6 0 0 1 6-6h3a6 6 0 0 1 6 6v1z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Contacts => art(
            r#"<rect x="5" y="3" width="16" height="18" rx="3"/>"#,
            r#"<circle cx="13" cy="9.5" r="2.5"/><path d="M9 17a4 4 0 0 1 8 0"/>"#,
            r#"<path d="M3 7.500h3M3 12h3M3 16.500h3"/>"#,
        ),
        MiniIcon::Keyboard => art(
            r#"<rect x="2.5" y="6" width="19" height="12" rx="3"/>"#,
            r#"<path d="M6.5 10h.01"/><path d="M10 10h.01"/><path d="M14 10h.01"/><path d="M17.5 10h.01"/><path d="M8 14.500h8"/>"#,
            r#""#,
        ),
        MiniIcon::Forward => art(
            r#""#,
            r#""#,
            r#"<path d="M4 12h16M14 6l6 6-6 6"/>"#,
        ),
        MiniIcon::MoreVertical => art(
            r#"<circle cx="12" cy="5" r="1.5"/><circle cx="12" cy="12" r="1.5"/><circle cx="12" cy="19" r="1.5"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::List => art(
            r#""#,
            r#""#,
            r#"<path d="M9 6h11M9 12h11M9 18h11"/><path d="M4.5 6h.01"/><path d="M4.5 12h.01"/><path d="M4.5 18h.01"/>"#,
        ),
        MiniIcon::Sort => art(
            r#""#,
            r#""#,
            r#"<path d="M7 4v16M3.500 16.500L7 20l3.500-3.500M13 7h8M13 12h6M13 17h4"/>"#,
        ),
        MiniIcon::ChevronsUp => art(
            r#""#,
            r#""#,
            r#"<path d="M6 12l6-6 6 6M6 18l6-6 6 6"/>"#,
        ),
        MiniIcon::ChevronsDown => art(
            r#""#,
            r#""#,
            r#"<path d="M6 6l6 6 6-6M6 12l6 6 6-6"/>"#,
        ),
        MiniIcon::Expand => art(
            r#""#,
            r#""#,
            r#"<path d="M8 9l4-4 4 4M8 15l4 4 4-4"/>"#,
        ),
        MiniIcon::Collapse => art(
            r#""#,
            r#""#,
            r#"<path d="M8 5l4 4 4-4M8 19l4-4 4 4"/>"#,
        ),
        MiniIcon::ExternalLink => art(
            r#""#,
            r#""#,
            r#"<path d="M14 4h6v6M20 4l-9 9M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4"/>"#,
        ),
        MiniIcon::DragHandle => art(
            r#"<circle cx="9" cy="6" r="1.3"/><circle cx="15" cy="6" r="1.3"/><circle cx="9" cy="12" r="1.3"/><circle cx="15" cy="12" r="1.3"/><circle cx="9" cy="18" r="1.3"/><circle cx="15" cy="18" r="1.3"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::AppsSwitcher => art(
            r#"<rect x="8" y="4" width="12" height="12" rx="2.5"/>"#,
            r#""#,
            r#"<path d="M5 8v9a2 2 0 0 0 2 2h9"/>"#,
        ),
        MiniIcon::Sleep => art(
            r#""#,
            r#""#,
            r#"<path d="M5 12h6l-6 7h6M13 5h6l-6 7h6"/>"#,
        ),
        MiniIcon::Shield => art(
            r#"<path d="M12 3l8 3v5.500c0 4.800-3.200 8-8 9.500-4.800-1.500-8-4.700-8-9.500V6z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Key => art(
            r#"<circle cx="8" cy="14" r="4.5"/>"#,
            r#"<circle cx="8" cy="14" r="1.2"/>"#,
            r#"<path d="M11.300 10.800L20 3M16.500 6l3 3M14 8.500l2.500 2.500"/>"#,
        ),
        MiniIcon::Fingerprint => art(
            r#""#,
            r#""#,
            r#"<path d="M5 11a7 7 0 0 1 14 0v2M8 20c-1-2-1.500-4-1.500-7a5.500 5.500 0 0 1 11 0c0 2 0 4-.500 6M12 12v3c0 2.500.500 4 1.500 6M5 16.500V14"/>"#,
        ),
        MiniIcon::FaceId => art(
            r#""#,
            r#""#,
            r#"<path d="M4 8V6a2 2 0 0 1 2-2h2M16 4h2a2 2 0 0 1 2 2v2M20 16v2a2 2 0 0 1-2 2h-2M8 20H6a2 2 0 0 1-2-2v-2M9 9.500v1M15 9.500v1M12 9.500V13h-1M9 16q3 2 6 0"/>"#,
        ),
        MiniIcon::BatteryLow => art(
            r#"<rect x="3" y="7" width="16" height="10" rx="2.5"/>"#,
            r#"<path d="M6.500 10.500v3"/>"#,
            r#"<path d="M21.500 10.500v3"/>"#,
        ),
        MiniIcon::BatteryFull => art(
            r#"<rect x="3" y="7" width="16" height="10" rx="2.5"/>"#,
            r#"<path d="M6.500 10.500v3M9.500 10.500v3M12.500 10.500v3M15.500 10.500v3"/>"#,
            r#"<path d="M21.500 10.500v3"/>"#,
        ),
        MiniIcon::BatterySaver => art(
            r#"<rect x="3" y="7" width="16" height="10" rx="2.5"/>"#,
            r#"<path d="M11 9v6M8 12h6"/>"#,
            r#"<path d="M21.500 10.500v3"/>"#,
        ),
        MiniIcon::Plug => art(
            r#"<path d="M6 8h12v3a6 6 0 0 1-12 0z"/>"#,
            r#""#,
            r#"<path d="M9 3v5M15 3v5M12 17v4"/>"#,
        ),
        MiniIcon::Usb => art(
            r#"<rect x="7" y="9" width="10" height="8" rx="2"/>"#,
            r#"<path d="M10 12h.01"/><path d="M14 12h.01"/>"#,
            r#"<path d="M9 9V3h6v6M12 17v4"/>"#,
        ),
        MiniIcon::Memory => art(
            r#"<rect x="3" y="7" width="18" height="9" rx="2"/>"#,
            r#"<path d="M7 10v3M10.300 10v3M13.700 10v3M17 10v3"/>"#,
            r#"<path d="M6 16v3M10 16v3M14 16v3M18 16v3"/>"#,
        ),
        MiniIcon::Storage => art(
            r#"<rect x="3" y="4" width="18" height="7" rx="2.5"/><rect x="3" y="13" width="18" height="7" rx="2.5"/>"#,
            r#"<path d="M7 7.5h.01"/><path d="M7 16.5h.01"/><path d="M13 7.500h4M13 16.500h4"/>"#,
            r#""#,
        ),
        MiniIcon::SdCard => art(
            r#"<path d="M9 3h8a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V7z"/>"#,
            r#"<path d="M10 6.500v3M13 6.500v3M16 6.500v3"/>"#,
            r#""#,
        ),
        MiniIcon::Thermometer => art(
            r#"<path d="M10 14V5a2 2 0 0 1 4 0v9a4 4 0 1 1-4 0z"/>"#,
            r#"<path d="M12 9v8"/>"#,
            r#""#,
        ),
        MiniIcon::Update => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M12 16.500v-9M8 11.500l4-4 4 4"/>"#,
            r#""#,
        ),
        MiniIcon::DownloadSystem => art(
            r#"<rect x="3" y="4" width="18" height="13" rx="2.5"/>"#,
            r#"<path d="M12 7v6M9 10.500l3 3 3-3"/>"#,
            r#"<path d="M8 21h8M12 17v4"/>"#,
        ),
        MiniIcon::Bug => art(
            r#"<path d="M8 10a4 4 0 0 1 8 0v4a4 4 0 0 1-8 0z"/>"#,
            r#"<path d="M12 10v8M8.500 10.500h7"/>"#,
            r#"<path d="M9.500 6.500L8 4M14.500 6.500L16 4M8 11L4.500 9M8 14H4M8.500 16.500L5 19.500M16 11l3.500-2M16 14h4M15.500 16.500l3.500 3"/>"#,
        ),
        MiniIcon::WifiOff => art(
            r#""#,
            r#""#,
            r#"<path d="M3 9a13 13 0 0 1 18 0"/><path d="M6 12.500a8.500 8.500 0 0 1 12 0"/><path d="M9 16a4.200 4.200 0 0 1 6 0"/><path d="M12 19.5h.01"/><path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::Wifi1 => art(
            r#""#,
            r#""#,
            r#"<path d="M9 16a4.200 4.200 0 0 1 6 0"/><path d="M12 19.5h.01"/>"#,
        ),
        MiniIcon::Wifi2 => art(
            r#""#,
            r#""#,
            r#"<path d="M6 12.500a8.500 8.500 0 0 1 12 0"/><path d="M9 16a4.200 4.200 0 0 1 6 0"/><path d="M12 19.5h.01"/>"#,
        ),
        MiniIcon::WifiLock => art(
            r#"<rect x="14.5" y="16" width="7" height="5.5" rx="1.2"/>"#,
            r#""#,
            r#"<path d="M3 9a13 13 0 0 1 18 0"/><path d="M6 12.500a8.500 8.500 0 0 1 9-1.800M9 16a4.200 4.200 0 0 1 3-.900M16 16v-1a2 2 0 0 1 4 0v1"/><path d="M10 19.5h.01"/>"#,
        ),
        MiniIcon::SignalOff => art(
            r#""#,
            r#""#,
            r#"<path d="M5 19v-3M10 19v-7M15 19V9M20 19V5"/><path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::Sim => art(
            r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
            r#"<rect x="8.5" y="11" width="7" height="6" rx="1.5"/><path d="M12 11v6"/>"#,
            r#""#,
        ),
        MiniIcon::BluetoothOff => art(
            r#""#,
            r#""#,
            r#"<path d="M7 7.500l10 9-5 4.500V3l5 4.500-10 9"/><path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::BluetoothConnected => art(
            r#""#,
            r#""#,
            r#"<path d="M7 7.500l10 9-5 4.500V3l5 4.500-10 9"/><path d="M3 12h.5M20.500 12h.5"/>"#,
        ),
        MiniIcon::Hotspot => art(
            r#"<circle cx="12" cy="12" r="2.2"/>"#,
            r#""#,
            r#"<path d="M8 16a5.500 5.500 0 1 1 8 0M5.500 19a9.500 9.500 0 1 1 13 0"/>"#,
        ),
        MiniIcon::Nfc => art(
            r#"<rect x="3" y="3" width="18" height="18" rx="4"/>"#,
            r#"<path d="M8 16V8l8 8V8"/>"#,
            r#""#,
        ),
        MiniIcon::Ethernet => art(
            r#"<rect x="3" y="4" width="18" height="15" rx="2.5"/>"#,
            r#"<path d="M7 15V9h3V7h4v2h3v6M10 15v-2M14 15v-2"/>"#,
            r#""#,
        ),
        MiniIcon::Vpn => art(
            r#"<path d="M12 3l8 3v5.500c0 4.800-3.200 8-8 9.500-4.800-1.500-8-4.700-8-9.500V6z"/>"#,
            r#"<circle cx="12" cy="10.5" r="2"/><path d="M12 12.500V16"/>"#,
            r#""#,
        ),
        MiniIcon::Cast => art(
            r#""#,
            r#""#,
            r#"<path d="M3 8V6a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-5M3 12a8 8 0 0 1 8 8M3 16a4 4 0 0 1 4 4"/><path d="M3.5 20h.01"/>"#,
        ),
        MiniIcon::Sync => art(
            r#""#,
            r#""#,
            r#"<path d="M20 11a8 8 0 0 0-14-4.500M4 13a8 8 0 0 0 14 4.500M6 3v4h4M18 21v-4h-4"/>"#,
        ),
        MiniIcon::SyncOff => art(
            r#""#,
            r#""#,
            r#"<path d="M20 11a8 8 0 0 0-14-4.500M4 13a8 8 0 0 0 14 4.500M6 3v4h4M18 21v-4h-4"/><path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::Cloud => art(
            r#"<path d="M7 19a4.500 4.500 0 0 1-.500-9 6 6 0 0 1 11.500 1.500A3.800 3.800 0 0 1 17 19z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::CloudOff => art(
            r#"<path d="M7 19a4.500 4.500 0 0 1-.500-9 6 6 0 0 1 11.500 1.500A3.800 3.800 0 0 1 17 19z"/>"#,
            r#"<path d="M4 4l16 16"/>"#,
            r#"<path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::CloudUpload => art(
            r#"<path d="M7 19a4.500 4.500 0 0 1-.500-9 6 6 0 0 1 11.500 1.500A3.800 3.800 0 0 1 17 19z"/>"#,
            r#"<path d="M12 17v-6M9.500 13l2.500-2.500 2.500 2.500"/>"#,
            r#""#,
        ),
        MiniIcon::CloudDownload => art(
            r#"<path d="M7 19a4.500 4.500 0 0 1-.500-9 6 6 0 0 1 11.500 1.500A3.800 3.800 0 0 1 17 19z"/>"#,
            r#"<path d="M12 10.500v6M9.500 14.500l2.500 2.500 2.500-2.500"/>"#,
            r#""#,
        ),
        MiniIcon::QrCode => art(
            r#"<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/>"#,
            r#"<path d="M6.5 6.5h.01"/><path d="M17.5 6.5h.01"/><path d="M6.5 17.5h.01"/>"#,
            r#"<path d="M14 14h3v3M21 14v.500M14 18v3h2M19 21h2v-4"/>"#,
        ),
        MiniIcon::VolumeLow => art(
            r#"<path d="M3 9.500h3l5-4.500v14l-5-4.500H3z"/>"#,
            r#""#,
            r#"<path d="M14.500 9a4.200 4.200 0 0 1 0 6"/>"#,
        ),
        MiniIcon::VolumeOff => art(
            r#"<path d="M3 9.500h3l5-4.500v14l-5-4.500H3z"/>"#,
            r#""#,
            r#"<path d="M15 9.500l5 5M20 9.500l-5 5"/>"#,
        ),
        MiniIcon::Vibrate => art(
            r#"<rect x="8" y="4" width="8" height="16" rx="2"/>"#,
            r#"<path d="M11 17h2"/>"#,
            r#"<path d="M5 8v8M2 10v4M19 8v8M22 10v4"/>"#,
        ),
        MiniIcon::Silent => art(
            r#"<path d="M6 16v-5a6 6 0 0 1 12 0v5l1.500 2h-15z"/>"#,
            r#"<path d="M4 4l16 16"/>"#,
            r#"<path d="M10 21h4"/><path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::MicOff => art(
            r#"<rect x="9" y="3" width="6" height="11" rx="3"/>"#,
            r#"<path d="M4 4l16 16"/>"#,
            r#"<path d="M5.500 11a6.500 6.500 0 0 0 13 0M12 17.500V21M8.500 21h7"/><path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::Headphones => art(
            r#"<rect x="3" y="13" width="5" height="8" rx="2"/><rect x="16" y="13" width="5" height="8" rx="2"/>"#,
            r#""#,
            r#"<path d="M4 14v-2a8 8 0 0 1 16 0v2"/>"#,
        ),
        MiniIcon::Speaker => art(
            r#"<rect x="5" y="3" width="14" height="18" rx="3"/>"#,
            r#"<circle cx="12" cy="14.5" r="3.5"/><path d="M12 7h.01"/>"#,
            r#""#,
        ),
        MiniIcon::BrightnessAuto => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M8.500 16l3.500-9 3.500 9M10 13h4"/>"#,
            r#""#,
        ),
        MiniIcon::RotateLock => art(
            r#"<rect x="8.5" y="11" width="7" height="6" rx="1.5"/>"#,
            r#""#,
            r#"<path d="M10 11V9.500a2 2 0 0 1 4 0V11M4 9a8.500 8.500 0 0 1 14-3.500M20 15a8.500 8.500 0 0 1-14 3.500M18 2v3.500h-3.500M6 22v-3.500h3.500"/>"#,
        ),
        MiniIcon::Focus => art(
            r#"<circle cx="12" cy="12" r="3"/>"#,
            r#""#,
            r#"<path d="M4 8V6a2 2 0 0 1 2-2h2M16 4h2a2 2 0 0 1 2 2v2M20 16v2a2 2 0 0 1-2 2h-2M8 20H6a2 2 0 0 1-2-2v-2"/>"#,
        ),
        MiniIcon::BatterySaverMode => art(
            r#"<path d="M5 19C4 10 10 5 20 4c0 10-5 16-13 15z"/>"#,
            r#"<path d="M5 20c2-5 6-9 10-11"/>"#,
            r#""#,
        ),
        MiniIcon::Contrast => art(
            r#"<path d="M12 3a9 9 0 0 1 0 18z"/>"#,
            r#""#,
            r#"<circle cx="12" cy="12" r="9"/>"#,
        ),
        MiniIcon::TextSize => art(
            r#""#,
            r#""#,
            r#"<path d="M3 7V5h11v2M8.500 5v14M6.500 19h4M13 13v-1.500h8V13M17 11.500V19M15.500 19h3"/>"#,
        ),
        MiniIcon::Palette => art(
            r#"<path d="M12 3a9 9 0 1 0 0 18c1.500 0 2-1 1.500-2.200-.500-1.300.300-2.800 2-2.800H18a3 3 0 0 0 3-3c0-5.500-4-10-9-10z"/>"#,
            r#"<path d="M7.5 12h.01"/><path d="M9 8h.01"/><path d="M13 7h.01"/><path d="M17 9.5h.01"/>"#,
            r#""#,
        ),
        MiniIcon::Wallpaper => art(
            r#"<rect x="3" y="3" width="18" height="18" rx="3"/>"#,
            r#"<path d="M3.500 16l4.500-4.500 4 4 3-3 5.500 5.500"/><circle cx="15.5" cy="8" r="1.5"/>"#,
            r#""#,
        ),
        MiniIcon::BellRing => art(
            r#"<path d="M6 16v-5a6 6 0 0 1 12 0v5l1.500 2h-15z"/>"#,
            r#""#,
            r#"<path d="M10 21h4M3 9a9 9 0 0 1 3-5.500M21 9a9 9 0 0 0-3-5.500"/>"#,
        ),
        MiniIcon::Error => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M9 9l6 6M15 9l-6 6"/>"#,
            r#""#,
        ),
        MiniIcon::Success => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M7.500 12.500l3 3 6-6.500"/>"#,
            r#""#,
        ),
        MiniIcon::Help => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M9.500 9.500a2.500 2.500 0 1 1 3.500 2.300c-.700.300-1 .900-1 1.700v.500"/><path d="M12 17h.01"/>"#,
            r#""#,
        ),
        MiniIcon::Question => art(
            r#""#,
            r#""#,
            r#"<path d="M8 8a4 4 0 1 1 5.500 3.700c-1 .400-1.500 1.300-1.500 2.300v1"/><path d="M12 19h.01"/>"#,
        ),
        MiniIcon::Timer => art(
            r#"<circle cx="12" cy="13.5" r="7.5"/>"#,
            r#"<path d="M12 13.500l3-3"/>"#,
            r#"<path d="M9 2.500h6M12 2.500V6M19 6.500l-1.500 1.500"/>"#,
        ),
        MiniIcon::Stopwatch => art(
            r#"<circle cx="12" cy="13.5" r="7.5"/>"#,
            r#"<path d="M12 9.500v4h3"/>"#,
            r#"<path d="M10 2.500h4M12 2.500V6M5 6.500L6.500 8"/>"#,
        ),
        MiniIcon::Hourglass => art(
            r#"<path d="M7 3h10v3.500L13.500 12l3.500 5.500V21H7v-3.500l3.500-5.500L7 6.500z"/>"#,
            r#"<path d="M9.500 7h5"/>"#,
            r#"<path d="M5 3h14M5 21h14"/>"#,
        ),
        MiniIcon::Loader => art(
            r#""#,
            r#""#,
            r#"<path d="M12 3v4M12 17v4M3 12h4M17 12h4M5.600 5.600l2.900 2.900M15.500 15.500l2.900 2.900M5.600 18.400l2.900-2.900M15.500 8.500l2.900-2.900"/>"#,
        ),
        MiniIcon::Undo => art(
            r#""#,
            r#""#,
            r#"<path d="M8 5L4 9l4 4M4 9h10.500a5.500 5.500 0 0 1 0 11H11"/>"#,
        ),
        MiniIcon::Redo => art(
            r#""#,
            r#""#,
            r#"<path d="M16 5l4 4-4 4M20 9H9.500a5.500 5.500 0 0 0 0 11H13"/>"#,
        ),
        MiniIcon::Save => art(
            r#"<path d="M5 4h11l4 4v10a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V5a1 1 0 0 1 1-1z"/>"#,
            r#"<path d="M8 4.500V9h7V4.500M8 20v-6h8v6"/>"#,
            r#""#,
        ),
        MiniIcon::ReplyAll => art(
            r#""#,
            r#""#,
            r#"<path d="M7 6l-5 5 5 5M12 6l-5 5 5 5M7 11h8a6 6 0 0 1 6 6v1"/>"#,
        ),
        MiniIcon::ForwardMessage => art(
            r#""#,
            r#""#,
            r#"<path d="M15 6l5 5-5 5M20 11H10a6 6 0 0 0-6 6v2"/>"#,
        ),
        MiniIcon::Link => art(
            r#""#,
            r#""#,
            r#"<path d="M10 14a4 4 0 0 0 5.700 0l3-3a4 4 0 0 0-5.700-5.700l-1 1M14 10a4 4 0 0 0-5.700 0l-3 3a4 4 0 0 0 5.700 5.700l1-1"/>"#,
        ),
        MiniIcon::Unlink => art(
            r#""#,
            r#""#,
            r#"<path d="M10.500 6.500l2.500-1.200a4 4 0 0 1 5.700 5.700l-1.700 1.700M13.500 17.500L11 18.700A4 4 0 0 1 5.300 13L7 11.300"/><path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::Attach => art(
            r#""#,
            r#""#,
            r#"<path d="M19.500 11.500l-7.800 7.800a5 5 0 0 1-7-7L13 4a3.500 3.500 0 0 1 5 5l-8 8a1.800 1.800 0 0 1-2.500-2.500L15 7"/>"#,
        ),
        MiniIcon::Archive => art(
            r#"<rect x="3" y="4" width="18" height="5" rx="1.5"/><path d="M4.500 9h15v9a2 2 0 0 1-2 2h-11a2 2 0 0 1-2-2z"/>"#,
            r#"<path d="M10 13h4"/>"#,
            r#""#,
        ),
        MiniIcon::Unarchive => art(
            r#"<rect x="3" y="4" width="18" height="5" rx="1.5"/><path d="M4.500 9h15v9a2 2 0 0 1-2 2h-11a2 2 0 0 1-2-2z"/>"#,
            r#"<path d="M12 17v-5M9.500 14l2.500-2.500 2.500 2.500"/>"#,
            r#""#,
        ),
        MiniIcon::PinOff => art(
            r#"<path d="M8.500 3.500h7l-1 6 3.500 4H6l3.500-4z"/>"#,
            r#"<path d="M4 4l16 16"/>"#,
            r#"<path d="M12 13.500V21"/><path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::StarOff => art(
            r#""#,
            r#""#,
            r#"<path d="M9.500 8.800L12 3.200l2.600 5.800 6.200.600-4.400 4M16.300 16.500l1.100 4.100-5.400-3.100-5.400 3.100 1.300-6.100-4.700-4.200 3.700-.400"/><path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::Flag => art(
            r#"<path d="M5 4h13l-3 4.500 3 4.500H5z"/>"#,
            r#""#,
            r#"<path d="M5 4v17"/>"#,
        ),
        MiniIcon::ZoomIn => art(
            r#"<circle cx="10.5" cy="10.5" r="7"/>"#,
            r#"<path d="M10.500 7.500v6M7.500 10.500h6"/>"#,
            r#"<path d="M16 16l4.500 4.500"/>"#,
        ),
        MiniIcon::ZoomOut => art(
            r#"<circle cx="10.5" cy="10.5" r="7"/>"#,
            r#"<path d="M7.500 10.500h6"/>"#,
            r#"<path d="M16 16l4.500 4.500"/>"#,
        ),
        MiniIcon::Crop => art(
            r#""#,
            r#""#,
            r#"<path d="M7 3v12a2 2 0 0 0 2 2h12M3 7h12a2 2 0 0 1 2 2v12"/>"#,
        ),
        MiniIcon::Move => art(
            r#""#,
            r#""#,
            r#"<path d="M12 3v18M3 12h18M9.500 5.500L12 3l2.500 2.500M9.500 18.500L12 21l2.500-2.500M5.500 9.500L3 12l2.500 2.500M18.500 9.500L21 12l-2.500 2.500"/>"#,
        ),
        MiniIcon::SelectAll => art(
            r#"<rect x="8" y="8" width="8" height="8" rx="1.5"/>"#,
            r#""#,
            r#"<path d="M4 7V5a1 1 0 0 1 1-1h2M11 4h2M17 4h2a1 1 0 0 1 1 1v2M20 11v2M20 17v2a1 1 0 0 1-1 1h-2M13 20h-2M7 20H5a1 1 0 0 1-1-1v-2M4 13v-2"/>"#,
        ),
        MiniIcon::Print => art(
            r#"<rect x="3" y="9" width="18" height="8" rx="2"/><rect x="7" y="14" width="10" height="7" rx="1"/>"#,
            r#"<path d="M17.5 12h.01"/>"#,
            r#"<path d="M7 9V3h10v6"/>"#,
        ),
        MiniIcon::Scan => art(
            r#""#,
            r#""#,
            r#"<path d="M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3M3 12h18"/>"#,
        ),
        MiniIcon::FolderOpen => art(
            r#"<path d="M3 19l3-8h16l-3 8z"/>"#,
            r#""#,
            r#"<path d="M3 19V6a2 2 0 0 1 2-2h4l2 2.500h6a2 2 0 0 1 2 2V11"/>"#,
        ),
        MiniIcon::FilePlus => art(
            r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
            r#"<path d="M12 11.500v6M9 14.500h6"/>"#,
            r#"<path d="M14 3.500V8h4.500"/>"#,
        ),
        MiniIcon::FileText => art(
            r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
            r#"<path d="M8.500 12h7M8.500 15h7M8.500 18h4"/>"#,
            r#"<path d="M14 3.500V8h4.500"/>"#,
        ),
        MiniIcon::FileImage => art(
            r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
            r#"<path d="M9.5 12h.01"/><path d="M8 18l3-3.500 2 2 1.500-1.500L16 18"/>"#,
            r#"<path d="M14 3.500V8h4.500"/>"#,
        ),
        MiniIcon::FileAudio => art(
            r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
            r#"<circle cx="10" cy="17" r="1.8"/><path d="M11.800 17v-6l3.500 1.500"/>"#,
            r#"<path d="M14 3.500V8h4.500"/>"#,
        ),
        MiniIcon::FileVideo => art(
            r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
            r#"<path d="M10 11.500v6l5-3z"/>"#,
            r#"<path d="M14 3.500V8h4.500"/>"#,
        ),
        MiniIcon::FileZip => art(
            r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
            r#"<path d="M10 4.500h1.500M10 7.500h1.500M10 10.500h1.500"/><rect x="9" y="13" width="4" height="5" rx="1"/>"#,
            r#"<path d="M14 3.500V8h4.500"/>"#,
        ),
        MiniIcon::FileCode => art(
            r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
            r#"<path d="M10 12l-2.500 2.500L10 17M14 12l2.500 2.500L14 17"/>"#,
            r#"<path d="M14 3.500V8h4.500"/>"#,
        ),
        MiniIcon::FilePdf => art(
            r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
            r#"<path d="M9.500 18.500v-7.500h3a2.200 2.200 0 0 1 0 4.400h-3"/>"#,
            r#"<path d="M14 3.500V8h4.500"/>"#,
        ),
        MiniIcon::Drive => art(
            r#"<rect x="3" y="13" width="18" height="7" rx="2.5"/>"#,
            r#"<path d="M7 16.5h.01"/><path d="M13 16.500h4"/>"#,
            r#"<path d="M3.500 14.500L6 5.500A2 2 0 0 1 8 4h8a2 2 0 0 1 2 1.500l2.500 9"/>"#,
        ),
        MiniIcon::PhoneIncoming => art(
            r#"<path d="M6.500 3h3l1.500 4.500-2 1.500a11 11 0 0 0 6 6l1.500-2 4.500 1.500v3a2.500 2.500 0 0 1-2.700 2.500C10.500 19.500 4.500 13.500 4 5.700A2.500 2.500 0 0 1 6.500 3z"/>"#,
            r#""#,
            r#"<path d="M20 4l-5 5M15 4.500V9h4.500"/>"#,
        ),
        MiniIcon::PhoneOutgoing => art(
            r#"<path d="M6.500 3h3l1.500 4.500-2 1.500a11 11 0 0 0 6 6l1.500-2 4.500 1.500v3a2.500 2.500 0 0 1-2.700 2.500C10.500 19.500 4.500 13.500 4 5.700A2.500 2.500 0 0 1 6.500 3z"/>"#,
            r#""#,
            r#"<path d="M15 9l5-5M15.500 4H20v4.500"/>"#,
        ),
        MiniIcon::PhoneMissed => art(
            r#"<path d="M6.500 3h3l1.500 4.500-2 1.500a11 11 0 0 0 6 6l1.500-2 4.500 1.500v3a2.500 2.500 0 0 1-2.700 2.500C10.500 19.500 4.500 13.500 4 5.700A2.500 2.500 0 0 1 6.500 3z"/>"#,
            r#""#,
            r#"<path d="M15 4l5 5M20 4l-5 5"/>"#,
        ),
        MiniIcon::PhoneOff => art(
            r#"<path d="M6.500 3h3l1.500 4.500-2 1.500a11 11 0 0 0 6 6l1.500-2 4.500 1.500v3a2.500 2.500 0 0 1-2.700 2.500C10.500 19.500 4.500 13.500 4 5.700A2.500 2.500 0 0 1 6.500 3z"/>"#,
            r#"<path d="M4 4l16 16"/>"#,
            r#"<path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::Dialpad => art(
            r#"<circle cx="6" cy="5" r="1.3"/><circle cx="12" cy="5" r="1.3"/><circle cx="18" cy="5" r="1.3"/><circle cx="6" cy="10" r="1.3"/><circle cx="12" cy="10" r="1.3"/><circle cx="18" cy="10" r="1.3"/><circle cx="6" cy="15" r="1.3"/><circle cx="12" cy="15" r="1.3"/><circle cx="18" cy="15" r="1.3"/><circle cx="12" cy="20" r="1.3"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::ChatDots => art(
            r#"<path d="M5 4h14a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H9l-5 4V6a1.500 2 0 0 1 1-2z"/>"#,
            r#"<path d="M8 10.5h.01"/><path d="M12 10.5h.01"/><path d="M16 10.5h.01"/>"#,
            r#""#,
        ),
        MiniIcon::MailOpen => art(
            r#"<path d="M3 9.500l9-6 9 6V18a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#,
            r#"<path d="M3.500 10l8.500 5.500 8.500-5.500"/>"#,
            r#""#,
        ),
        MiniIcon::Inbox => art(
            r#"<rect x="3" y="4" width="18" height="16" rx="3"/>"#,
            r#"<path d="M3 13h5a4 3.500 0 0 0 8 0h5"/>"#,
            r#""#,
        ),
        MiniIcon::UserPlus => art(
            r#"<circle cx="9" cy="8" r="3.5"/><path d="M3 20a6 6 0 0 1 12 0z"/>"#,
            r#""#,
            r#"<path d="M19 8v6M16 11h6"/>"#,
        ),
        MiniIcon::Users => art(
            r#"<circle cx="9" cy="8" r="3.5"/><path d="M3 20a6 6 0 0 1 12 0z"/>"#,
            r#""#,
            r#"<path d="M16 4.800a3.500 3.500 0 0 1 0 6.400M18 14.500a6 6 0 0 1 3 5.500"/>"#,
        ),
        MiniIcon::Video => art(
            r#"<rect x="3" y="6" width="13" height="12" rx="2.5"/>"#,
            r#""#,
            r#"<path d="M16 10.500l5-3v9l-5-3"/>"#,
        ),
        MiniIcon::VideoOff => art(
            r#"<rect x="3" y="6" width="13" height="12" rx="2.5"/>"#,
            r#"<path d="M4 4l16 16"/>"#,
            r#"<path d="M16 10.500l5-3v9l-5-3"/><path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::AtSign => art(
            r#""#,
            r#""#,
            r#"<circle cx="12" cy="12" r="4"/><path d="M16 8v5.500a2.500 2.500 0 0 0 5 0V12a9 9 0 1 0-4 7.500"/>"#,
        ),
        MiniIcon::Stop => art(
            r#"<rect x="6" y="6" width="12" height="12" rx="2.5"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Rewind => art(
            r#"<path d="M11 7l-7 5 7 5z"/><path d="M20 7l-7 5 7 5z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::FastForward => art(
            r#"<path d="M13 7l7 5-7 5z"/><path d="M4 7l7 5-7 5z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Shuffle => art(
            r#""#,
            r#""#,
            r#"<path d="M3 7h3.500c5 0 6 10 11 10H21M3 17h3.500c1.800 0 3-1.300 4-3M13.500 10c1-1.700 2.200-3 4-3H21M18 4l3 3-3 3M18 14l3 3-3 3"/>"#,
        ),
        MiniIcon::Repeat => art(
            r#""#,
            r#""#,
            r#"<path d="M4 11V10a3 3 0 0 1 3-3h13M17 4l3 3-3 3M20 13v1a3 3 0 0 1-3 3H4M7 20l-3-3 3-3"/>"#,
        ),
        MiniIcon::RepeatOne => art(
            r#""#,
            r#""#,
            r#"<path d="M4 11V10a3 3 0 0 1 3-3h13M17 4l3 3-3 3M20 13v1a3 3 0 0 1-3 3H4M7 20l-3-3 3-3M11 10.800l1.500-.8v4"/>"#,
        ),
        MiniIcon::Record => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<circle cx="12" cy="12" r="3.5"/>"#,
            r#""#,
        ),
        MiniIcon::Playlist => art(
            r#""#,
            r#""#,
            r#"<path d="M4 6h13M4 11h13M4 16h6M17 18v-6l4 1.500"/><circle cx="15" cy="18" r="2"/>"#,
        ),
        MiniIcon::Album => art(
            r#"<rect x="3" y="3" width="18" height="18" rx="4"/>"#,
            r#"<circle cx="12" cy="12" r="4.5"/><path d="M12 12h.01"/>"#,
            r#""#,
        ),
        MiniIcon::Radio => art(
            r#"<rect x="3" y="9" width="18" height="11" rx="2.5"/>"#,
            r#"<circle cx="8" cy="14.5" r="2.5"/><path d="M14 12.500h4M14 16.500h4"/>"#,
            r#"<path d="M6 9l11-6"/>"#,
        ),
        MiniIcon::Podcast => art(
            r#"<rect x="9.5" y="9" width="5" height="6" rx="2.5"/>"#,
            r#""#,
            r#"<path d="M7 16.500a7 7 0 1 1 10 0M12 15v6"/>"#,
        ),
        MiniIcon::CameraOff => art(
            r#"<path d="M5 7h2.500L9 5h6l1.500 2H19a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2z"/>"#,
            r#"<circle cx="12" cy="13" r="3.5"/><path d="M4 4l16 16"/>"#,
            r#"<path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::CameraSwitch => art(
            r#"<path d="M5 7h2.500L9 5h6l1.500 2H19a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2z"/>"#,
            r#"<path d="M9 12a3.200 3.200 0 0 1 5.500-1M15 14a3.200 3.200 0 0 1-5.500 1M14.800 8.800V11h-2.200M9.200 17.200V15h2.200"/>"#,
            r#""#,
        ),
        MiniIcon::Flash => art(
            r#"<path d="M13 3L5.500 13.500h5L10 21l8-11h-5z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::FlashOff => art(
            r#"<path d="M13 3L5.500 13.500h5L10 21l8-11h-5z"/>"#,
            r#"<path d="M4 4l16 16"/>"#,
            r#"<path d="M3 3l18 18"/>"#,
        ),
        MiniIcon::ImagePlus => art(
            r#"<path d="M13 4H6a3 3 0 0 0-3 3v11a3 3 0 0 0 3 3h11a3 3 0 0 0 3-3v-7h-4a3 3 0 0 1-3-3z"/>"#,
            r#"<path d="M8 9.5h.01"/><path d="M3.500 17.500L9 13l4 4 3-2.500 4 3"/>"#,
            r#"<path d="M18 2.500v7M14.500 6h7"/>"#,
        ),
        MiniIcon::Film => art(
            r#"<rect x="3" y="4" width="18" height="16" rx="2.5"/>"#,
            r#"<path d="M7.500 4v16M16.500 4v16M3 9h4.500M3 15h4.500M16.500 9H21M16.500 15H21M7.500 12h9"/>"#,
            r#""#,
        ),
        MiniIcon::Fullscreen => art(
            r#""#,
            r#""#,
            r#"<path d="M4 9V6a2 2 0 0 1 2-2h3M15 4h3a2 2 0 0 1 2 2v3M20 15v3a2 2 0 0 1-2 2h-3M9 20H6a2 2 0 0 1-2-2v-3"/>"#,
        ),
        MiniIcon::FullscreenExit => art(
            r#""#,
            r#""#,
            r#"<path d="M9 4v3a2 2 0 0 1-2 2H4M20 9h-3a2 2 0 0 1-2-2V4M15 20v-3a2 2 0 0 1 2-2h3M4 15h3a2 2 0 0 1 2 2v3"/>"#,
        ),
        MiniIcon::PictureInPicture => art(
            r#"<rect x="12" y="12" width="9" height="7" rx="2"/>"#,
            r#""#,
            r#"<path d="M8 19H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v2"/>"#,
        ),
        MiniIcon::CalendarPlus => art(
            r#"<rect x="3" y="5" width="18" height="16" rx="3"/>"#,
            r#"<path d="M3 10h18M12 12.500v6M9 15.500h6"/>"#,
            r#"<path d="M8 3v4M16 3v4"/>"#,
        ),
        MiniIcon::Globe => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M3 12h18M12 3c-6 5-6 13 0 18M12 3c6 5 6 13 0 18"/>"#,
            r#""#,
        ),
        MiniIcon::Store => art(
            r#"<path d="M5 8h14l1 11a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/>"#,
            r#"<path d="M9 11.500a3 3 0 0 0 6 0"/>"#,
            r#"<path d="M8.500 8V7a3.500 3.500 0 0 1 7 0v1"/>"#,
        ),
        MiniIcon::Wallet => art(
            r#"<rect x="3" y="6" width="18" height="14" rx="3"/>"#,
            r#"<path d="M21 10.500h-4.500a2.500 2.500 0 0 0 0 5H21"/>"#,
            r#"<path d="M6 6l10-3a1.500 1.500 0 0 1 2 1.500V6"/>"#,
        ),
        MiniIcon::Maps => art(
            r#"<path d="M3 6.500l6-2.500 6 2.500 6-2.500v13.500l-6 2.500-6-2.500-6 2.500z"/>"#,
            r#"<path d="M9 4v13.500M15 6.500V20"/>"#,
            r#""#,
        ),
        MiniIcon::Compass => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M15.500 8.500l-2 5-5 2 2-5z"/>"#,
            r#""#,
        ),
        MiniIcon::Navigation => art(
            r#"<path d="M20 4L4 11l7 2 2 7z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Backspace => art(
            r#"<path d="M9 5h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H9l-6-7z"/>"#,
            r#"<path d="M11.500 9.500l5 5M16.500 9.500l-5 5"/>"#,
            r#""#,
        ),
        MiniIcon::Shift => art(
            r#"<path d="M12 4l8 8h-4v7H8v-7H4z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Enter => art(
            r#""#,
            r#""#,
            r#"<path d="M19 5v6a3 3 0 0 1-3 3H5M9 10l-4 4 4 4"/>"#,
        ),
        MiniIcon::Emoji => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M9 9.5h.01"/><path d="M15 9.5h.01"/><path d="M8 14q4 4 8 0"/>"#,
            r#""#,
        ),
        MiniIcon::Clipboard => art(
            r#"<rect x="5" y="5" width="14" height="16" rx="3"/>"#,
            r#"<path d="M9 11h6M9 15h4"/>"#,
            r#"<path d="M9 5V4.500A1.500 1.500 0 0 1 10.500 3h3A1.500 1.500 0 0 1 15 4.500V5"/>"#,
        ),
        MiniIcon::Book => art(
            r#"<path d="M5 5a2 2 0 0 1 2-2h12v18H7a2 2 0 0 1-2-2z"/>"#,
            r#"<path d="M5 19a2 2 0 0 1 2-2h12M9 7h6"/>"#,
            r#""#,
        ),
        MiniIcon::Gamepad => art(
            r#"<path d="M8 7h8a5 5 0 0 1 5 5l.500 4a2.500 2.500 0 0 1-4.500 2L15.500 16h-7L7 18a2.500 2.500 0 0 1-4.500-2L3 12a5 5 0 0 1 5-5z"/>"#,
            r#"<path d="M8 10v4M6 12h4"/><path d="M15 11h.01"/><path d="M17.5 13h.01"/>"#,
            r#""#,
        ),
        MiniIcon::Translate => art(
            r#""#,
            r#""#,
            r#"<path d="M3 6h10M8 4v2M11 6c-1 4-4 7-7 8.500M6 9c1 2.500 3 4.500 5.500 5.500M12.500 21l4-10 4 10M14 17.500h5"/>"#,
        ),
        MiniIcon::CloudSun => art(
            r#"<path d="M8 20a3.800 3.800 0 0 1-.400-7.600 5 5 0 0 1 9.600 1.200A3.200 3.200 0 0 1 16.500 20z"/>"#,
            r#""#,
            r#"<path d="M7.500 9a4 4 0 0 1 7.300-1.500M11 2v2M4.500 4.500L6 6M2 11h2M17.500 4.500L16 6"/>"#,
        ),
        MiniIcon::Cloudy => art(
            r#"<path d="M6 20a3.800 3.800 0 0 1-.400-7.600 5.200 5.200 0 0 1 10 1.200A3.200 3.200 0 0 1 15.500 20z"/>"#,
            r#""#,
            r#"<path d="M9 8.500a5 5 0 0 1 9.300 1.200A3.300 3.300 0 0 1 19 16"/>"#,
        ),
        MiniIcon::Rain => art(
            r#"<path d="M7 16a4 4 0 0 1-.400-8 5.500 5.500 0 0 1 10.500 1.300A3.400 3.400 0 0 1 16.500 16z"/>"#,
            r#""#,
            r#"<path d="M8 18.500L7 21.500M12.500 18.500l-1 3M17 18.500l-1 3"/>"#,
        ),
        MiniIcon::Drizzle => art(
            r#"<path d="M7 16a4 4 0 0 1-.400-8 5.500 5.500 0 0 1 10.500 1.300A3.400 3.400 0 0 1 16.500 16z"/>"#,
            r#""#,
            r#"<path d="M8 19h.01"/><path d="M12 19h.01"/><path d="M16 19h.01"/><path d="M10 22h.01"/><path d="M14 22h.01"/>"#,
        ),
        MiniIcon::Thunderstorm => art(
            r#"<path d="M7 16a4 4 0 0 1-.400-8 5.500 5.500 0 0 1 10.500 1.300A3.400 3.400 0 0 1 16.500 16z"/>"#,
            r#""#,
            r#"<path d="M13 16l-3 3.500h4L11 23"/>"#,
        ),
        MiniIcon::Snow => art(
            r#"<path d="M7 16a4 4 0 0 1-.400-8 5.500 5.500 0 0 1 10.500 1.300A3.400 3.400 0 0 1 16.500 16z"/>"#,
            r#""#,
            r#"<path d="M8 19h.01"/><path d="M16 19h.01"/><path d="M12 22h.01"/><path d="M12 17.800v2.400M10.800 19h2.400"/>"#,
        ),
        MiniIcon::Fog => art(
            r#"<path d="M7 16a4 4 0 0 1-.400-8 5.500 5.500 0 0 1 10.500 1.300A3.400 3.400 0 0 1 16.500 16z"/>"#,
            r#""#,
            r#"<path d="M5 19h14M7 22h10"/>"#,
        ),
        MiniIcon::Wind => art(
            r#""#,
            r#""#,
            r#"<path d="M3 8h10a2.500 2.500 0 1 0-2.500-2.500M3 12h15a2.500 2.500 0 1 1-2.500 2.500M3 16h7a2.500 2.500 0 1 1-2.500 2.500"/>"#,
        ),
        MiniIcon::Sunrise => art(
            r#"<path d="M7 17a5 5 0 0 1 10 0z"/>"#,
            r#""#,
            r#"<path d="M3 17h2M19 17h2M5.500 10.500L7 12M18.500 10.500L17 12M12 9V3M9 6l3-3 3 3M3 21h18"/>"#,
        ),
        MiniIcon::Sunset => art(
            r#"<path d="M7 17a5 5 0 0 1 10 0z"/>"#,
            r#""#,
            r#"<path d="M3 17h2M19 17h2M5.500 10.500L7 12M18.500 10.500L17 12M12 3v6M9 6l3 3 3-3M3 21h18"/>"#,
        ),
        MiniIcon::MoonStars => art(
            r#"<path d="M17 15.500A7.500 7.500 0 0 1 8.500 5a7.500 7.500 0 1 0 8.500 10.500z"/>"#,
            r#""#,
            r#"<path d="M17 3v5M14.500 5.500h5M20 11v2M19 12h2"/>"#,
        ),
        MiniIcon::Umbrella => art(
            r#"<path d="M3 12a9 9 0 0 1 18 0z"/>"#,
            r#""#,
            r#"<path d="M12 3v0M12 12v6.500a2.500 2.500 0 0 1-5 0"/>"#,
        ),
        MiniIcon::Steps => art(
            r#"<path d="M6 4c2 0 3 2 3 4.500S8.500 13 7 13H5.500C4.500 11 3.500 9.500 3.500 7.500S4.500 4 6 4z"/><path d="M18 8c-2 0-3 2-3 4.500S15.500 17 17 17h1.500c1-2 2-3.500 2-5.500S19.500 8 18 8z"/>"#,
            r#""#,
            r#"<path d="M5.500 16.500h2M16.500 20.500h2"/>"#,
        ),
        MiniIcon::Flame => art(
            r#"<path d="M12 3c1 3.500 6 6 6 11a6 6 0 0 1-12 0c0-2.500 1.500-4.500 3-6 .200 2 1 3 2 3.500C11 8.500 11 6 12 3z"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::HeartPulse => art(
            r#"<path d="M12 20C6 16 3 12.500 3 9a4.500 4.500 0 0 1 9-1.500A4.500 4.500 0 0 1 21 9c0 3.500-3 7-9 11z"/>"#,
            r#"<path d="M3.500 11.500H8l1.500-3 3 6 1.500-3h6.500"/>"#,
            r#""#,
        ),
        MiniIcon::Bed => art(
            r#"<rect x="3" y="11" width="18" height="6" rx="2"/>"#,
            r#"<path d="M11 11v3H3"/>"#,
            r#"<path d="M3 6v14M21 17v3M6 11V9.500A1.500 1.500 0 0 1 7.500 8h2A1.500 1.500 0 0 1 11 9.500V11"/>"#,
        ),
        MiniIcon::Dumbbell => art(
            r#"<rect x="5" y="7" width="3" height="10" rx="1.5"/><rect x="16" y="7" width="3" height="10" rx="1.5"/>"#,
            r#""#,
            r#"<path d="M8 12h8M2.500 10v4M21.500 10v4"/>"#,
        ),
        MiniIcon::Bike => art(
            r#""#,
            r#""#,
            r#"<circle cx="6" cy="16" r="3.5"/><circle cx="18" cy="16" r="3.5"/><path d="M6 16l4-7h6l2 7M10 9l3 7H6M16 9l-1-3h-2M9 6h2"/>"#,
        ),
        MiniIcon::Run => art(
            r#"<circle cx="15" cy="4.5" r="2"/>"#,
            r#""#,
            r#"<path d="M12.500 8.500l-2.500 5.500 3.500 2.500v5M12.500 8.500L9 9l-2 3M12.500 8.500l2.500 3.500h3.500M10 14l-2 4H4"/>"#,
        ),
        MiniIcon::Toggle => art(
            r#"<rect x="2" y="7" width="20" height="10" rx="5"/>"#,
            r#"<circle cx="17" cy="12" r="2.8"/>"#,
            r#""#,
        ),
        MiniIcon::LayoutGrid => art(
            r#"<rect x="3" y="3" width="8" height="8" rx="2"/><rect x="13" y="3" width="8" height="5" rx="2"/><rect x="13" y="10" width="8" height="11" rx="2"/><rect x="3" y="13" width="8" height="8" rx="2"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::Sidebar => art(
            r#"<rect x="3" y="4" width="18" height="16" rx="3"/>"#,
            r#"<path d="M9 4v16M5.500 8h1M5.500 11h1"/>"#,
            r#""#,
        ),
        MiniIcon::Table => art(
            r#"<rect x="3" y="4" width="18" height="16" rx="3"/>"#,
            r#"<path d="M3 10h18M3 15h18M9 10v10M15 10v10"/>"#,
            r#""#,
        ),
        MiniIcon::ChartBar => art(
            r#"<rect x="4" y="12" width="4" height="8" rx="1"/><rect x="10" y="4" width="4" height="16" rx="1"/><rect x="16" y="9" width="4" height="11" rx="1"/>"#,
            r#""#,
            r#""#,
        ),
        MiniIcon::ChartLine => art(
            r#""#,
            r#""#,
            r#"<path d="M4 4v14a2 2 0 0 0 2 2h14M7.500 15l3.500-5 3 3 5-6"/>"#,
        ),
        MiniIcon::ChartPie => art(
            r#"<path d="M11 4a8.500 8.500 0 1 0 9 9h-9z"/>"#,
            r#""#,
            r#"<path d="M15 3a7.500 7.500 0 0 1 6 6h-6z"/>"#,
        ),
        MiniIcon::Code => art(
            r#""#,
            r#""#,
            r#"<path d="M8 7l-5 5 5 5M16 7l5 5-5 5M14 5l-4 14"/>"#,
        ),
        MiniIcon::Command => art(
            r#""#,
            r#""#,
            r#"<path d="M9 9h6v6H9zM9 9V6.500A2.500 2.500 0 1 0 6.500 9zM15 9V6.500A2.500 2.500 0 1 1 17.500 9zM9 15v2.500A2.500 2.500 0 1 1 6.500 15zM15 15v2.500a2.500 2.500 0 1 0 2.500-2.500z"/>"#,
        ),
        MiniIcon::Touch => art(
            r#"<path d="M9.500 21l-4-5.500a1.600 1.600 0 0 1 2.500-2l1.500 1.500V7a1.700 1.700 0 0 1 3.400 0v5l4.600 1a2 2 0 0 1 1.500 2.300L18 21z"/>"#,
            r#""#,
            r#"<path d="M6.500 8a4.800 4.800 0 1 1 9.400-.5"/>"#,
        ),
        MiniIcon::Swipe => art(
            r#"<path d="M10.500 22l-4-5a1.600 1.600 0 0 1 2.500-2l1.500 1.500V10a1.700 1.700 0 0 1 3.400 0v4.500l3.600.800a2 2 0 0 1 1.500 2.300L18 22z"/>"#,
            r#""#,
            r#"<path d="M4 5h16M7 2L4 5l3 3M17 2l3 3-3 3"/>"#,
        ),
        MiniIcon::Accessibility => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M12 7.5h.01"/><path d="M7 10l5 1 5-1M12 11v3l-2.500 4.500M12 14l2.500 4.500"/>"#,
            r#""#,
        ),
        MiniIcon::Language => art(
            r#"<circle cx="12" cy="12" r="9"/>"#,
            r#"<path d="M8 16l4-9 4 9M9.500 13h5"/>"#,
            r#""#,
        ),
        MiniIcon::Mouse => art(
            r#"<rect x="6" y="3" width="12" height="18" rx="6"/>"#,
            r#"<path d="M12 7v4"/>"#,
            r#""#,
        ),
        MiniIcon::Gift => art(
            r#"<rect x="4" y="9" width="16" height="12" rx="2"/>"#,
            r#"<path d="M12 9v12M4 13h16"/>"#,
            r#"<path d="M12 9C9 9 7 8 7 6s3.500-2.500 5 3c1.500-5.500 5-5 5-3s-2 3-5 3z"/>"#,
        ),
        MiniIcon::Cart => art(
            r#"<path d="M6 7h15l-2 8.500H8z"/>"#,
            r#""#,
            r#"<path d="M2.500 3.500H5L8 15.500"/><circle cx="9" cy="20" r="1.3"/><circle cx="17.5" cy="20" r="1.3"/>"#,
        ),
        MiniIcon::CreditCard => art(
            r#"<rect x="2" y="5" width="20" height="14" rx="3"/>"#,
            r#"<path d="M2 10h20M6 15h4"/>"#,
            r#""#,
        ),
        MiniIcon::Tag => art(
            r#"<path d="M3 5a2 2 0 0 1 2-2h6.500l9 9a2 2 0 0 1 0 3l-5.500 5.500a2 2 0 0 1-3 0l-9-9z"/>"#,
            r#"<circle cx="8" cy="8" r="1.5"/>"#,
            r#""#,
        ),
        MiniIcon::CalendarClock => art(
            r#"<path d="M6 5h12a3 3 0 0 1 3 3v3a6.500 6.500 0 0 0-9 10H6a3 3 0 0 1-3-3V8a3 3 0 0 1 3-3z"/>"#,
            r#"<path d="M3 10h18"/>"#,
            r#"<circle cx="17" cy="17" r="4.5"/><path d="M17 15v2l1.500 1M8 3v4M16 3v4"/>"#,
        ),
    }
}
