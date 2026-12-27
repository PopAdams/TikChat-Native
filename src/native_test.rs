#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;
    #[test]
    fn native_window() {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
            let mut a = create(Model::default()).unwrap();
            assert_eq!(
                process_name(a.hwnd).unwrap(),
                std::env::current_exe()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
            );
            a.draw();
            a.canvas.present(a.hwnd, 255).unwrap();
            a.activate(Action::Edit(Setting::GameAlpha));
            a.insert("37");
            a.key(VK_RETURN);
            assert_eq!(a.m.cfg.game_opacity, 37);
            a.activate(Action::Settings);
            a.activate(Action::Page(Page::Alerts));
            a.scroll(5000.);
            assert!(a.m.settings_scroll > 0.);
            a.down(26., 25.);
            assert_eq!(a.m.page, Page::Index);
            a.activate(Action::Page(Page::Presets));
            a.activate(Action::Text(Field::Preset));
            a.insert("Game satu");
            a.key(VK_RETURN);
            a.activate(Action::Text(Field::Exe));
            a.insert("Game.exe");
            a.key(VK_RETURN);
            a.activate(Action::SavePreset);
            a.set(Setting::GameAlpha, 22);
            a.activate(Action::LoadPreset(0));
            assert_eq!(a.m.cfg.game_opacity, 37);
            assert_eq!(a.m.cfg.extra.preset, "Game satu");
            a.activate(Action::DeletePreset(0));
            assert_eq!(a.m.cfg.extra.presets.len(), 1);
            a.activate(Action::DeletePreset(0));
            assert_eq!(a.m.cfg.extra.presets.len(), 0);
            a.activate(Action::Page(Page::Filter));
            a.activate(Action::Text(Field::Words));
            a.insert("mabar, suara mic");
            a.key(VK_RETURN);
            assert_eq!(a.m.cfg.extra.words, "mabar, suara mic");
            a.key(VK_ESCAPE);
            assert_eq!(a.m.page, Page::Index);
            a.key(VK_ESCAPE);
            assert!(!a.m.settings);
            a.save_at = None;
            a.activate(Action::Game);
            assert!(a.m.game && a.m.demo.is_some());
            assert!(a.m.hotkey || a.tray);
            a.handle(WM_HOTKEY, WPARAM((SHORTCUT + 1) as usize), LPARAM(0));
            assert!(a.m.active_feed().frozen.is_some());
            a.game_action(SHORTCUT + 2);
            assert!(a.m.hidden);
            let px = std::slice::from_raw_parts(
                a.canvas.pixels.cast::<u8>(),
                (a.canvas.w * a.canvas.h) as usize * 4,
            );
            assert!(px.as_chunks::<4>().0.iter().all(|p| p[3] == 0));
            a.game_action(SHORTCUT + 2);
            a.game_action(SHORTCUT + 3);
            assert!(!a.m.hidden && a.m.cfg.extra.on(Flag::Ticker));
            a.game_action(SHORTCUT + 3);
            a.save_at = None;
            let mask = WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
            let style = GetWindowLongPtrW(a.hwnd, GWL_EXSTYLE) as u32;
            assert_eq!(style & mask.0, mask.0);
            a.m.demo.as_mut().unwrap().1 = Instant::now();
            a.tick();
            assert!(!a.m.game && !a.m.hotkey && !a.tray);
            assert_eq!(
                GetWindowLongPtrW(a.hwnd, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0,
                0
            );
            // Reserve the shortcut ourselves to exercise the tray recovery path.
            let reserved = RegisterHotKey(
                None,
                12345,
                MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                VK_F8.0.into(),
            )
            .is_ok();
            a.activate(Action::Game);
            assert!(!a.m.hotkey && a.tray);
            a.handle(TRAY, WPARAM(1), LPARAM(WM_LBUTTONUP as _));
            assert!(!a.m.game);
            if reserved {
                UnregisterHotKey(None, 12345).unwrap();
            }
            a.m.stage = Stage::Live;
            a.toggle_game(false);
            if a.m.hotkey {
                a.handle(WM_HOTKEY, WPARAM(SHORTCUT as _), LPARAM(0));
            } else {
                a.handle(TRAY, WPARAM(1), LPARAM(WM_LBUTTONUP as _));
            }
            assert!(!a.m.game);
            a.activate(Action::Stop);
            a.m.cfg.extra.set(Flag::Disabled(1), true);
            a.m.game = true;
            assert!(!a.visible_update(&Update::Line(crate::live::Line::new(
                crate::live::Kind::Join,
                "T",
                ""
            ))));
            a.m.cfg.extra.set(Flag::Disabled(1), false);
            a.m.game = false;
            a.activate(Action::Settings);
            a.activate(Action::Page(Page::Keys));
            a.activate(Action::Bind(1));
            a.key(VK_F5);
            assert_eq!(a.m.cfg.extra.keys[1], VK_F5.0);
            a.activate(Action::DefaultKeys);
            a.activate(Action::Settings);
            a.save_at = None;
            if std::env::var_os("TIKCHAT_SWITCH_TEST").is_some() {
                a.m.stage = Stage::Live;
                for _ in 0..250 {
                    a.toggle_game(false);
                    assert!(a.m.game);
                    a.toggle_game(false);
                    assert!(!a.m.game && !a.tray);
                }
                a.activate(Action::Stop);
            }
            if let Ok(user) = std::env::var("TIKCHAT_TEST_LIVE") {
                a.m.cfg.game_opacity = 29;
                a.m.cfg.game_font = 17;
                a.m.cfg.message_limit = 40;
                a.m.user = user;
                if std::env::var_os("TIKCHAT_WAIT").is_some() {
                    a.m.cfg.extra.set(Flag::Wait, true);
                }
                a.activate(Action::Connect);
                let mut start = None;
                let mut alerts = [false; 3];
                let mut observed = false;
                let seconds = std::env::var("TIKCHAT_SECONDS")
                    .ok()
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(60)
                    .clamp(1, 14400);
                let timeout = Instant::now() + Duration::from_secs(seconds + 40);
                while Instant::now() < timeout {
                    a.tick();
                    if a.m.stage == Stage::Idle {
                        break;
                    }
                    if a.m.stage == Stage::Live {
                        assert!(a.m.game);
                        let when = start.get_or_insert_with(Instant::now);
                        for (i, b) in alerts.iter_mut().enumerate() {
                            *b |= a.m.feed.alerts[i].is_some()
                        }
                        if a.m.feed.chat.iter().any(|l| {
                            !l.body.is_empty() && !l.name.is_empty() && l.name != "Penonton"
                        }) {
                            observed = true
                        }
                        if when.elapsed() > Duration::from_secs(seconds) {
                            break;
                        }
                    }
                    std::thread::sleep(Duration::from_millis(90));
                }
                println!(
                    "connected={} chat={} readable={} viewers={} likes={} alerts={alerts:?} status={}",
                    start.is_some(),
                    a.m.feed.chat.len(),
                    observed,
                    a.m.feed.viewers.is_some(),
                    a.m.feed.likes.is_some(),
                    a.m.status
                );
                if a.m.game {
                    a.toggle_game(false);
                }
                a.activate(Action::Stop);
                assert!(start.is_some_and(|t| t.elapsed() >= Duration::from_secs(seconds)));
            }
            let _ = DestroyWindow(a.hwnd);
            drop(a);
            CoUninitialize();
        }
    }
}
