//! Parser `/proc/<pid>/maps` untuk memetakan region memori proses.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapRegion {
    pub start: u64,
    pub end: u64,
    pub perms: String,
    pub pathname: String,
}

impl MapRegion {
    pub fn len(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_readable(&self) -> bool {
        self.perms.as_bytes().first() == Some(&b'r')
    }

    pub fn is_writable(&self) -> bool {
        self.perms.as_bytes().get(1) == Some(&b'w')
    }

    pub fn is_private(&self) -> bool {
        self.perms.as_bytes().get(3) == Some(&b'p')
    }

    /// Region data aplikasi (`rw-p`), tempat heap/stack/anonymous state disimpan.
    pub fn is_scannable(&self) -> bool {
        self.is_readable() && self.is_writable() && self.is_private() && !self.is_empty()
    }
}

/// Parse seluruh isi `/proc/<pid>/maps`.
pub fn parse_maps(text: &str) -> Vec<MapRegion> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(range) = parts.next() else { continue };
        let Some(perms) = parts.next() else { continue };
        // Lewati offset, dev, inode
        let _ = (parts.next(), parts.next(), parts.next());
        let pathname = parts.collect::<Vec<_>>().join(" ");

        let Some((s_str, e_str)) = range.split_once('-') else { continue };
        let (Ok(start), Ok(end)) = (u64::from_str_radix(s_str, 16), u64::from_str_radix(e_str, 16))
        else {
            continue;
        };
        out.push(MapRegion {
            start,
            end,
            perms: perms.to_string(),
            pathname,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_typical_maps_and_filters_scannable() {
        let sample = "\
12c00000-14c00000 rw-p 00000000 00:00 0 [anon:dalvik-main space]
7f10000000-7f10004000 r-xp 00000000 07:00 123 /system/lib64/libc.so
7ffc000000-7ffc021000 rw-p 00000000 00:00 0 [stack]
";
        let regions = parse_maps(sample);
        assert_eq!(regions.len(), 3);
        assert!(regions[0].is_scannable());
        assert_eq!(regions[0].pathname, "[anon:dalvik-main space]");
        assert!(!regions[1].is_scannable());
        assert!(regions[2].is_scannable());
        assert_eq!(regions[2].len(), 0x21000);
    }
}
