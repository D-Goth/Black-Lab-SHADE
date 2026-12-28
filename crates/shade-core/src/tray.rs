use tiny_skia::Pixmap;

const SIGN: u32 = 0x3475_3423;
const MESSAGE: u32 = 0x01;
const ICON: u32 = 0x02;
const TIP: u32 = 0x04;
const STATE: u32 = 0x08;
const INFO: u32 = 0x10;
const GUID: u32 = 0x20;

// [ZNE-01]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Notice {
    pub op: u32,
    pub hwnd: u32,
    pub uid: u32,
    pub flags: u32,
    pub callback: u32,
    pub icon: u32,
    pub tip: String,
    pub hidden: Option<bool>,
    pub text: String,
    pub title: String,
    pub version: u32,
    pub guid: [u8; 16],
}

fn word(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4)?.try_into().ok().map(u32::from_le_bytes)
}

fn text(b: &[u8], at: usize, n: usize) -> Option<String> {
    let v: Vec<u16> = b.get(at..at + n * 2)?.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
    Some(String::from_utf16_lossy(&v))
}

// [ZNE-02]
pub fn parse(block: &[u8]) -> Option<Notice> {
    if word(block, 0)? != SIGN {
        return None;
    }
    let op = word(block, 4).filter(|o| *o <= 4)?;
    let b = &block[8..];
    let mut n = Notice { op, hwnd: word(b, 4)?, uid: word(b, 8)?, flags: word(b, 12)?, callback: word(b, 16)?, icon: word(b, 20)?, ..Default::default() };
    if n.flags & TIP != 0 {
        n.tip = text(b, 0x18, 128).or_else(|| text(b, 0x18, 64)).unwrap_or_default();
    }
    if n.flags & STATE != 0 {
        n.hidden = word(b, 0x118).zip(word(b, 0x11C)).filter(|s| s.1 & 1 != 0).map(|s| s.0 & 1 != 0);
    }
    if n.flags & INFO != 0 {
        n.text = text(b, 0x120, 256).unwrap_or_default();
        n.title = text(b, 0x324, 64).unwrap_or_default();
    }
    n.version = word(b, 0x320).unwrap_or(0);
    if n.flags & GUID != 0 {
        n.guid = b.get(0x3A8..0x3B8)?.try_into().ok()?;
    }
    Some(n)
}

// [ZNE-03]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Icon {
    pub hwnd: u32,
    pub uid: u32,
    pub guid: [u8; 16],
    pub callback: u32,
    pub version: u32,
    pub tip: String,
    pub hidden: bool,
    pub picture: Option<Pixmap>,
    pub program: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bubble {
    pub hwnd: u32,
    pub uid: u32,
    pub title: String,
    pub text: String,
}

#[derive(Debug, Default)]
pub struct Tray {
    pub icons: Vec<Icon>,
    pub bubbles: Vec<Bubble>,
}

impl Tray {
    pub fn find(&self, n: &Notice) -> Option<usize> {
        let id = n.flags & GUID != 0 && n.guid != [0; 16];
        self.icons.iter().position(|i| if id { i.guid == n.guid } else { i.hwnd == n.hwnd && i.uid == n.uid })
    }

    // [ZNE-04]
    pub fn apply(&mut self, n: &Notice, picture: Option<Pixmap>, program: impl FnOnce() -> String) -> bool {
        let at = self.find(n);
        let i = match (n.op, at) {
            (0, Some(_)) => return false,
            (0, None) if self.icons.len() >= 256 => return false,
            (0, None) => {
                self.icons.push(Icon { hwnd: n.hwnd, uid: n.uid, guid: n.guid, program: program(), ..Default::default() });
                self.icons.len() - 1
            }
            (2, Some(i)) => {
                self.icons.remove(i);
                return true;
            }
            (4, Some(i)) => {
                self.icons[i].version = n.version;
                return true;
            }
            (3, at) => return at.is_some(),
            (_, Some(i)) => i,
            _ => return false,
        };
        let i = &mut self.icons[i];
        if n.hwnd != 0 {
            i.hwnd = n.hwnd;
        }
        if n.flags & MESSAGE != 0 {
            i.callback = n.callback;
        }
        if n.flags & ICON != 0 {
            i.picture = picture;
        }
        if n.flags & TIP != 0 {
            i.tip.clone_from(&n.tip);
        }
        if let Some(h) = n.hidden {
            i.hidden = h;
        }
        if n.flags & INFO != 0 && !n.text.is_empty() {
            self.bubbles.push(Bubble { hwnd: i.hwnd, uid: i.uid, title: n.title.clone(), text: n.text.clone() });
        }
        true
    }
}

