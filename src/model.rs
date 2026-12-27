use crate::live::{Kind, Line, Session, Update, username};
use crate::options::{Flag, Options, Page, mentioned, slot};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub extra: Options,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: i32,
    pub height: i32,
    pub opacity: i32,
    pub font_size: i32,
    pub message_limit: i32,
    pub game_font: i32,
    pub game_opacity: i32,
    pub auto_game: bool,
    pub show_in_obs: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            extra: Options::default(),
            x: None,
            y: None,
            width: 400,
            height: 600,
            opacity: 94,
            font_size: 15,
            message_limit: 14,
            game_font: 18,
            game_opacity: 72,
            auto_game: true,
            show_in_obs: false,
        }
    }
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Setting {
    Width,
    Height,
    Font,
    Limit,
    GameFont,
    GameAlpha,
    Alpha,
    Radius,
    Gap,
    Cap,
    Volume,
    AlertSize,
    AlertOpacity,
    Seconds(usize),
}
impl Setting {
    pub fn bounds(self) -> (i32, i32) {
        use Setting::*;
        match self {
            Width => (320, 720),
            Height => (380, 980),
            Font => (12, 26),
            Limit => (5, 40),
            GameFont => (14, 26),
            GameAlpha | Alpha | Volume | AlertOpacity => (0, 100),
            Radius => (0, 18),
            Gap => (0, 18),
            Cap => (0, 500),
            AlertSize => (12, 22),
            Seconds(_) => (1, 60),
        }
    }
    pub fn label(self) -> &'static str {
        use Setting::*;
        match self {
            Width => "Lebar",
            Height => "Tinggi",
            Font => "Teks panel",
            Limit => "Batas per tab & Mode Game",
            GameFont => "Teks game",
            GameAlpha => "Latar teks",
            Alpha => "Latar panel",
            Radius => "Sudut",
            Gap => "Jarak",
            Cap => "Batas karakter · 0 tanpa batas",
            Volume => "Volume notifikasi",
            AlertSize => "Teks",
            AlertOpacity => "Latar",
            Seconds(_) => "Durasi",
        }
    }
    pub fn unit(self) -> &'static str {
        match self {
            Self::GameAlpha | Self::Alpha | Self::Volume | Self::AlertOpacity => "%",
            Self::Limit | Self::Cap => "",
            Self::Seconds(_) => " dtk",
            _ => " px",
        }
    }
}
impl Config {
    pub fn normalized(mut cfg: Self) -> Self {
        use Setting::*;
        for k in [
            Width,
            Height,
            Font,
            Limit,
            GameFont,
            GameAlpha,
            Alpha,
            Radius,
            Gap,
            Cap,
            Volume,
            AlertSize,
            AlertOpacity,
        ] {
            cfg.set(k, cfg.get(k));
        }
        for i in 0..6 {
            cfg.set(Seconds(i), cfg.extra.seconds[i]);
        }
        cfg.extra.normalize();
        cfg
    }
    pub fn get(&self, k: Setting) -> i32 {
        use Setting::*;
        match k {
            Width => self.width,
            Height => self.height,
            Font => self.font_size,
            Limit => self.message_limit,
            GameFont => self.game_font,
            GameAlpha => self.game_opacity,
            Radius => self.extra.radius,
            Gap => self.extra.gap,
            Cap => self.extra.cap,
            Volume => self.extra.volume,
            AlertSize => self.extra.alert_size,
            AlertOpacity => self.extra.alert_opacity,
            Seconds(i) => self.extra.seconds[i],
            Alpha => self.opacity,
        }
    }
    pub fn set(&mut self, k: Setting, v: i32) {
        use Setting::*;
        let (min, max) = k.bounds();
        *match k {
            Width => &mut self.width,
            Height => &mut self.height,
            Font => &mut self.font_size,
            Limit => &mut self.message_limit,
            GameFont => &mut self.game_font,
            GameAlpha => &mut self.game_opacity,
            Radius => &mut self.extra.radius,
            Gap => &mut self.extra.gap,
            Cap => &mut self.extra.cap,
            Volume => &mut self.extra.volume,
            AlertSize => &mut self.extra.alert_size,
            AlertOpacity => &mut self.extra.alert_opacity,
            Seconds(i) => &mut self.extra.seconds[i],
            Alpha => &mut self.opacity,
        } = v.clamp(min, max);
    }
}

