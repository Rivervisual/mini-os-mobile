//! Protokol kontrol teks antara shell dan runner.
//!   shell -> runner :
//!     "F <pkg>" (fokus), "B <pkg>" (blur), "C <pkg>" (tutup),
//!     "Z" (freeze segera + reclaim), "R <mb>" (ubah batas RAM cgroup), "S" (stop container)
//!   runner -> shell : "L <pkg>" (launch)
//! Notifikasi guest -> host: "<pkg>\t<title>\t<text>"

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum FocusEvent {
    Focused(String),
    Blurred(String),
    Closed(String),
    FreezeNow,
    SetRamCap(u32),
    Stop,
}

pub fn parse_focus(line: &str) -> Option<FocusEvent> {
    let t = line.trim();
    if t == "Z" {
        return Some(FocusEvent::FreezeNow);
    }
    if t == "S" {
        return Some(FocusEvent::Stop);
    }
    let (k, arg) = t.split_once(' ')?;
    let arg = arg.trim();
    match k {
        "F" => Some(FocusEvent::Focused(arg.to_string())),
        "B" => Some(FocusEvent::Blurred(arg.to_string())),
        "C" => Some(FocusEvent::Closed(arg.to_string())),
        "R" => arg.parse::<u32>().ok().map(FocusEvent::SetRamCap),
        _ => None,
    }
}

pub fn launch_line(pkg: &str) -> String {
    format!("L {pkg}\n")
}

#[derive(Debug, PartialEq, Eq)]
pub struct Notification {
    pub pkg: String,
    pub title: String,
    pub text: String,
}

pub fn parse_notification(line: &str) -> Option<Notification> {
    let mut p = line.splitn(3, '\t');
    Some(Notification { pkg: p.next()?.into(), title: p.next()?.into(), text: p.next()?.into() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus() {
        assert_eq!(parse_focus("B com.x\n"), Some(FocusEvent::Blurred("com.x".into())));
        assert_eq!(parse_focus("Z\n"), Some(FocusEvent::FreezeNow));
        assert_eq!(parse_focus("R 512\n"), Some(FocusEvent::SetRamCap(512)));
        assert_eq!(parse_focus("S\n"), Some(FocusEvent::Stop));
        assert_eq!(parse_focus("zzz"), None);
        assert_eq!(launch_line("a.b"), "L a.b\n");
    }
    #[test]
    fn notif() {
        let n = parse_notification("com.wa\tHalo\tPesan baru").unwrap();
        assert_eq!(n.title, "Halo");
        assert!(parse_notification("x\ty").is_none());
    }
}