// [ZNE-05]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Touch {
    Left,
    Double,
    Right,
    Middle,
    Over,
}

impl Icon {
    pub fn calls(&self, t: Touch, x: i32, y: i32) -> Vec<(usize, isize)> {
        let modern = self.version >= 3;
        let mut v: Vec<u32> = match t {
            Touch::Left => vec![0x201, 0x202],
            Touch::Double => vec![0x203, 0x202],
            Touch::Right => vec![0x204, 0x205],
            Touch::Middle => vec![0x207, 0x208],
            Touch::Over => vec![0x200],
        };
        match t {
            Touch::Left | Touch::Double if modern => v.push(0x400),
            Touch::Right if modern => v.push(0x7B),
            _ => {}
        }
        v.into_iter()
            .map(|e| {
                if self.version >= 4 {
                    ((x as u16 as usize) | (y as u16 as usize) << 16, (e & 0xFFFF | (self.uid & 0xFFFF) << 16) as i32 as isize)
                } else {
                    (self.uid as usize, e as isize)
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(op: u32, uid: u32, flags: u32, tip: &str) -> Vec<u8> {
        let mut b = vec![0u8; 964];
        let mut put = |at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        for (at, v) in
            [(0, SIGN), (4, op), (8, 956), (12, 0x1234), (16, uid), (20, flags), (24, 0x8001), (28, 0x77), (8 + 0x118, 1), (8 + 0x11C, 1), (8 + 0x320, 4)]
        {
            put(at, v);
        }
        for (i, c) in tip.encode_utf16().enumerate() {
            b[8 + 0x18 + i * 2..][..2].copy_from_slice(&c.to_le_bytes());
        }
        b
    }

    #[test]
    fn vie_d_une_icone() {
        let mut t = Tray::default();
        let n = parse(&block(0, 5, MESSAGE | ICON | TIP, "Été : 3 messages")).unwrap();
        assert_eq!((n.hwnd, n.uid, n.icon, n.tip.as_str()), (0x1234, 5, 0x77, "Été : 3 messages"));
        assert!(t.apply(&n, None, || "a.exe".into()) && !t.apply(&n, None, String::new));
        assert!(t.apply(&parse(&block(4, 5, 0, "")).unwrap(), None, String::new));
        assert!(t.apply(&parse(&block(1, 5, STATE, "")).unwrap(), None, String::new));
        let i = &t.icons[0];
        assert_eq!((i.version, i.hidden, i.callback, i.program.as_str()), (4, true, 0x8001, "a.exe"));
        assert_eq!(i.calls(Touch::Right, -10, 20), [0x204, 0x205, 0x7B].map(|e| (0x14_FFF6, 0x5_0000 | e)));
        assert!(!t.apply(&parse(&block(1, 9, TIP, "x")).unwrap(), None, String::new));
        assert!(t.apply(&parse(&block(2, 5, 0, "")).unwrap(), None, String::new) && t.icons.is_empty());
    }

    #[test]
    fn blocs_abimes_sans_erreur() {
        let b = block(0, 1, 0x3F, "abc");
        for n in 0..b.len() {
            let _ = parse(&b[..n]);
        }
        assert!(parse(&[0; 964]).is_none() && parse(&block(9, 1, 0, "")).is_none());
        let i = Icon { uid: 7, ..Default::default() };
        assert_eq!(i.calls(Touch::Left, 1, 2), [(7, 0x201), (7, 0x202)]);
    }
}
