use crate::{
    live::{Kind, Line},
    model::Config,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const ALERTS: [&str; 6] = ["Follow", "Join", "Like", "Gift", "Gift besar", "Share"];
pub const CUES: [&str; 4] = ["Follow", "Gift", "Mention", "Koneksi putus"];
pub const PALETTE: [u32; 8] = [
    0x61efd5, 0x8abaff, 0xff80a9, 0xffca85, 0xc5a8ff, 0x92edff, 0xf5f7ff, 0xbcf885,
];
pub const COLORS: [&str; 8] = [
    "Mint", "Biru", "Pink", "Emas", "Ungu", "Es", "Putih", "Lime",
];
pub const FONTS: [&str; 4] = ["Segoe UI", "Arial", "Verdana", "Tahoma"];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Flag {
    Ticker,
    Eco,
    MinTray,
    PersistentRetry,
    Viewers,
    Likes,
    Follows,
    Elapsed,
    ChatCount,
    GiftCount,
    Peak,
    Question,
    Mention,
    Moderator,
    Fan,
    New,
    Collapse,
    Links,
    Emoji,
    Shadow,
    Outline,
    Right,
    Top,
    Stamp,
    AlertBottom,
    Sound,
    Cue(usize),
    AutoPreset,
    AutoConnect,
    Wait,
    Disabled(usize),
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Words,
    Blocked,
    Muted,
    Vip,
    Preset,
    Exe,
    Account,
    CustomColor,
    Wav(usize),
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    Font,
    Weight,
    Name,
    Status,
    Color(usize),
    Output,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Index,
    Layout,
    Style,
    Alerts,
    Filter,
    Stats,
    Audio,
    Presets,
    Connect,
    Keys,
    Desktop,
    Diagnostics,
    About,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub exe: String,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: i32,
    pub height: i32,
    pub size: i32,
    pub opacity: i32,
    pub font: usize,
    pub weight: usize,
    pub radius: i32,
    pub gap: i32,
    pub right: bool,
    pub top: bool,
}
impl Preset {
    pub fn from(c: &Config) -> Self {
        let o = &c.extra;
        Self {
            name: o.preset.clone(),
            exe: o.exe.clone(),
            x: c.x,
            y: c.y,
            width: c.width,
            height: c.height,
            size: c.game_font,
            opacity: c.game_opacity,
            font: o.font,
            weight: o.weight,
            radius: o.radius,
            gap: o.gap,
            right: o.on(Flag::Right),
            top: o.on(Flag::Top),
        }
    }
    pub fn apply(&self, c: &mut Config) {
        use crate::model::Setting::*;
        c.x = self.x;
        c.y = self.y;
        for (k, v) in [
            (Width, self.width),
            (Height, self.height),
            (GameFont, self.size),
            (GameAlpha, self.opacity),
            (Radius, self.radius),
            (Gap, self.gap),
        ] {
            c.set(k, v)
        }
        let o = &mut c.extra;
        o.font = self.font % FONTS.len();
        o.weight = self.weight % 3;
        o.set(Flag::Right, self.right);
        o.set(Flag::Top, self.top);
        o.preset = self.name.clone();
        o.exe = self.exe.clone();
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    pub keys: [u16; 5],
    pub flags: BTreeSet<Flag>,
    pub font: usize,
    pub weight: usize,
    pub name: usize,
    pub status: usize,
    pub radius: i32,
    pub gap: i32,
    pub cap: i32,
    pub volume: i32,
    pub alert_size: i32,
    pub alert_opacity: i32,
    pub seconds: [i32; 6],
    pub colors: [usize; 6],
    pub output: String,
    pub wav: [String; 4],
    pub words: String,
    pub blocked: String,
    pub muted: String,
    pub vip: String,
    pub account: String,
    pub custom_color: String,
    pub presets: Vec<Preset>,
    pub preset: String,
    pub exe: String,
}
impl Default for Options {
    fn default() -> Self {
        use Flag::*;
        Self {
            keys: DEFAULT_KEYS,
            flags: [
                Viewers,
                Likes,
                Elapsed,
                Mention,
                Moderator,
                Fan,
                Question,
                Outline,
                Cue(0),
                Cue(1),
                Cue(2),
                Cue(3),
            ]
            .into(),
            font: 0,
            weight: 2,
            name: 0,
            status: 1,
            radius: 7,
            gap: 5,
            cap: 0,
            volume: 25,
            alert_size: 14,
            alert_opacity: 83,
            seconds: [12, 4, 4, 15, 25, 5],
            colors: [4, 0, 2, 3, 7, 1],
            output: String::new(),
            wav: Default::default(),
            words: String::new(),
            blocked: String::new(),
            muted: String::new(),
            vip: String::new(),
            account: String::new(),
            custom_color: "61EFD5".into(),
            presets: Vec::new(),
            preset: String::new(),
            exe: String::new(),
        }
    }
}
impl Options {
    pub fn on(&self, f: Flag) -> bool {
        self.flags.contains(&f)
    }
    pub fn set(&mut self, f: Flag, value: bool) {
        if value {
            self.flags.insert(f);
        } else {
            self.flags.remove(&f);
        }
    }
    pub fn field(&mut self, k: Field) -> &mut String {
        use Field::*;
        match k {
            Words => &mut self.words,
            Blocked => &mut self.blocked,
            Muted => &mut self.muted,
            Vip => &mut self.vip,
            Preset => &mut self.preset,
            Exe => &mut self.exe,
            Account => &mut self.account,
            CustomColor => &mut self.custom_color,
            Wav(i) => &mut self.wav[i],
        }
    }
    pub fn cycle(&mut self, k: Choice, devices: &[String]) {
        let (v, n) = match k {
            Choice::Font => (&mut self.font, FONTS.len()),
            Choice::Weight => (&mut self.weight, 3),
            Choice::Name => (&mut self.name, 3),
            Choice::Status => (&mut self.status, 3),
            Choice::Color(i) => (&mut self.colors[i], PALETTE.len()),
            Choice::Output => {
                self.output = devices
                    .iter()
                    .position(|d| *d == self.output)
                    .and_then(|i| devices.get(i + 1))
                    .cloned()
                    .unwrap_or_default();
                return;
            }
        };
        *v = (*v + 1) % n;
    }
    pub fn normalize(&mut self) {
        if self
            .keys
            .iter()
            .enumerate()
            .any(|(i, &k)| key_name(k).is_none() || self.keys[..i].contains(&k))
        {
            self.keys = DEFAULT_KEYS;
        }
        self.font %= FONTS.len();
        self.weight %= 3;
        self.status %= 3;
        self.name %= 3;
        for color in &mut self.colors {
            *color %= PALETTE.len()
        }
        self.presets.truncate(16);
    }
    pub fn highlight(&self, l: &Line) -> Option<(&'static str, u32)> {
        use Flag::*;
        if matches_user(&self.vip, l) {
            Some(("VIP", PALETTE[3]))
        } else if l.mention && self.on(Mention) {
            Some(("MENTION", PALETTE[2]))
        } else if l.moderator && self.on(Moderator) {
            Some(("MOD", PALETTE[0]))
        } else if !self.words.is_empty() && contains(&self.words, &l.body.to_lowercase()) {
            Some(("PENTING", PALETTE[7]))
        } else if self.on(Question) && l.body.contains(['?', '？']) {
            Some(("TANYA", PALETTE[1]))
        } else if self.on(Fan) && l.fan_level > 0 {
            Some(("FAN", PALETTE[4]))
        } else if self.on(New) && l.first {
            Some(("BARU", PALETTE[5]))
        } else {
            None
        }
    }
    pub fn blocks(&self, l: &Line) -> bool {
        if matches_user(&self.muted, l) {
            return true;
        }
        if l.kind != Kind::Chat {
            return false;
        }
        if self.blocked.is_empty() && !self.on(Flag::Links) && !self.on(Flag::Emoji) {
            return false;
        }
        let text = l.body.to_lowercase();
        contains(&self.blocked, &text)
            || (self.on(Flag::Links)
                && [
                    "http://",
                    "https://",
                    "www.",
                    "discord.gg/",
                    "t.me/",
                    ".com/",
                    ".id/",
                ]
                .iter()
                .any(|x| text.contains(x)))
            || (self.on(Flag::Emoji)
                && text
                    .chars()
                    .filter(|&c| matches!(c,'\u{1f000}'..='\u{1faff}'|'\u{2600}'..='\u{27bf}'))
                    .take(8)
                    .count()
                    >= 8)
    }
}
fn contains(list: &str, s: &str) -> bool {
    list.split(',')
        .map(str::trim)
        .any(|w| !w.is_empty() && s.contains(&w.to_lowercase()))
}
fn matches_user(list: &str, l: &Line) -> bool {
    if list.is_empty() {
        return false;
    }
    let name = if !l.handle.is_empty() {
        &l.handle
    } else {
        &l.name
    };
    list.split(',')
        .map(|s| s.trim().trim_start_matches('@'))
        .any(|s| !s.is_empty() && name.eq_ignore_ascii_case(s))
}
pub fn mentioned(text: &str, user: &str) -> bool {
    if user.is_empty() {
        return false;
    }
    text.match_indices('@').any(|(pos, _)| {
        let valid = |c: char| c.is_ascii_alphanumeric() || c == '_';
        if text[..pos].chars().next_back().is_some_and(valid) {
            return false;
        }
        let tail = &text[pos + 1..];
        tail.get(..user.len())
            .is_some_and(|s| s.eq_ignore_ascii_case(user))
            && {
                let rest = &tail[user.len()..];
                !rest.starts_with(valid)
                    && !rest.strip_prefix('.').is_some_and(|r| r.starts_with(valid))
            }
    })
}
pub fn slot(l: &Line) -> usize {
    match l.kind {
        Kind::Follow => 0,
        Kind::Join => 1,
        Kind::Like => 2,
        Kind::Gift if l.diamonds.saturating_mul(l.count) >= 100 => 4,
        Kind::Gift => 3,
        Kind::Share => 5,
        Kind::Chat => unreachable!(),
    }
}
pub const DEFAULT_KEYS: [u16; 5] = [119, 120, 121, 122, 34];
pub fn key_name(k: u16) -> Option<String> {
    match k {
        112..=122 => Some(format!("F{}", k - 111)),
        33 => Some("PgUp".into()),
        34 => Some("PgDn".into()),
        35 => Some("End".into()),
        36 => Some("Home".into()),
        48..=57 | 65..=90 => Some((k as u8 as char).to_string()),
        _ => None,
    }
}
impl Options {
    pub fn key(&self, i: usize) -> String {
        key_name(self.keys[i]).unwrap_or_else(|| "?".into())
    }
    pub fn chord(&self, i: usize) -> String {
        format!("Ctrl + Shift + {}", self.key(i))
    }
}
