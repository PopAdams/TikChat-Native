use crate::options::{ALERTS, CUES, Choice, FONTS, Field, Flag, Options, PALETTE, Page};
use crate::{
    live::{Kind, Line},
    model::{Model, Setting, Stage},
    paint::*,
};
use Setting::*;
const BG: u32 = 0x10131f;
const CARD: u32 = 0x1b2032;
const BORDER: u32 = 0x30384e;
const FG: u32 = 0xf5f7ff;
const DIM: u32 = 0xaeb8ce;
const MINT: u32 = 0x61efd5;
const PINK: u32 = 0xff80a9;
const LILAC: u32 = 0xc5a8ff;
const GOLD: u32 = 0xffca85;
const BLACK: u32 = 0x06101c;
const VANISH: u32 = 0x070b15;
const BLUE: u32 = 0x8abaff;
const COLORS: [u32; 6] = [MINT, BLUE, PINK, GOLD, LILAC, 0x92edff];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Action {
    #[default]
    None,
    User,
    Clear,
    Connect,
    Stop,
    Close,
    Minimize,
    Settings,
    Game,
    Page(Page),
    Toggle(Flag),
    Cycle(Choice),
    Text(Field),
    SavePreset,
    LoadPreset(usize),
    DeletePreset(usize),
    TestSound(usize),
    Browse(Field),
    Summary,
    Export,
    Home,
    Startup,
    Bind(usize),
    DefaultKeys,
    ImportProfile,
    ExportProfile,
    Reset,
    Auto,
    Obs,
    Tab(bool),
    Latest,
    Corner(u8),
    Slide(Setting),
    Edit(Setting),
}
#[derive(Default)]
pub struct Ui {
    pub hits: Vec<(Action, Rect)>,
    pub hover: Action,
    pub focus: Action,
    pub buffer: String,
    pub select_all: bool,
    pub max_scroll: f32,
    pub max_settings: f32,
    pub keyboard: bool,
    pub input_active: bool,
}
impl Ui {
    pub fn hit(&self, x: f32, y: f32) -> Action {
        self.hits
            .iter()
            .rev()
            .find(|(a, r)| {
                contains(*r, x, y)
                    && (y >= 53.
                        || matches!(
                            a,
                            Action::Page(Page::Index)
                                | Action::Settings
                                | Action::Minimize
                                | Action::Close
                                | Action::Home
                                | Action::Stop
                        ))
            })
            .map(|t| t.0)
            .unwrap_or_default()
    }
    pub fn area(&self, a: Action) -> Option<Rect> {
        self.hits.iter().find(|(k, _)| *k == a).map(|t| t.1)
    }
    fn add(&mut self, c: &Canvas, r: Rect, a: Action) {
        self.hits.push((a, r));
        if self.focus == a && self.keyboard {
            c.border(r, 7., MINT);
        }
    }
    fn btn(&mut self, c: &Canvas, r: Rect, a: Action, s: &str, fill: u32, ink: u32) {
        c.fill(r, 9., fill);
        if self.hover == a {
            c.alpha(r, 9., 0xffffff, 0.09)
        }
        c.label(r, s, 14., 2, ink, true);
        self.add(c, r, a);
    }
    fn icon_btn(&mut self, c: &Canvas, r: Rect, a: Action, glyph: char) {
        if self.hover == a {
            c.fill(r, 8., if a == Action::Close { 0xb12b50 } else { BORDER })
        }
        c.icon(r, glyph, 16., if self.hover == a { FG } else { DIM });
        self.add(c, r, a)
    }
    fn toggle(&mut self, c: &Canvas, y: f32, a: Action, label: &str, detail: &str, on: bool) {
        let x = c.w - 60.;
        let hot = self.hover == a;
        let left = if a == Action::Auto {
            c.icon(rect(18., y, 26., 44.), '\u{e7fc}', 21., MINT);
            52.
        } else {
            20.
        };
        c.label(rect(left, y, x - left - 5., 21.), label, 15., 2, FG, false);
        c.label(
            rect(left, y + 21., x - left - 2., 19.),
            detail,
            12.,
            0,
            DIM,
            false,
        );
        c.fill(
            rect(x, y + 10., 40., 22.),
            11.,
            if on { MINT } else { 0x454f67 },
        );
        c.fill(
            rect(x + if on { 21. } else { 3. }, y + 13., 16., 16.),
            8.,
            if on { BLACK } else { FG },
        );
        if hot {
            c.border(rect(x - 1., y + 9., 42., 24.), 12., FG);
        }
        self.add(c, rect(16., y - 1., c.w - 32., 44.), a);
    }
    fn slider(&mut self, c: &Canvas, m: &Model, k: Setting, x: f32, y: f32, w: f32) {
        let value = m.cfg.get(k);
        let (min, max) = k.bounds();
        let pct = (value - min) as f32 / (max - min) as f32;
        let edit = Action::Edit(k);
        let active = self.focus == edit;
        let r = rect(x + w - 54., y, 54., 23.);
        c.label(
            rect(x, y, w - 56., 23.),
            k.label(),
            if w < 152. { 12. } else { 13. },
            1,
            FG,
            false,
        );
        c.fill(
            r,
            6.,
            if active && self.select_all {
                0x285974
            } else {
                0x1c3941
            },
        );
        if active || self.hover == edit {
            c.border(r, 6., MINT)
        }
        c.label(
            r,
            &if active {
                format!("{}|", self.buffer)
            } else {
                format!("{value}{}", k.unit())
            },
            12.,
            2,
            MINT,
            true,
        );
        self.add(c, r, edit);
        let r = rect(x, y + 23., w, 24.);
        let pos = x + 7. + pct * (w - 14.);
        c.fill(rect(x + 5., y + 33., w - 10., 4.), 2., 0x424b67);
        c.fill(rect(x + 5., y + 33., pos - x - 4., 4.), 2., MINT);
        c.alpha(
            rect(pos - 10., y + 25., 20., 20.),
            10.,
            MINT,
            if self.hover == Action::Slide(k) {
                0.25
            } else {
                0.1
            },
        );
        c.fill(rect(pos - 6., y + 29., 12., 12.), 6., 0xe9fffa);
        self.add(c, r, Action::Slide(k));
    }
    fn pair(&mut self, c: &Canvas, m: &Model, y: f32, one: Setting, two: Setting) {
        let w = (c.w - 56.) / 2.;
        self.slider(c, m, one, 20., y, w);
        self.slider(c, m, two, w + 36., y, w);
    }
    fn header(&mut self, c: &Canvas, m: &Model) {
        let w = c.w;
        if m.settings {
            let x = if m.page == Page::Index {
                20.
            } else {
                self.icon_btn(
                    c,
                    rect(9., 9., 34., 34.),
                    Action::Page(Page::Index),
                    '\u{e72b}',
                );
                50.
            };
            c.label(
                rect(x, 0., w - x - 50., 52.),
                title(m.page),
                17.,
                2,
                FG,
                false,
            );
            self.icon_btn(c, rect(w - 45., 9., 34., 34.), Action::Settings, '\u{e711}');
        } else {
            if m.show_feed() {
                c.fill(
                    rect(14., 14., 50., 24.),
                    7.,
                    if m.stage == Stage::Retry {
                        0x72431a
                    } else if m.stage == Stage::Live {
                        0xc92855
                    } else {
                        BORDER
                    },
                );
                c.label(
                    rect(14., 14., 50., 24.),
                    if m.stage == Stage::Retry {
                        "Ulang"
                    } else if m.stage == Stage::Live {
                        "● LIVE"
                    } else if m.disconnected {
                        "Putus"
                    } else {
                        "Selesai"
                    },
                    11.,
                    2,
                    FG,
                    true,
                );
                c.label(
                    rect(72., 6., w - 246., 40.),
                    &format!("@{}", m.user),
                    14.,
                    2,
                    FG,
                    false,
                );
                self.btn(
                    c,
                    rect(w - 168., 11., 57., 30.),
                    Action::Stop,
                    if m.live() { "Stop" } else { "Tutup" },
                    0x432236,
                    PINK,
                );
            } else {
                c.fill(rect(24., 17., 25., 21.), 8., 0xff5084);
                c.fill(rect(20., 13., 25., 21.), 8., MINT);
                for (i, h) in [5., 12., 9., 5.].into_iter().enumerate() {
                    c.fill(rect(25. + i as f32 * 4., 23. - h / 2., 2.5, h), 1.2, BG);
                }
                c.label(rect(58., 4., 73., 44.), "TikChat", 18., 2, FG, false);
                c.label(rect(129., 4., 78., 44.), "Native", 18., 0, DIM, false);
            }
            self.icon_btn(
                c,
                rect(w - 107., 9., 32., 34.),
                Action::Settings,
                '\u{e713}',
            );
            self.icon_btn(c, rect(w - 74., 9., 32., 34.), Action::Minimize, '\u{e921}');
            self.icon_btn(c, rect(w - 41., 9., 32., 34.), Action::Close, '\u{e8bb}');
        }
        c.line(1., 52., w - 1., 52., BORDER, 1.);
    }
    fn footer(&mut self, c: &Canvas, m: &Model) {
        let y = c.h - 59.;
        c.line(1., y, c.w - 1., y, BORDER, 1.);
        c.label(
            rect(20., y + 7., 140., 18.),
            "Ganti mode",
            12.,
            0,
            DIM,
            false,
        );
        c.label(rect(20., y + 24., 144., 24.), &m.hint(), 13., 1, FG, false);
        if m.feed.stats.end.is_some() {
            self.btn(
                c,
                rect(c.w - 156., y + 10., 136., 38.),
                Action::Summary,
                "Ringkasan",
                0x183b3b,
                MINT,
            );
        } else if m.stage != Stage::Connecting {
            self.btn(
                c,
                rect(c.w - 156., y + 10., 136., 38.),
                Action::Game,
                if m.live() {
                    "Mode Game"
                } else {
                    "Coba 10 detik"
                },
                0x183b3b,
                MINT,
            );
            c.border(rect(c.w - 156., y + 10., 136., 38.), 9., 0x326968);
        }
    }
    fn home(&mut self, c: &Canvas, m: &Model) {
        let w = c.w;
        let compact = c.h < 485.;
        let busy = m.stage == Stage::Connecting;
        let y = if compact { 84. } else { 103. };
        c.icon(rect(18., 52., 20., y - 52.), '\u{e704}', 18., PINK);
        c.label(
            rect(44., 52., 122., y - 52.),
            "TikTok LIVE",
            16.,
            2,
            FG,
            false,
        );
        c.label(
            rect(w - 162., 52., 142., y - 52.),
            if busy && m.cfg.extra.on(Flag::Wait) {
                "Cek status LIVE"
            } else if busy {
                "Menghubungkan…"
            } else {
                "Belum terhubung"
            },
            12.,
            1,
            DIM,
            true,
        );
        let h = if compact { 35. } else { 44. };
        let r = rect(20., y, w - 40., h);
        c.fill(r, 10., 0x0d101b);
        let focused = self.focus == Action::User && self.input_active;
        c.border(r, 10., if focused { MINT } else { 0x435069 });
        c.label(rect(22., y, 33., h), "@", 17., 1, DIM, true);
        let field = rect(55., y, w - 111., h);
        if m.user.is_empty() {
            c.label(field, "Username atau link LIVE", 14., 0, DIM, false);
        } else {
            let t = c.layout(&m.user, 14., 1, 5000., h, false);
            c.clip(field);
            if focused && self.select_all {
                c.fill(rect(55., y + 6., t.w.min(w - 111.), h - 12.), 3., 0x284762)
            }
            c.ink(
                &t,
                (field.right - t.w - 4.).min(field.left),
                y + (h - t.h) / 2.,
                FG,
            );
            c.unclip();
        }
        if focused && !self.select_all {
            let pos = if m.user.is_empty() {
                55.
            } else {
                55. + c.layout(&m.user, 14., 1, 5000., h, false).w.min(w - 114.)
            };
            c.line(pos, y + 9., pos, y + h - 9., MINT, 1.5);
        }
        if !busy {
            self.add(c, r, Action::User);
            if !m.user.is_empty() {
                self.icon_btn(
                    c,
                    rect(w - 54., y + 2., 32., h - 4.),
                    Action::Clear,
                    '\u{e711}',
                );
            }
        }
        let by = y + h + if compact { 7. } else { 10. };
        self.btn(
            c,
            rect(20., by, w - 40., h),
            if busy { Action::Stop } else { Action::Connect },
            if busy {
                "Batalkan koneksi"
            } else {
                "Hubungkan"
            },
            if busy { CARD } else { MINT },
            if busy { PINK } else { BLACK },
        );
        if !busy {
            c.icon(rect(w / 2. - 72., by, 22., h), '\u{e71b}', 16., BLACK)
        }
        let mut gy = by + h + if compact { 6. } else { 23. };
        if !m.status.is_empty() {
            c.label(
                rect(20., by + h, w - 40., 26.),
                &m.status,
                12.,
                1,
                PINK,
                false,
            );
            gy = by + h + 27.;
        }
        self.toggle(
            c,
            gy,
            Action::Auto,
            "Mode Game",
            if w < 363. {
                "Otomatis saat LIVE"
            } else {
                "Otomatis saat LIVE · Klik tembus ke game"
            },
            m.cfg.auto_game,
        );
        let top = gy + if compact { 46. } else { 57. };
        let sh = c.h - 131. - top;
        if sh >= 36. {
            sample(c, m, rect(20., top, w - 40., sh));
        }
        self.pair(c, m, c.h - 116., GameFont, GameAlpha);
    }
    pub fn draw(&mut self, c: &Canvas, m: &mut Model) {
        self.hits.clear();
        c.contrast
            .set(!m.game && !m.settings && !m.summary && m.cfg.opacity < 70);
        if m.game {
            c.release_image();
            if !m.hidden {
                game(c, m)
            }
            return;
        }
        c.invalidate_chat();
        let a = (m.cfg.opacity as f32 / 100.).max(0.01);
        c.alpha(
            rect(0., 0., c.w, c.h),
            17.,
            BG,
            if m.settings || m.summary { 1. } else { a },
        );
        c.alpha(rect(0., 0., c.w, 52.), 16., 0x24394b, 0.28);
        c.border(rect(0.5, 0.5, c.w - 1., c.h - 1.), 16., 0x3b455d);
        if m.settings {
            self.settings(c, m);
            if m.settings_scroll > self.max_settings {
                m.settings_scroll = self.max_settings;
                self.hits.clear();
                c.fill(rect(1., 53., c.w - 2., c.h - 54.), 12., BG);
                self.settings(c, m);
            }
        } else if m.summary {
            self.summary(c, m)
        } else {
            if m.show_feed() {
                self.feed(c, m)
            } else {
                self.home(c, m)
            }
            self.footer(c, m);
        }
        if !m.summary || m.settings {
            self.header(c, m);
        }
        if m.notice_until.is_some() {
            let r = rect(13., c.h - 104., c.w - 26., 39.);
            c.fill(r, 9., 0x33223a);
            c.label(r, &m.notice, 13., 1, FG, true);
        }
        for i in 0..2 {
            let d = 5. + i as f32 * 4.;
            c.line(c.w - d - 6., c.h - 6., c.w - 6., c.h - d - 6., DIM, 1.);
        }
    }

