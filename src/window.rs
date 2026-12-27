//! A single, on-demand layered window for the panel and overlay.
#![allow(unsafe_op_in_unsafe_fn)]
use crate::{
    audio,
    live::Update,
    model::*,
    options::{Field, Flag, Page, Preset},
    paint::Canvas,
    ui::{Action, Ui},
};
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};
use tokio::sync::mpsc::error::TryRecvError;
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::{PCWSTR, Result, w},
};

include!("desktop.rs");
const PICK: u32 = WM_APP + 2;
const TRAY: u32 = WM_APP + 1;
const TICK: usize = 77;
const SHORTCUT: i32 = 22;
thread_local! {static CURRENT:RefCell<Option<App>>=const{RefCell::new(None)};}
#[derive(Copy, Clone)]
enum Drag {
    Slide(Setting, f32, f32),
    Move(POINT, i32, i32),
    Size(POINT, i32, i32),
}
struct App {
    hwnd: HWND,
    canvas: Canvas,
    scale: f32,
    m: Model,
    ui: Ui,
    icon: HICON,
    tray: bool,
    timer: u32,
    drag: Option<Drag>,
    save_at: Option<Instant>,
    taskbar: u32,
    playing: Option<audio::Playback>,
    last_check: Instant,
    last_exe: String,
    last_clock: Instant,
    extra_keys: [bool; 4],
}
unsafe fn active_exe(own: HWND) -> Option<String> {
    let hwnd = GetForegroundWindow();
    if hwnd == own || hwnd.is_invalid() {
        return None;
    }
    process_name(hwnd)
}
unsafe fn process_name(hwnd: HWND) -> Option<String> {
    use windows::Win32::System::Threading::*;
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut buf = [0u16; 1024];
    let mut n = buf.len() as u32;
    let ok = QueryFullProcessImageNameW(
        h,
        PROCESS_NAME_WIN32,
        windows::core::PWSTR(buf.as_mut_ptr()),
        &mut n,
    );
    let _ = CloseHandle(h);
    ok.ok()?;
    String::from_utf16_lossy(&buf[..n as usize])
        .rsplit('\\')
        .next()
        .map(str::to_owned)
}
fn workarea() -> RECT {
    let mut r = RECT::default();
    if unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&raw mut r).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_err()
    {
        unsafe {
            r.right = GetSystemMetrics(SM_CXSCREEN);
            r.bottom = GetSystemMetrics(SM_CYSCREEN)
        }
    }
    r
}
fn bounds(cfg: &mut Config, scale: f32) -> (i32, i32, i32, i32) {
    let r = workarea();
    let w = ((cfg.width as f32 * scale).round() as i32).min(r.right - r.left);
    let h = ((cfg.height as f32 * scale).round() as i32).min(r.bottom - r.top);
    let x = cfg.x.unwrap_or(r.right - w - 24).clamp(r.left, r.right - w);
    let y = cfg.y.unwrap_or(r.top + 24).clamp(r.top, r.bottom - h);
    cfg.x = Some(x);
    cfg.y = Some(y);
    (x, y, w, h)
}
fn cursor() -> POINT {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    p
}
fn paste(hwnd: HWND) -> Option<String> {
    unsafe {
        OpenClipboard(Some(hwnd)).ok()?;
        let mut result = None;
        if let Ok(data) = GetClipboardData(13) {
            let mem = HGLOBAL(data.0);
            let ptr = GlobalLock(mem).cast::<u16>();
            if !ptr.is_null() {
                let len = (GlobalSize(mem) / 2).min(512);
                let raw = std::slice::from_raw_parts(ptr, len);
                result = Some(String::from_utf16_lossy(
                    &raw[..raw.iter().position(|&u| u == 0).unwrap_or(len)],
                ));
                let _ = GlobalUnlock(mem);
            }
        }
        let _ = CloseClipboard();
        result
    }
}
impl App {
    unsafe fn draw(&mut self) {
        self.canvas.begin();
        self.ui.draw(&self.canvas, &mut self.m);
        if self.canvas.finish().is_err() {
            let (_, _, w, h) = bounds(&mut self.m.cfg, self.scale);
            if let Ok(c) = Canvas::new(w, h, self.scale) {
                self.canvas = c;
                self.canvas.begin();
                self.ui.draw(&self.canvas, &mut self.m);
                let _ = self.canvas.finish();
            }
        }
        let _ = self.canvas.present(self.hwnd, 255);
        self.arm_timer();
    }
    unsafe fn arm_timer(&mut self) {
        let needed = self.m.session.is_some()
            || self.playing.is_some()
            || self.m.demo.is_some()
            || self.save_at.is_some()
            || self.m.notice_until.is_some()
            || self.m.feed.alerts.iter().any(Option::is_some);
        let period = if needed {
            if self.save_at.is_some() || self.playing.is_some() {
                90
            } else if self.m.stage == Stage::Connecting || self.m.stage == Stage::Retry {
                450
            } else if self.m.hidden || self.tray && !self.m.game || IsIconic(self.hwnd).as_bool() {
                300
            } else if self.m.game && self.m.cfg.extra.on(Flag::Eco) {
                160
            } else {
                90
            }
        } else if self.m.cfg.extra.on(Flag::AutoPreset) && !self.m.cfg.extra.presets.is_empty() {
            2000
        } else {
            0
        };
        if self.timer != period {
            if self.timer != 0 {
                let _ = KillTimer(Some(self.hwnd), TICK);
            }
            self.timer = if period > 0 && SetTimer(Some(self.hwnd), TICK, period, None) != 0 {
                period
            } else {
                0
            };
        }
    }
    unsafe fn position(&mut self) {
        self.canvas.invalidate_chat();
        let (x, y, w, h) = bounds(&mut self.m.cfg, self.scale);
        if ((self.canvas.w * self.scale).round() as i32 != w
            || (self.canvas.h * self.scale).round() as i32 != h)
            && let Ok(c) = Canvas::new(w, h, self.scale)
        {
            self.canvas = c;
        }
        let r = workarea();
        self.m.bottom = y + h / 2 > (r.top + r.bottom) / 2;
        let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), x, y, w, h, SWP_NOACTIVATE);
        self.save_later();
    }
    unsafe fn save_later(&mut self) {
        self.save_at = Some(Instant::now() + Duration::from_millis(350));
        self.arm_timer();
    }
    unsafe fn protect(&mut self) {
        let affinity = if self.m.cfg.show_in_obs {
            WDA_NONE
        } else {
            WDA_EXCLUDEFROMCAPTURE
        };
        if SetWindowDisplayAffinity(self.hwnd, affinity).is_err() {
            self.m
                .toast("Windows gagal mengatur izin capture".into(), 5)
        }
    }
    unsafe fn shortcut(&mut self) {
        let need = self.m.game || self.m.live();
        if need && !self.m.hotkey {
            self.m.hotkey = RegisterHotKey(
                Some(self.hwnd),
                SHORTCUT,
                MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                self.m.cfg.extra.keys[0].into(),
            )
            .is_ok();
        } else if !need && self.m.hotkey {
            let _ = UnregisterHotKey(Some(self.hwnd), SHORTCUT);
            self.m.hotkey = false;
        }
    }
    unsafe fn game_keys(&mut self) {
        for (i, key) in self.m.cfg.extra.keys[1..].iter().enumerate() {
            let id = SHORTCUT + 1 + i as i32;
            if self.m.game {
                self.extra_keys[i] = RegisterHotKey(
                    Some(self.hwnd),
                    id,
                    MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                    (*key).into(),
                )
                .is_ok();
            } else if self.extra_keys[i] {
                let _ = UnregisterHotKey(Some(self.hwnd), id);
                self.extra_keys[i] = false;
            }
        }
    }
    unsafe fn game_action(&mut self, id: i32) {
        let limit = self.m.cfg.message_limit as usize;
        match id - SHORTCUT {
            1 => {
                let f = self.m.active_feed();
                f.pause();
                if f.frozen.is_none() {
                    self.m.toast("Kembali ke chat terbaru".into(), 2)
                }
            }
            2 => self.m.hidden = !self.m.hidden,
            3 => {
                let o = &mut self.m.cfg.extra;
                o.set(Flag::Ticker, !o.on(Flag::Ticker));
                self.save_later()
            }
            4 => self.m.active_feed().advance(limit),
            _ => return,
        }
        self.draw();
    }
    unsafe fn tray_icon(&mut self, add: bool) {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as _,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: TRAY,
            hIcon: self.icon,
            ..Default::default()
        };
        for (o, i) in data
            .szTip
            .iter_mut()
            .zip("TikChat Native · Klik untuk kembali".encode_utf16())
        {
            *o = i
        }
        self.tray =
            Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &data).as_bool() && add;
    }
    unsafe fn toggle_game(&mut self, manual: bool) {
        if self.m.stage == Stage::Connecting {
            return;
        }
        self.commit();
        if !self.m.game && self.tray {
            self.tray_icon(false)
        }
        self.m.recording = None;
        self.canvas.invalidate_chat();
        self.m.game = !self.m.game;
        self.shortcut();
        self.m.settings = false;
        self.ui = Ui::default();
        self.drag = None;
        let _ = ReleaseCapture();
        if self.m.game {
            self.tray_icon(true);
            if !self.m.hotkey && !self.tray {
                self.m.game = false;
                self.m
                    .toast("Pintasan dan ikon tray tidak tersedia".into(), 5);
                self.draw();
                return;
            }
            let area = workarea();
            self.m.bottom = self.m.cfg.y.unwrap_or(0) + (self.canvas.h * self.scale / 2.) as i32
                > (area.top + area.bottom) / 2;
            let demo = !self.m.live();
            if demo {
                self.m.demo = Some((
                    Feed::preview(&self.m.cfg),
                    Instant::now() + Duration::from_secs(10),
                ))
            }
            self.m.toast(
                format!(
                    "{}   ·   {}",
                    if demo { "Contoh 10 detik" } else { "Mode Game" },
                    self.m.hint()
                ),
                if demo { 10 } else { 5 },
            );
        } else {
            if self.tray {
                self.tray_icon(false)
            }
            self.m.demo = None;
            self.m.notice_until = None;
            self.m.feed.alerts = Default::default();
            self.m.feed.scroll = 0.;
            self.m.feed.event_tab = false;
        }
        self.m.hidden = false;
        self.m.feed.resume();
        self.game_keys();
        if self.m.game && !self.extra_keys.iter().all(|v| *v) {
            let missing = (1..5)
                .map(|i| self.m.cfg.extra.key(i))
                .zip(self.extra_keys)
                .filter_map(|(s, ok)| (!ok).then_some(s))
                .collect::<Vec<_>>()
                .join(", ");
            self.m
                .toast(format!("Bentrok {missing} · {}", self.m.hint()), 5);
        }
        // Hide before changing the taskbar style. Restore without activating the overlay.
        let _ = ShowWindow(self.hwnd, SW_HIDE);
        let ex = WS_EX_LAYERED
            | WS_EX_TOPMOST
            | if self.m.game {
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT
            } else {
                WS_EX_APPWINDOW
            };
        SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex.0 as isize);
        let _ = SetWindowPos(
            self.hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED | SWP_NOACTIVATE,
        );
        self.draw();
        if !cfg!(test) {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            if !self.m.game && manual {
                let _ = SetForegroundWindow(self.hwnd);
            }
        }
    }
    unsafe fn tick(&mut self) {
        let now = Instant::now();
        let mut changed = false;
        if let Some(rx) = &self.playing {
            match rx.try_recv() {
                Ok(Err(e)) => {
                    self.playing = None;
                    crate::storage::log("audio_failed");
                    self.m.devices = audio::devices();
                    if !self.m.cfg.extra.output.is_empty()
                        && !self.m.devices.contains(&self.m.cfg.extra.output)
                    {
                        self.m.cfg.extra.output.clear();
                        self.save_later();
                        self.m.toast("Output lepas · kembali ke default".into(), 4)
                    } else {
                        self.m.toast(e.into(), 4);
                    }
                    changed = true
                }
                Ok(Ok(())) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.playing = None
                }
                _ => {}
            }
        }
        if ((self.m.game
            && self.m.cfg.extra.on(Flag::Ticker)
            && self.m.cfg.extra.on(Flag::Elapsed)
            && self.m.feed.stats.end.is_none())
            || self.m.settings && self.m.page == Page::Diagnostics)
            && now.duration_since(self.last_clock) >= Duration::from_secs(1)
        {
            self.last_clock = now;
            changed = true;
        }
        if self.m.cfg.extra.on(Flag::AutoPreset)
            && !self.m.cfg.extra.presets.is_empty()
            && !self.m.settings
            && self.drag.is_none()
            && now.duration_since(self.last_check) >= Duration::from_secs(2)
        {
            self.last_check = now;
            if let Some(exe) = active_exe(self.hwnd)
                && !exe.eq_ignore_ascii_case(&self.last_exe)
            {
                self.last_exe = exe;
                if let Some(p) = self
                    .m
                    .cfg
                    .extra
                    .presets
                    .iter()
                    .find(|p| p.exe.eq_ignore_ascii_case(&self.last_exe))
                    .cloned()
                {
                    p.apply(&mut self.m.cfg);
                    self.position();
                    changed = true;
                }
            }
        }
        if self.save_at.is_some_and(|t| now >= t) {
            self.save_at = None;
            if self.m.cfg.save().is_err() {
                crate::storage::log("save_failed");
                self.m.toast("Pengaturan belum tersimpan".into(), 4);
                changed = true;
            }
        }
        if self.m.notice_until.is_some_and(|t| now >= t) {
            self.m.notice_until = None;
            changed = true
        }
        if let Some((ref mut demo, end)) = self.m.demo {
            if now >= end {
                self.toggle_game(false);
                return;
            }
            changed |= demo.expire(now, &self.m.cfg.extra);
        }
        changed |= self.m.feed.expire(now, &self.m.cfg.extra);
        // Drain a bounded batch per tick. Don't repaint for hidden counters.
        for _ in 0..256 {
            let Some(s) = &mut self.m.session else { break };
            let update = match s.inbox.try_recv() {
                Ok(v) => v,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => Update::End("Koneksi berhenti.".into()),
            };
            let visible = self.visible_update(&update);
            let chat = matches!(&update, Update::Line(l) if l.kind==crate::live::Kind::Chat);
            let before = self.m.feed.stats.chats;
            let state = matches!(
                update,
                Update::Connected | Update::End(_) | Update::Retry(_) | Update::Waiting(_)
            );
            if self.m.apply(update) {
                self.toggle_game(false);
            }
            if state {
                self.shortcut();
                if !self.m.game && !self.m.settings {
                    self.ui.focus = if self.m.stage == Stage::Connecting {
                        Action::Stop
                    } else if self.m.show_feed() {
                        Action::None
                    } else {
                        Action::User
                    };
                    self.ui.select_all = self.ui.focus == Action::User;
                }
            }
            changed |= state
                || (!self.m.settings && visible && (!chat || self.m.feed.stats.chats != before));
        }
        if let Some(i) = self.m.cue.take()
            && self.playing.is_none()
            && self.m.cfg.extra.on(Flag::Sound)
            && self.m.cfg.extra.on(Flag::Cue(i))
            && self.m.cfg.extra.volume > 0
        {
            self.playing = Some(audio::play(&self.m.cfg.extra, i));
        }
        if changed
            && !self.m.hidden
            && (!self.tray || self.m.game)
            && !IsIconic(self.hwnd).as_bool()
        {
            self.draw()
        } else {
            self.arm_timer()
        }
    }
    unsafe fn set(&mut self, k: Setting, v: i32) {
        self.m.cfg.set(k, v);
        if matches!(k, Setting::Width | Setting::Height) {
            self.position();
        }
        if k == Setting::Limit {
            self.m.feed.trim(self.m.cfg.message_limit as usize);
        }
        self.save_later();
    }
    unsafe fn commit(&mut self) {
        if let Action::Text(k) = self.ui.focus {
            let mut value = self.ui.buffer.trim().to_owned();
            let mut valid = true;
            match k {
                Field::Account if !value.is_empty() => {
                    if let Some(name) = crate::live::username(&value) {
                        value = name
                    } else {
                        valid = false
                    }
                }
                Field::CustomColor => {
                    value = value.trim_start_matches('#').to_ascii_uppercase();
                    valid = value.len() == 6 && value.chars().all(|c| c.is_ascii_hexdigit());
                }
                Field::Wav(_) => value = value.trim_matches('"').to_owned(),
                Field::Exe => {
                    value = value
                        .trim_matches('"')
                        .rsplit(['\\', '/'])
                        .next()
                        .unwrap_or("")
                        .to_owned();
                    valid = value.is_empty() || value.to_ascii_lowercase().ends_with(".exe");
                }
                _ => {}
            }
            if valid {
                if k == Field::Account && self.m.user.is_empty() {
                    self.m.user = value.clone()
                }
                *self.m.cfg.extra.field(k) = value;
                self.save_later()
            } else {
                self.m
                    .toast("Format belum sesuai, nilai lama dipakai".into(), 3)
            }
        }
        if let Action::Edit(k) = self.ui.focus
            && let Ok(n) = self.ui.buffer.parse::<i32>()
        {
            self.set(k, n)
        }
        self.ui.focus = Action::None;
        self.ui.select_all = false;
    }
    unsafe fn activate(&mut self, a: Action) {
        self.commit();
        self.ui.focus = a;
        if !matches!(a, Action::DeletePreset(_)) {
            self.m.delete = None
        }
        self.m.recording = None;
        if a != Action::Reset {
            self.m.confirm_reset = false
        }
        match a {
            Action::Bind(i) => self.m.recording = Some(i),
            Action::DefaultKeys => {
                self.bind_keys(crate::options::DEFAULT_KEYS);
                self.m.toast("Pintasan dipulihkan".into(), 2)
            }
            Action::Startup => {
                if crate::storage::set_startup(!self.m.startup) {
                    self.m.startup = crate::storage::startup()
                } else {
                    self.m.toast("Gagal mengubah startup Windows".into(), 4)
                }
            }
            Action::ExportProfile | Action::ImportProfile => {
                let _ = PostMessageW(
                    Some(self.hwnd),
                    PICK,
                    WPARAM(if a == Action::ExportProfile { 6 } else { 7 }),
                    LPARAM(0),
                );
            }
            Action::Reset => {
                if self.m.confirm_reset {
                    self.replace_profile(Config::default());
                    self.m.toast("Pengaturan dipulihkan".into(), 2)
                } else {
                    self.m.confirm_reset = true
                }
            }
            Action::Page(page) => {
                self.m.page = page;
                self.m.settings_scroll = 0.;
                self.ui.focus = Action::None;
                if page == Page::Audio {
                    self.m.devices = audio::devices()
                }
            }
            Action::Text(k) => {
                self.ui.buffer = self.m.cfg.extra.field(k).clone();
                self.ui.select_all = true;
            }
            Action::Toggle(k) => {
                let o = &mut self.m.cfg.extra;
                o.set(k, !o.on(k));
                if k == Flag::AutoPreset {
                    self.last_exe.clear()
                }
                if k == Flag::AutoConnect && o.on(k) && o.account.is_empty() {
                    if let Some(user) = crate::live::username(&self.m.user) {
                        o.account = user
                    } else {
                        self.m
                            .toast("Isi akun utama untuk koneksi otomatis".into(), 4)
                    }
                }
                self.save_later()
            }
            Action::Cycle(k) => {
                self.m.cfg.extra.cycle(k, &self.m.devices);
                self.save_later()
            }
            Action::TestSound(i) => {
                if self.playing.is_none() {
                    self.playing = Some(audio::play(&self.m.cfg.extra, i))
                }
            }
            Action::LoadPreset(i) => {
                if let Some(p) = self.m.cfg.extra.presets.get(i).cloned() {
                    p.apply(&mut self.m.cfg);
                    self.position();
                    self.m.toast(format!("Preset {} diterapkan", p.name), 2);
                }
            }
            Action::DeletePreset(i) => {
                if self.m.delete == Some(i) && i < self.m.cfg.extra.presets.len() {
                    self.m.cfg.extra.presets.remove(i);
                    self.m.delete = None;
                    self.last_exe.clear();
                    self.save_later()
                } else {
                    self.m.delete = Some(i)
                }
            }
            Action::SavePreset => {
                let p = Preset::from(&self.m.cfg);
                let list = &mut self.m.cfg.extra.presets;
                let msg = if p.name.is_empty() {
                    "Isi nama preset dulu"
                } else if list.iter().any(|old| {
                    !p.exe.is_empty()
                        && old.exe.eq_ignore_ascii_case(&p.exe)
                        && !old.name.eq_ignore_ascii_case(&p.name)
                }) {
                    "Proses sudah dipakai preset lain"
                } else if let Some(old) = list
                    .iter_mut()
                    .find(|old| old.name.eq_ignore_ascii_case(&p.name))
                {
                    *old = p;
                    "Preset diperbarui"
                } else if list.len() < 16 {
                    list.push(p);
                    "Preset disimpan"
                } else {
                    "Maksimal 16 preset"
                };
                self.last_exe.clear();
                self.m.toast(msg.into(), 2);
                self.save_later()
            }
            Action::Summary => {
                self.m.summary = !self.m.summary;
                self.ui.focus = Action::None;
            }
            Action::Home => {
                self.m.summary = false;
                self.m.feed = Feed::default();
                self.m.status.clear();
                self.ui.focus = Action::User;
            }
            Action::Export => {
                let _ = PostMessageW(Some(self.hwnd), PICK, WPARAM(5), LPARAM(0));
            }
            Action::Browse(k) => {
                let id = if let Field::Wav(i) = k { i } else { 4 };
                let _ = PostMessageW(Some(self.hwnd), PICK, WPARAM(id), LPARAM(0));
            }
            Action::Close => PostQuitMessage(0),
            Action::Minimize => {
                if self.m.cfg.extra.on(Flag::MinTray) {
                    self.tray_icon(true)
                }
                let _ = ShowWindow(self.hwnd, if self.tray { SW_HIDE } else { SW_MINIMIZE });
            }
            Action::Settings => {
                self.m.settings = !self.m.settings;
                self.m.page = Page::Index;
                self.m.settings_scroll = 0.;
                self.ui.focus = Action::None;
            }
            Action::User => {
                self.ui.select_all = !self.m.user.is_empty();
                self.ui.input_active = true;
            }
            Action::Clear => {
                self.m.user.clear();
                self.m.status.clear();
                self.ui.focus = Action::User;
                self.ui.input_active = true;
            }
            Action::Connect => {
                self.m.connect();
                self.ui.focus = if self.m.stage == Stage::Connecting {
                    Action::Stop
                } else {
                    Action::User
                };
            }
            Action::Stop => {
                if self.m.stage == Stage::Idle {
                    self.m.summary = false;
                    self.m.feed = Feed::default();
                    self.m.status.clear();
                } else {
                    self.m.stop("Koneksi berhenti.".into());
                }
                self.shortcut();
                self.ui.focus = if self.m.show_feed() {
                    Action::None
                } else {
                    Action::User
                };
            }
            Action::Game => {
                self.toggle_game(true);
                return;
            }
            Action::Auto => {
                self.m.cfg.auto_game = !self.m.cfg.auto_game;
                self.save_later();
            }
            Action::Obs => {
                self.m.cfg.show_in_obs = !self.m.cfg.show_in_obs;
                self.protect();
                self.save_later();
            }
            Action::Tab(events) => {
                self.m.feed.event_tab = events;
                self.m.feed.scroll = 0.;
                if events {
                    self.m.feed.unread = false
                }
            }
            Action::Latest => self.m.feed.scroll = 0.,
            Action::Corner(i) => {
                let r = workarea();
                self.m.cfg.x = Some(if i % 2 == 0 {
                    r.left + 24
                } else {
                    r.right - (self.canvas.w * self.scale) as i32 - 24
                });
                self.m.cfg.y = Some(if i < 2 {
                    r.top + 24
                } else {
                    r.bottom - (self.canvas.h * self.scale) as i32 - 24
                });
                self.position();
            }
            Action::Edit(k) => {
                self.ui.buffer = self.m.cfg.get(k).to_string();
                self.ui.select_all = true;
            }
            _ => {}
        }
        self.draw();
    }
    unsafe fn slide(&mut self, k: Setting, left: f32, right: f32, x: f32) {
        let (min, max) = k.bounds();
        let frac = ((x - left - 7.) / (right - left - 14.)).clamp(0., 1.);
        let n = min + ((max - min) as f32 * frac).round() as i32;
        if self.m.cfg.get(k) != n {
            self.set(k, n);
            self.draw();
        }
    }
    unsafe fn down(&mut self, x: f32, y: f32) {
        if self.m.game {
            return;
        }
        self.ui.keyboard = false;
        let action = self.ui.hit(x, y);
        self.drag = if x > self.canvas.w - 16. && y > self.canvas.h - 16. {
            Some(Drag::Size(cursor(), self.m.cfg.width, self.m.cfg.height))
        } else if action == Action::None && y < 52. {
            Some(Drag::Move(
                cursor(),
                self.m.cfg.x.unwrap_or_default(),
                self.m.cfg.y.unwrap_or_default(),
            ))
        } else if let Action::Slide(k) = action {
            let r = self.ui.area(action).unwrap();
            self.commit();
            self.ui.focus = action;
            self.slide(k, r.left, r.right, x);
            Some(Drag::Slide(k, r.left, r.right))
        } else {
            self.activate(action);
            None
        };
        if self.drag.is_some() {
            SetCapture(self.hwnd);
        }
    }
    unsafe fn motion(&mut self, x: f32, y: f32) {
        if self.m.game {
            return;
        }
        let p = cursor();
        match self.drag {
            Some(Drag::Move(start, x, y)) => {
                self.m.cfg.x = Some(x + p.x - start.x);
                self.m.cfg.y = Some(y + p.y - start.y);
                self.position();
            }
            Some(Drag::Size(start, w, h)) => {
                self.m.cfg.set(
                    Setting::Width,
                    w + ((p.x - start.x) as f32 / self.scale) as i32,
                );
                self.m.cfg.set(
                    Setting::Height,
                    h + ((p.y - start.y) as f32 / self.scale) as i32,
                );
                self.position();
                self.draw();
            }
            Some(Drag::Slide(k, l, r)) => self.slide(k, l, r, x),
            None => {
                let a = self.ui.hit(x, y);
                if a != self.ui.hover {
                    self.ui.hover = a;
                    self.draw();
                }
            }
        }
        let id = if x > self.canvas.w - 16. && y > self.canvas.h - 16. {
            IDC_SIZENWSE
        } else {
            match self.ui.hover {
                Action::User | Action::Edit(_) | Action::Text(_) => IDC_IBEAM,
                Action::None => IDC_ARROW,
                _ => IDC_HAND,
            }
        };
        SetCursor(LoadCursorW(None, id).ok());
    }

    unsafe fn insert(&mut self, s: &str) {
        let numeric = matches!(self.ui.focus, Action::Edit(_));
        let field = matches!(self.ui.focus, Action::Text(_));
        let text = if numeric || field {
            &mut self.ui.buffer
        } else if self.ui.focus == Action::User {
            &mut self.m.user
        } else {
            return;
        };
        if self.ui.select_all {
            text.clear();
            self.ui.select_all = false
        }
        for c in s.chars() {
            if text.len() >= if numeric { 4 } else { 512 } {
                break;
            }
            if (field && !c.is_control())
                || (c.is_ascii_graphic() && (!numeric || c.is_ascii_digit()))
            {
                text.push(c);
            }
        }
        if !numeric && !field {
            self.m.status.clear();
        }
        self.draw();
    }
    unsafe fn scroll(&mut self, by: f32) {
        if self.m.settings {
            self.m.settings_scroll += by;
        } else if self.m.show_feed() {
            self.m.feed.scroll = (self.m.feed.scroll - by).clamp(0., self.ui.max_scroll);
        }
        self.draw();
    }
    unsafe fn key(&mut self, key: VIRTUAL_KEY) {
        if self.m.game {
            return;
        }
        if let Some(i) = self.m.recording {
            self.record_key(i, key);
            return;
        }
        let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
        let focus = self.ui.focus;
        self.ui.keyboard = true;
        match key {
            VK_TAB => {
                let hits = &self.ui.hits;
                if hits.is_empty() {
                    return;
                }
                let index = hits.iter().position(|v| v.0 == focus);
                let reverse = GetKeyState(VK_SHIFT.0 as i32) < 0;
                let next = if reverse {
                    (index.unwrap_or(0) + hits.len() - 1) % hits.len()
                } else {
                    index.map(|i| (i + 1) % hits.len()).unwrap_or(0)
                };
                let (a, r) = hits[next];
                if self.m.settings && !matches!(a, Action::Settings | Action::Page(Page::Index)) {
                    if r.top < 54. {
                        self.m.settings_scroll -= 60. - r.top;
                    }
                    if r.bottom > self.canvas.h {
                        self.m.settings_scroll += r.bottom - self.canvas.h + 6.;
                    }
                }
                self.commit();
                self.ui.focus = a;
                if let Action::Text(k) = a {
                    self.ui.buffer = self.m.cfg.extra.field(k).clone();
                    self.ui.select_all = true;
                }
                if let Action::Edit(k) = a {
                    self.ui.buffer = self.m.cfg.get(k).to_string();
                    self.ui.select_all = true;
                }
                self.draw();
            }
            VK_ESCAPE => {
                if matches!(focus, Action::Edit(_) | Action::Text(_)) {
                    self.ui.focus = Action::None;
                    self.ui.select_all = false;
                } else if self.m.settings {
                    if self.m.page != Page::Index {
                        self.activate(Action::Page(Page::Index));
                        return;
                    }
                    self.m.settings = false;
                    self.ui.focus = Action::None;
                } else if self.m.stage == Stage::Connecting {
                    self.activate(Action::Stop);
                    return;
                } else {
                    self.ui.focus = Action::None;
                }
                self.draw();
            }
            VK_RETURN | VK_SPACE => match focus {
                Action::Text(_) if key == VK_SPACE => {}
                Action::Text(_) | Action::Edit(_) => {
                    self.commit();
                    self.draw();
                }
                Action::User => {
                    if key == VK_RETURN {
                        self.activate(Action::Connect)
                    }
                }
                Action::None => {
                    if !self.m.settings && !self.m.show_feed() && self.m.stage == Stage::Idle {
                        self.activate(Action::Connect)
                    }
                }
                _ => self.activate(focus),
            },
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => {
                let delta = if key == VK_LEFT || key == VK_DOWN {
                    -1
                } else {
                    1
                };
                if let Action::Slide(k) | Action::Edit(k) = focus {
                    self.set(k, self.m.cfg.get(k) + delta);
                    self.ui.buffer = self.m.cfg.get(k).to_string();
                    self.draw();
                } else {
                    self.scroll(-delta as f32 * 40.);
                }
            }
            VK_PRIOR => self.scroll(-180.),
            VK_NEXT => self.scroll(180.),
            VK_END => {
                self.m.feed.scroll = 0.;
                self.draw();
            }
            VK_BACK | VK_DELETE => {
                if let Action::Edit(_) | Action::User | Action::Text(_) = focus {
                    let text = if focus == Action::User {
                        &mut self.m.user
                    } else {
                        &mut self.ui.buffer
                    };
                    if self.ui.select_all || key == VK_DELETE {
                        text.clear()
                    } else {
                        text.pop();
                    }
                    self.ui.select_all = false;
                    self.draw();
                }
            }
            VK_A if ctrl => {
                self.ui.select_all = true;
                self.draw();
            }
            VK_V if ctrl => {
                if let Some(s) = paste(self.hwnd) {
                    self.insert(&s)
                }
            }
            _ => {}
        }
    }
    unsafe fn handle(&mut self, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        let x = (lp.0 as i16) as f32 / self.scale;
        let y = ((lp.0 >> 16) as i16) as f32 / self.scale;
        match msg {
            RESTORE_PANEL => self.restore_panel(),
            WM_SIZE if wp.0 == SIZE_RESTORED as usize => self.draw(),
            WM_CLOSE => PostQuitMessage(0),
            WM_TIMER if wp.0 == TICK => self.tick(),
            WM_HOTKEY if wp.0 == SHORTCUT as usize && (self.m.live() || self.m.game) => {
                self.toggle_game(true)
            }
            WM_HOTKEY if self.m.game => self.game_action(wp.0 as i32),
            WM_LBUTTONDOWN => self.down(x, y),
            WM_MOUSEMOVE => self.motion(x, y),
            WM_LBUTTONUP | WM_CAPTURECHANGED => {
                if self.drag.take().is_some() && msg == WM_LBUTTONUP {
                    let _ = ReleaseCapture();
                }
            }
            WM_MOUSEWHEEL if !self.m.game => self.scroll(-((wp.0 >> 16) as i16) as f32 * 0.45),
            WM_KEYDOWN => self.key(VIRTUAL_KEY(wp.0 as u16)),
            WM_CHAR if !self.m.game => {
                if let Some(ch) = char::from_u32(wp.0 as u32)
                    && !ch.is_control()
                    && GetKeyState(VK_CONTROL.0 as i32) >= 0
                {
                    self.insert(&ch.to_string());
                }
            }
            WM_SETFOCUS | WM_KILLFOCUS => {
                self.ui.input_active = msg == WM_SETFOCUS;
                if msg == WM_KILLFOCUS && matches!(self.ui.focus, Action::Edit(_) | Action::Text(_))
                {
                    self.commit();
                }
                self.draw();
            }
            WM_DPICHANGED | WM_DISPLAYCHANGE => {
                if msg == WM_DPICHANGED {
                    self.scale = (wp.0 as u16) as f32 / 96.;
                }
                self.position();
                self.draw();
            }
            TRAY if self.tray => match lp.0 as u32 {
                WM_LBUTTONUP => self.restore_panel(),
                WM_RBUTTONUP => {
                    if let Ok(menu) = CreatePopupMenu() {
                        let _ = AppendMenuW(menu, MF_STRING, 1, w!("Buka panel TikChat"));
                        let _ = AppendMenuW(menu, MF_STRING, 2, w!("Keluar"));
                        let p = cursor();
                        let chosen = TrackPopupMenu(
                            menu,
                            TPM_RETURNCMD | TPM_RIGHTBUTTON,
                            p.x,
                            p.y,
                            None,
                            self.hwnd,
                            None,
                        )
                        .0;
                        let _ = DestroyMenu(menu);
                        if chosen == 1 {
                            self.restore_panel()
                        } else if chosen == 2 {
                            PostQuitMessage(0)
                        }
                    }
                }
                _ => {}
            },
            n if n == self.taskbar && n != 0 && (self.tray || self.m.game) => {
                self.tray_icon(true);
                if !self.tray && (!self.m.game || !self.m.hotkey) {
                    self.restore_panel()
                }
            }
            _ => return None,
        }
        Some(LRESULT(0))
    }
}
// Run the modal Win32 picker outside the App borrow so LIVE events keep draining.
unsafe fn browse(hwnd: HWND, id: usize) {
    use windows::Win32::UI::Controls::Dialogs::*;
    let mut buf = [0u16; 4096];
    let export = id == 5 || id == 6;
    let filter = match id {
        6 | 7 => w!("Profil TikChat (*.json)\0*.json\0"),
        5 => w!("Ringkasan TikChat (*.txt)\0*.txt\0"),
        4 => w!("Aplikasi game (*.exe)\0*.exe\0"),
        _ => w!("Suara notifikasi (*.wav)\0*.wav\0"),
    };
    if export {
        let t = windows::Win32::System::SystemInformation::GetLocalTime();
        let name = format!(
            "TikChat-{:04}{:02}{:02}-{:02}{:02}{:02}.txt",
            t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
        );
        let name = if id == 6 {
            name.replace(".txt", ".json")
        } else {
            name
        };
        for (dst, u) in buf.iter_mut().zip(name.encode_utf16()) {
            *dst = u
        }
    }
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFilter: filter,
        lpstrFile: windows::core::PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrDefExt: if id == 6 {
            w!("json")
        } else if export {
            w!("txt")
        } else {
            PCWSTR::null()
        },
        Flags: OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | OFN_EXPLORER
            | if export {
                OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST
            },
        ..Default::default()
    };
    let picked = if export {
        GetSaveFileNameW(&mut dialog)
    } else {
        GetOpenFileNameW(&mut dialog)
    };
    if !picked.as_bool() {
        return;
    }
    let path =
        String::from_utf16_lossy(&buf[..buf.iter().position(|&x| x == 0).unwrap_or(buf.len())]);
    CURRENT.with(|cell| {
        let mut state = cell.borrow_mut();
        let Some(app) = state.as_mut() else { return };
        match id {
            6 if app.m.settings => app.m.toast(
                if app.m.cfg.export(std::path::Path::new(&path)).is_ok() {
                    "Profil disimpan"
                } else {
                    "Gagal menyimpan profil"
                }
                .into(),
                3,
            ),
            7 if app.m.settings => match Config::import(std::path::Path::new(&path)) {
                Ok(cfg) => {
                    app.replace_profile(cfg);
                    app.m
                        .toast("Profil dimuat · periksa opsi otomatis".into(), 4)
                }
                Err(_) => app.m.toast("File profil tidak valid".into(), 3),
            },
            5 if app.m.summary => {
                let result = std::fs::write(path, app.m.report());
                app.m.toast(
                    if result.is_ok() {
                        "Ringkasan tersimpan"
                    } else {
                        "Gagal menyimpan ringkasan"
                    }
                    .into(),
                    3,
                );
            }
            0..4 => {
                app.m.cfg.extra.wav[id] = path;
                app.save_later()
            }
            4 => {
                app.m.cfg.extra.exe = path.rsplit('\\').next().unwrap_or("").to_owned();
                app.save_later()
            }
            _ => {}
        }
        app.draw();
    });
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == PICK {
        let valid = CURRENT.with(|cell| {
            cell.try_borrow().ok().is_some_and(|state| {
                state.as_ref().is_some_and(|app| match w.0 {
                    5 => app.m.summary,
                    6 | 7 => app.m.settings && app.m.page == Page::Desktop,
                    4 => app.m.settings && app.m.page == Page::Presets,
                    0..4 => app.m.settings && app.m.page == Page::Audio,
                    _ => false,
                })
            })
        });
        if valid {
            browse(hwnd, w.0)
        }
        return LRESULT(0);
    }
    let result = CURRENT.with(|cell| cell.try_borrow_mut().ok()?.as_mut()?.handle(msg, w, l));
    result.unwrap_or_else(|| DefWindowProcW(hwnd, msg, w, l))
}
unsafe fn create(m: Model) -> Result<App> {
    let h = HINSTANCE(GetModuleHandleW(None)?.0);
    // MAKEINTRESOURCEW(1) identifies the embedded icon by numeric resource ID.
    let icon = LoadIconW(Some(h), PCWSTR(std::ptr::without_provenance(1)))
        .or_else(|_| LoadIconW(None, IDI_APPLICATION))?;
    let class = CLASS;
    let wc = WNDCLASSW {
        hInstance: h,
        hIcon: icon,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        lpszClassName: class,
        lpfnWndProc: Some(proc),
        ..Default::default()
    };
    if RegisterClassW(&wc) == 0 {
        return Err(windows::core::Error::from_thread());
    }
    let scale = GetDpiForSystem() as f32 / 96.;
    let mut m = m;
    let (x, y, width, height) = bounds(&mut m.cfg, scale);
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_APPWINDOW,
        class,
        w!("TikChat Native"),
        WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
        x,
        y,
        width,
        height,
        None,
        None,
        Some(h),
        None,
    )?;
    let canvas = Canvas::new(width, height, scale)?;
    Ok(App {
        m,
        hwnd,
        canvas,
        icon,
        scale,
        ui: Ui {
            focus: Action::User,
            ..Default::default()
        },
        tray: false,
        timer: 0,
        drag: None,
        save_at: None,
        playing: None,
        last_check: Instant::now(),
        last_exe: String::new(),
        last_clock: Instant::now(),
        extra_keys: [false; 4],
        taskbar: RegisterWindowMessageW(w!("TaskbarCreated")),
    })
}
pub unsafe fn run() -> Result<()> {
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    let Some(_instance) = single_instance()? else {
        CoUninitialize();
        return Ok(());
    };
    let (cfg, recovered) = Config::load();
    let mut app = create(Model {
        cfg,
        startup: crate::storage::startup(),
        ..Default::default()
    })?;
    let hwnd = app.hwnd;
    app.protect();
    if recovered {
        crate::storage::log("settings_recovered");
        app.m.toast("Profil dipulihkan dari cadangan".into(), 5)
    }
    app.m.user = app.m.cfg.extra.account.clone();
    if app.m.cfg.extra.on(Flag::AutoConnect) && !app.m.user.is_empty() {
        app.activate(Action::Connect)
    }
    app.draw();
    CURRENT.with(|cell| *cell.borrow_mut() = Some(app));
    let _ = ShowWindow(hwnd, SW_SHOW);
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    CURRENT.with(|cell| {
        if let Some(mut a) = cell.borrow_mut().take() {
            a.m.game = false;
            a.game_keys();
            if a.tray {
                a.tray_icon(false)
            }
            if a.m.hotkey {
                let _ = UnregisterHotKey(Some(hwnd), SHORTCUT);
            }
            let _ = a.m.cfg.save();
        }
    });
    let _ = DestroyWindow(hwnd);
    CoUninitialize();
    Ok(())
}

#[cfg(test)]
include!("native_test.rs");