#[derive(Default)]
pub struct Stats {
    pub start: Option<Instant>,
    pub end: Option<Instant>,
    pub peak: u64,
    pub likes_at_start: Option<u64>,
    pub chats: u64,
    pub gifts: u64,
    pub people: HashMap<String, (String, u64)>,
}
impl Stats {
    pub fn elapsed(&self) -> String {
        let s = self.start.map_or(0, |start| {
            self.end
                .unwrap_or_else(Instant::now)
                .saturating_duration_since(start)
                .as_secs()
        });
        format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
    }
    pub fn top(&self) -> Vec<&(String, u64)> {
        let mut top = Vec::with_capacity(4);
        for person in self.people.values() {
            let i = top.partition_point(|p: &&(String, u64)| {
                p.1 > person.1 || (p.1 == person.1 && p.0 <= person.0)
            });
            if i < 3 {
                top.insert(i, person);
                top.truncate(3)
            }
        }
        top
    }
}
#[derive(Default)]
pub struct Feed {
    pub chat: VecDeque<Line>,
    pub events: VecDeque<Line>,
    pub viewers: Option<u64>,
    pub likes: Option<u64>,
    pub follows: u64,
    pub alerts: [Option<Line>; 6],
    pub event_tab: bool,
    pub scroll: f32,
    pub unread: bool,
    pub stats: Stats,
    pub frozen: Option<VecDeque<Line>>,
    pub backlog: VecDeque<Line>,
    pub missed: u64,
    pub revision: u64,
    known: HashSet<String>,
    recent: VecDeque<String>,
}
impl Feed {
    pub fn trim(&mut self, limit: usize) {
        for queue in [&mut self.chat, &mut self.events] {
            while queue.len() > limit {
                queue.pop_front();
            }
        }
    }
    pub fn resume(&mut self) {
        self.frozen = None;
        self.backlog = VecDeque::new();
        self.missed = 0;
        self.revision += 1;
    }
    pub fn pause(&mut self) {
        if self.frozen.is_some() {
            self.resume()
        } else {
            self.frozen = Some(self.chat.clone());
        }
    }
    pub fn pending(&self) -> usize {
        self.backlog.len()
    }
    pub fn advance(&mut self, limit: usize) {
        if let Some(q) = &mut self.frozen
            && let Some(next) = self.backlog.pop_front()
        {
            q.push_back(next);
            if q.len() > limit {
                q.pop_front();
            }
            self.revision += 1;
        }
    }
    pub fn expire(&mut self, now: Instant, o: &Options) -> bool {
        let mut changed = false;
        for (i, a) in self.alerts.iter_mut().enumerate() {
            if a.as_ref().is_some_and(|l| {
                now.saturating_duration_since(l.at) >= Duration::from_secs(o.seconds[i] as u64)
            }) {
                *a = None;
                changed = true;
            }
        }
        changed
    }
    pub fn add(&mut self, mut row: Line, game: bool, cfg: &Config) -> Option<usize> {
        use Kind::*;
        let o = &cfg.extra;
        if o.blocks(&row) {
            return None;
        }
        let mut cue = None;
        if row.kind == Chat {
            // Retain IDs beyond the visible history for reconnect snapshots.
            if !row.id.is_empty() {
                if !self.known.insert(row.id.clone()) {
                    return None;
                }
                if self.recent.len() == 2048
                    && let Some(old) = self.recent.pop_front()
                {
                    self.known.remove(&old);
                }
                self.recent.push_back(row.id.clone());
            }
            if self.frozen.is_none() {
                self.revision += 1
            }
            self.stats.chats += 1;
            row.serial = self.stats.chats;
            let key = if !row.uid.is_empty() {
                &row.uid
            } else if !row.handle.is_empty() {
                &row.handle
            } else {
                &row.name
            };
            if self.stats.people.len() < 10000 || self.stats.people.contains_key(key) {
                let entry = self
                    .stats
                    .people
                    .entry(key.clone())
                    .or_insert_with(|| (row.name.clone(), 0));
                row.first = entry.1 == 0;
                entry.1 += 1;
            }
            if o.on(Flag::Collapse)
                && self.frozen.is_none()
                && let Some(old) = self.chat.back_mut()
                && old.uid == row.uid
                && old.handle == row.handle
                && old.name == row.name
                && old.body == row.body
                && row.at.saturating_duration_since(old.at) < Duration::from_secs(5)
            {
                if !row.id.is_empty() {
                    if old.merged_ids.len() == 40 {
                        old.merged_ids.remove(0);
                    }
                    old.merged_ids.push(row.id)
                }
                old.count += 1;
                old.at = row.at;
                old.serial = row.serial;
                return None;
            }
            if !row.initial && row.mention {
                cue = Some(2)
            }
            if self.frozen.is_some() {
                if self.backlog.len() >= 200 {
                    self.backlog.pop_front();
                    self.missed += 1
                }
                self.backlog.push_back(row.clone());
            }
            self.chat.push_back(row);
        } else {
            if !row.id.is_empty()
                && self
                    .events
                    .iter()
                    .any(|old| old.id == row.id && old.kind == row.kind)
            {
                return None;
            }
            let i = slot(&row);
            if row.kind == Follow {
                self.follows += 1;
                cue = Some(0)
            }
            if row.kind == Gift {
                self.stats.gifts = self.stats.gifts.saturating_add(row.count);
                cue = Some(1)
            }
            if game && !o.on(Flag::Disabled(i)) {
                let mut notice = row.clone();
                if let Some(old) = &self.alerts[i]
                    && match row.kind {
                        Gift => old.name == row.name && old.uid == row.uid && old.body == row.body,
                        Follow => true,
                        _ => {
                            old.name == row.name
                                || row.at.saturating_duration_since(old.at)
                                    < Duration::from_millis(600)
                        }
                    }
                {
                    notice.count = notice.count.saturating_add(old.count);
                    if row.kind == Like && (old.name != row.name || old.body == "dkk.") {
                        notice.body = "dkk.".into()
                    }
                }
                self.alerts[i] = Some(notice);
            }
            self.unread = game || !self.event_tab;
            if let Some(last) = self.events.back_mut()
                && row.kind == Like
                && last.kind == Like
                && last.name == row.name
                && last.uid == row.uid
                && row.at.saturating_duration_since(last.at) <= Duration::from_millis(1500)
            {
                last.count = last.count.saturating_add(row.count);
                last.at = row.at;
            } else {
                self.events.push_back(row)
            }
        }
        self.trim(cfg.message_limit as usize);
        cue
    }
    pub fn preview(cfg: &Config) -> Self {
        use Kind::*;
        let mut f = Self {
            viewers: Some(1248),
            likes: Some(18456),
            ..Default::default()
        };
        f.stats.start = Some(Instant::now());
        for (k, name, body) in [
            (Chat, "Naya", "Suara aman, Kak!"),
            (Chat, "Raka", "Awas kiri 👀"),
            (Follow, "Kirana", "mengikuti LIVE"),
            (Join, "Dimas", "bergabung"),
            (Like, "Alya", "like"),
            (Gift, "Reno", "mengirim Rose"),
        ] {
            let mut line = Line::new(k, name, body);
            if k == Like {
                line.count = 8
            }
            if k == Gift {
                line.count = 5
            }
            f.add(line, true, cfg);
        }
        f
    }
    pub fn like_delta(&self) -> Option<u64> {
        Some(self.likes?.saturating_sub(self.stats.likes_at_start?))
    }
    pub fn summary_values(&self) -> [(&'static str, String); 6] {
        [
            ("Durasi", self.stats.elapsed()),
            ("Puncak penonton", self.stats.peak.to_string()),
            ("Chat", self.stats.chats.to_string()),
            (
                "Like baru",
                self.like_delta().map_or("—".into(), |v| v.to_string()),
            ),
            ("Follow baru", self.follows.to_string()),
            ("Gift", self.stats.gifts.to_string()),
        ]
    }
}

#[derive(PartialEq, Eq, Default, Debug)]
pub enum Stage {
    #[default]
    Idle,
    Connecting,
    Live,
    Retry,
}
#[derive(Default)]
pub struct Model {
    pub cfg: Config,
    pub feed: Feed,
    pub user: String,
    pub stage: Stage,
    pub session: Option<Session>,
    pub game: bool,
    pub demo: Option<(Feed, Instant)>,
    pub bottom: bool,
    pub hotkey: bool,
    pub notice: String,
    pub notice_until: Option<Instant>,
    pub status: String,
    pub settings: bool,
    pub page: Page,
    pub summary: bool,
    pub hidden: bool,
    pub devices: Vec<String>,
    pub cue: Option<usize>,
    pub delete: Option<usize>,
    pub settings_scroll: f32,
    pub startup: bool,
    pub recording: Option<usize>,
    pub confirm_reset: bool,
    pub retries: u64,
    pub skipped: u64,
    pub last_activity: Option<Instant>,
    pub stalled: bool,
    pub disconnected: bool,
}
impl Model {
    pub fn active_feed(&mut self) -> &mut Feed {
        match &mut self.demo {
            Some((f, _)) => f,
            None => &mut self.feed,
        }
    }
    pub fn report(&self) -> String {
        let mut s = format!("TikChat Native  ·  @{}\r\n", self.user);
        for (key, value) in self.feed.summary_values() {
            s.push_str(&format!("{key}  {value}\r\n"))
        }
        s.push_str("\r\nPaling aktif\r\n");
        for (name, n) in self.feed.stats.top() {
            s.push_str(&format!("{name}  {n} chat\r\n"))
        }
        s
    }
    pub fn live(&self) -> bool {
        matches!(self.stage, Stage::Live | Stage::Retry)
    }
    pub fn show_feed(&self) -> bool {
        self.live()
            || self.feed.stats.end.is_some()
            || !self.feed.chat.is_empty()
            || !self.feed.events.is_empty()
    }
    pub fn connect(&mut self) {
        let Some(name) = username(&self.user) else {
            self.status = "Masukkan username atau link LIVE TikTok.".into();
            return;
        };
        self.user = name.clone();
        self.feed = Feed::default();
        self.stage = Stage::Connecting;
        self.status.clear();
        self.summary = false;
        self.retries = 0;
        self.skipped = 0;
        self.last_activity = None;
        self.stalled = false;
        self.disconnected = false;
        self.session = Some(Session::start(
            name,
            self.cfg.extra.on(Flag::Wait),
            self.cfg.extra.on(Flag::PersistentRetry),
        ));
    }
    pub fn stop(&mut self, msg: String) {
        if self.feed.stats.start.is_some() {
            self.feed.stats.end = Some(Instant::now());
            self.summary = true;
        }
        self.session = None;
        self.stage = Stage::Idle;
        self.status = msg;
        if self.game {
            self.toast(format!("{}  ·  {}", self.status, self.hint()), 10);
        }
    }
    pub fn hint(&self) -> String {
        if self.hotkey {
            self.cfg.extra.chord(0)
        } else {
            "Klik ikon tray".into()
        }
    }
    pub fn toast(&mut self, s: String, seconds: u64) {
        self.notice = s;
        self.notice_until = Some(Instant::now() + Duration::from_secs(seconds));
    }
    pub fn apply(&mut self, u: Update) -> bool {
        if matches!(
            u,
            Update::Connected
                | Update::Line(_)
                | Update::Viewers(_)
                | Update::Likes(_)
                | Update::Activity
        ) {
            self.last_activity = Some(Instant::now())
        }
        match u {
            Update::Activity => {}
            Update::Stalled => {
                self.stalled = true;
                crate::storage::log("stream_stalled");
            }
            Update::Waiting(msg) => self.status = msg,
            Update::Connected => {
                let first = self.stage == Stage::Connecting;
                self.feed.stats.start.get_or_insert_with(Instant::now);
                self.stalled = false;
                self.stage = Stage::Live;
                self.status.clear();
                if self.game {
                    self.toast("LIVE tersambung lagi".into(), 4)
                }
                if first && self.cfg.auto_game {
                    return true;
                }
            }
            Update::Retry(d) => {
                if self.stage == Stage::Live {
                    self.cue = Some(3)
                }
                self.retries += 1;
                crate::storage::log("retry");
                self.stage = Stage::Retry;
                self.status = format!(
                    "{} · coba lagi {d} dtk",
                    if self.stalled {
                        "Koneksi macet"
                    } else {
                        "Koneksi putus"
                    }
                );
                if self.game {
                    self.toast(self.status.clone(), d);
                }
            }
            Update::End(msg) => {
                self.disconnected = msg != crate::live::FINISHED;
                if self.disconnected {
                    crate::storage::log("connection_failed");
                    if self.stage == Stage::Live {
                        self.cue = Some(3)
                    }
                }
                self.stop(msg)
            }
            Update::Line(mut line) => {
                if line.kind == Kind::Chat {
                    line.mention = mentioned(&line.body, &self.user)
                }
                if let Some(i) = self.feed.add(line, self.game, &self.cfg) {
                    self.cue = Some(i)
                }
            }
            Update::Viewers(n) => {
                self.feed.viewers = Some(n);
                self.feed.stats.peak = self.feed.stats.peak.max(n);
            }
            Update::Likes(n) => {
                self.feed.stats.likes_at_start.get_or_insert(n);
                self.feed.likes = Some(n);
            }
            Update::Remove(ids, uids) => {
                let keep = |l: &mut Line| {
                    if uids.contains(&l.uid) {
                        return false;
                    }
                    let n = l.merged_ids.len();
                    l.merged_ids.retain(|id| !ids.contains(id));
                    l.count = l.count.saturating_sub((n - l.merged_ids.len()) as u64);
                    if ids.contains(&l.id) {
                        let Some(next) = l.merged_ids.pop() else {
                            return false;
                        };
                        l.id = next;
                        l.count = l.count.saturating_sub(1);
                    }
                    l.count > 0
                };
                self.feed.chat.retain_mut(keep);
                self.feed.backlog.retain_mut(keep);
                self.feed.revision += 1;
                if let Some(q) = &mut self.feed.frozen {
                    q.retain_mut(keep)
                }
            }
            Update::Skipped(n) => {
                self.skipped += n;
                self.toast(format!("{n} event terlewat saat LIVE ramai"), 4)
            }
        }
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_persists_and_activity_expires() {
        let mut f = Feed::preview(&Config::default());
        let t = Instant::now();
        f.expire(t + Duration::from_secs(5), &Options::default());
        assert!(f.alerts[0].is_some() && f.alerts[1].is_none() && f.alerts[2].is_none());
        f.expire(t + Duration::from_secs(90), &Options::default());
        assert!(f.alerts.iter().all(Option::is_none));
        assert_eq!(f.chat.len(), 2);
        assert_eq!(f.events.front().unwrap().name, "Kirana");
    }
    #[test]
    fn rolling_history_and_delete() {
        let mut m = Model::default();
        m.cfg.message_limit = 9;
        m.game = true;
        for i in 0..50 {
            let mut l = Line::new(Kind::Chat, "A", "Halo");
            l.id = i.to_string();
            m.apply(Update::Line(l));
        }
        assert_eq!(m.feed.chat.len(), 9);
        assert_eq!(m.feed.chat[0].id, "41");
        m.apply(Update::Remove(vec!["41".into()], vec![]));
        assert_eq!(m.feed.chat.len(), 8);
    }
}