    fn feed(&mut self, c: &Canvas, m: &mut Model) {
        let w = c.w;
        let f = &mut m.feed;
        let cw = (w - 44.) / 3.;
        let metrics = [
            ("Penonton", f.viewers, MINT),
            ("Follow baru", Some(f.follows), LILAC),
            ("Total like", f.likes, PINK),
        ];
        for (i, (name, value, color)) in metrics.into_iter().enumerate() {
            let x = 14. + i as f32 * (cw + 8.);
            c.fill(rect(x, 63., cw, 55.), 10., CARD);
            c.label(
                rect(x, 67., cw, 25.),
                &value.map(format_count).unwrap_or_else(|| "—".into()),
                16.,
                2,
                color,
                true,
            );
            c.label(rect(x, 92., cw, 20.), name, 12., 0, DIM, true);
        }
        for i in 0..2 {
            let event = i == 1;
            let active = f.event_tab == event;
            let name = if event { "Event" } else { "Chat" };
            let count = if event { f.events.len() } else { f.chat.len() };
            let r = rect(14. + i as f32 * (w - 22.) / 2., 129., (w - 34.) / 2., 34.);
            self.btn(
                c,
                r,
                Action::Tab(event),
                &format!("{name}   {count}"),
                if active { 0x193b3d } else { CARD },
                if active { MINT } else { DIM },
            );
            if event && f.unread {
                c.fill(rect(r.right - 18., r.top + 12., 7., 7.), 4., PINK)
            }
        }
        let top = if m.status.is_empty() {
            171.
        } else {
            c.label(rect(15., 166., w - 30., 24.), &m.status, 12., 1, PINK, true);
            194.
        };
        let bottom = c.h - 62.;
        let list = if f.event_tab { &f.events } else { &f.chat };
        if list.is_empty() {
            let cy = top + (bottom - top) * 0.45;
            c.icon(rect(0., cy - 34., w, 36.), '\u{e8bd}', 27., MINT);
            c.label(
                rect(0., cy + 6., w, 24.),
                if f.event_tab {
                    "Belum ada event"
                } else {
                    "Menunggu chat"
                },
                16.,
                2,
                FG,
                true,
            );
            c.label(
                rect(0., cy + 30., w, 20.),
                "Aktivitas LIVE akan muncul di sini.",
                13.,
                0,
                DIM,
                true,
            );
            self.max_scroll = 0.;
            return;
        }
        let mut rows = Vec::new();
        let mut height = 0.;
        let fs = m.cfg.font_size as f32;
        for l in list {
            let text = if l.kind == Kind::Chat {
                body(&m.cfg.extra, l)
            } else if l.kind == Kind::Like {
                format!("{} like", format_count(l.count))
            } else if l.count > 1 {
                format!("{}  ×{}", l.body, l.count)
            } else {
                l.body.clone()
            };
            let t = c.layout(&text, fs, 0, w - 84., 10000., true);
            height += t.h + 40.;
            rows.push((l, t));
        }
        self.max_scroll = (height - (bottom - top)).max(0.);
        f.scroll = f.scroll.clamp(0., self.max_scroll);
        c.clip(rect(1., top, w - 2., bottom - top));
        let mut y = top - self.max_scroll + f.scroll;
        for (l, t) in rows {
            let end = y + t.h + 40.;
            if y > bottom {
                break;
            }
            if end >= top {
                let color = match l.kind {
                    Kind::Chat => m
                        .cfg
                        .extra
                        .highlight(l)
                        .map_or_else(|| name_color(&m.cfg.extra, &l.name), |(_, color)| color),
                    Kind::Share => BLUE,
                    Kind::Follow => LILAC,
                    Kind::Join => MINT,
                    Kind::Gift => GOLD,
                    Kind::Like => PINK,
                };
                c.alpha(rect(18., y + 10., 33., 33.), 17., color, 0.2);
                let mark = match l.kind {
                    Kind::Chat => None,
                    Kind::Follow => Some('\u{e8fa}'),
                    Kind::Like => Some('\u{eb51}'),
                    Kind::Gift => Some('\u{e7e7}'),
                    _ => Some('\u{e72a}'),
                };
                if let Some(ch) = mark {
                    c.icon(rect(18., y + 10., 33., 33.), ch, 16., color)
                } else {
                    c.label(
                        rect(18., y + 10., 33., 33.),
                        &l.name
                            .chars()
                            .next()
                            .unwrap_or('T')
                            .to_uppercase()
                            .to_string(),
                        14.,
                        2,
                        color,
                        true,
                    )
                }
                let mut name = l.name.clone();
                if l.kind == Kind::Chat
                    && let Some((badge, _)) = m.cfg.extra.highlight(l)
                {
                    name.push_str(&format!("   ·  {badge}"))
                }
                if m.cfg.extra.on(Flag::Stamp) {
                    name.push_str(&format!("   ·  {}", l.stamp))
                }
                if l.level > 0 {
                    name.push_str(&format!("   ·  Lv {}", l.level))
                }
                c.label(rect(62., y + 6., w - 80., 20.), &name, 13., 2, color, false);
                c.ink(
                    &t,
                    62.,
                    y + 28.,
                    if l.kind == Kind::Chat { FG } else { color },
                );
                c.line(18., end, w - 18., end, BORDER, 1.);
            }
            y = end;
        }
        c.unclip();
        if self.max_scroll > 0. {
            let h = bottom - top;
            let thumb = (h * h / height).max(20.);
            c.fill(
                rect(
                    w - 8.,
                    bottom - thumb - (h - thumb) * f.scroll / self.max_scroll,
                    4.,
                    thumb,
                ),
                2.,
                0x485774,
            );
        }
        if f.scroll > 2. {
            self.btn(
                c,
                rect((w - 118.) / 2., bottom - 40., 118., 32.),
                Action::Latest,
                "Ke terbaru ↓",
                MINT,
                BG,
            );
        }
    }
}
pub fn format_count(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.')
        }
        out.push(ch)
    }
    out
}
fn tint(name: &str) -> u32 {
    COLORS[name.chars().next().unwrap_or('N') as usize % COLORS.len()]
}

include!("settings.rs");
include!("hud.rs");
