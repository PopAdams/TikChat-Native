const RESTORE_PANEL: u32 = WM_APP + 3;
const CLASS: PCWSTR = w!("TikChatNativeWindow");
struct Instance(HANDLE);
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
unsafe fn single_instance() -> Result<Option<Instance>> {
    use windows::Win32::System::Threading::CreateMutexW;
    let lock = Instance(CreateMutexW(None, false, w!("Local\\TikChatNative-v1"))?);
    if GetLastError() == ERROR_ALREADY_EXISTS {
        for _ in 0..20 {
            if let Ok(hwnd) = FindWindowW(CLASS, w!("TikChat Native")) {
                let _ = PostMessageW(Some(hwnd), RESTORE_PANEL, WPARAM(0), LPARAM(0));
                break;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        return Ok(None);
    }
    Ok(Some(lock))
}
impl App {
    unsafe fn restore_panel(&mut self) {
        if self.m.game {
            self.toggle_game(true);
            return;
        }
        if self.tray {
            self.tray_icon(false)
        }
        if !cfg!(test) {
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(self.hwnd);
        }
        self.draw()
    }
    unsafe fn bind_keys(&mut self, keys: [u16; 5]) {
        if self.m.hotkey {
            let _ = UnregisterHotKey(Some(self.hwnd), SHORTCUT);
            self.m.hotkey = false;
        }
        self.m.cfg.extra.keys = keys;
        self.shortcut();
        self.save_later()
    }
    unsafe fn record_key(&mut self, i: usize, key: VIRTUAL_KEY) {
        if matches!(key, VK_CONTROL | VK_SHIFT | VK_MENU) {
            return;
        }
        self.m.recording = None;
        self.ui.focus = Action::None;
        let mut keys = self.m.cfg.extra.keys;
        if key == VK_ESCAPE || keys[i] == key.0 {
            self.draw();
            return;
        }
        let reason = if crate::options::key_name(key.0).is_none() {
            "Tombol tidak didukung"
        } else if keys.contains(&key.0) {
            "Tombol sudah dipakai TikChat"
        } else if RegisterHotKey(
            Some(self.hwnd),
            SHORTCUT + 10,
            MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
            key.0.into(),
        )
        .is_err()
        {
            "Pintasan dipakai aplikasi lain"
        } else {
            let _ = UnregisterHotKey(Some(self.hwnd), SHORTCUT + 10);
            keys[i] = key.0;
            self.bind_keys(keys);
            "Pintasan disimpan"
        };
        self.m.toast(reason.into(), 2);
        self.draw();
    }
    unsafe fn replace_profile(&mut self, cfg: Config) {
        self.m.cfg = cfg;
        self.bind_keys(self.m.cfg.extra.keys);
        if self.m.stage == Stage::Idle && !self.m.show_feed() {
            self.m.user = self.m.cfg.extra.account.clone()
        }
        self.m.feed.trim(self.m.cfg.message_limit as usize);
        self.last_exe.clear();
        self.m.settings_scroll = 0.;
        self.m.confirm_reset = false;
        self.position();
        self.protect();
    }
    // Only invalidate content that the user can see. The feed still records all accepted events.
    fn visible_update(&self, update: &Update) -> bool {
        use crate::live::Kind;
        use crate::options::{Flag::*, slot};
        let o = &self.m.cfg.extra;
        let f = &self.m.feed;
        match update {
            Update::Activity | Update::Stalled => false,
            Update::Likes(n) => {
                f.likes != Some(*n) && (!self.m.game || o.on(Ticker) && o.on(Likes))
            }
            Update::Viewers(n) => {
                f.viewers != Some(*n)
                    && (!self.m.game
                        || o.on(Ticker) && (o.on(Viewers) || o.on(Peak) && *n > f.stats.peak))
            }
            Update::Line(l) if self.m.game => {
                if l.kind == Kind::Chat {
                    return true;
                }
                !o.on(Disabled(slot(l)))
                    || o.on(Ticker)
                        && match l.kind {
                            Kind::Follow => o.on(Follows),
                            Kind::Gift => o.on(GiftCount),
                            _ => false,
                        }
            }
            _ => true,
        }
    }
}
