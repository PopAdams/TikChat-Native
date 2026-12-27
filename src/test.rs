use super::{live::*, model::*, paint::Canvas, ui::Ui};
use std::fs;
use windows::Win32::System::Com::*;
#[test]
fn render() {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
    }

    if std::env::var_os("TIKCHAT_CAPTURE").is_some() {
        fs::create_dir_all("target").unwrap();
    }
    let mut u = Ui::default();
    for (w, h, scale) in [
        (400, 600, 1.),
        (320, 380, 1.),
        (600, 900, 1.5),
        (327, 619, 1.),
    ] {
        let c = Canvas::new(w, h, scale).unwrap();
        let mut frame = |m: &mut Model, n: &str| {
            c.begin();
            u.draw(&c, m);
            c.finish().unwrap();
            let bits =
                unsafe { std::slice::from_raw_parts(c.pixels.cast::<u8>(), (w * h * 4) as usize) };
            if std::env::var_os("TIKCHAT_CAPTURE").is_some() {
                fs::write(format!("target/{n}-{w}-{h}.bgra"), bits).unwrap();
            }
            assert!(bits.as_chunks::<4>().0.iter().any(|p| p[3] > 120), "{n}");
            if m.game {
                assert!(bits.as_chunks::<4>().0.iter().any(|p| p[3] == 0));
            }
        };
        let mut m = Model {
            hotkey: true,
            ..Default::default()
        };
        m.cfg.width = (w as f32 / scale) as i32;
        m.cfg.height = (h as f32 / scale) as i32;
        if w == 327 {
            m.cfg.game_font = 17;
            m.cfg.game_opacity = 29;
            m.cfg.opacity = 0;
            m.cfg.message_limit = 40;
        }
        frame(&mut m, "home");
        m.settings = true;
        frame(&mut m, "settings");
        use crate::options::{Flag, Page};
        for (page, label) in [
            (Page::Layout, "layout"),
            (Page::Style, "style"),
            (Page::Alerts, "alerts"),
            (Page::Filter, "filter"),
            (Page::Stats, "stats"),
            (Page::Audio, "audio"),
            (Page::Presets, "presets"),
            (Page::Connect, "connect"),
            (Page::Keys, "keys"),
            (Page::Desktop, "desktop"),
            (Page::Diagnostics, "diagnostics"),
            (Page::About, "about"),
        ] {
            m.page = page;
            frame(&mut m, label);
            m.settings_scroll = 9999.;
            frame(&mut m, &format!("{label}end"));
            m.settings_scroll = 0.;
        }
        m.settings = false;
        m.feed = Feed::preview(&m.cfg);
        m.user = "tikchat.demo".into();
        m.stage = Stage::Live;
        m.feed.likes = Some(18456);
        m.feed.viewers = Some(1248);
        for (n, s) in [
            ("Kirana", "Wah keren banget!"),
            ("agung.pr", "Live sampai jam berapa kak?"),
            ("Yusuf", "Mantap, clutch tadi!"),
            ("Reza", "Hadir dari Jogja"),
        ] {
            m.feed.add(Line::new(Kind::Chat, n, s), true, &m.cfg);
        }
        m.feed.stats.peak = 1872;
        m.feed.stats.likes_at_start = Some(14533);
        frame(&mut m, "feed");
        m.status = "LIVE selesai".into();
        m.feed.stats.start =
            std::time::Instant::now().checked_sub(std::time::Duration::from_secs(726));
        m.summary = true;
        frame(&mut m, "summary");
        m.summary = false;
        m.status.clear();
        m.game = true;
        m.cfg.extra.set(Flag::Ticker, true);
        frame(&mut m, "hud");
        m.feed.pause();
        m.feed
            .add(Line::new(Kind::Chat, "Bima", "Baru masuk!"), true, &m.cfg);
        frame(&mut m, "paused");
        m.feed.missed = 60;
        frame(&mut m, "overflow");
        m.feed.pause();
        if w == 327 && std::env::var_os("TIKCHAT_CAPTURE").is_some() {
            let mut scene = Canvas::new(1280, 720, 1.).unwrap();
            scene.begin();
            scene.scene(24., 24., 327., 619.);
            Ui::default().draw(&scene, &mut m);
            scene.finish().unwrap();
            let px =
                unsafe { std::slice::from_raw_parts(scene.pixels.cast::<u8>(), 1280 * 720 * 4) };
            fs::write("target/scene-1280-720.bgra", px).unwrap();
        }
        m.bottom = true;
        m.cfg.game_font = 26;
        m.cfg.game_opacity = 0;
        m.toast("Mode Game  ·  Ctrl + Shift + F8".into(), 3);
        frame(&mut m, "big");
    }
    unsafe {
        CoUninitialize();
    }
}

use crate::options::{Flag, Options, Preset, mentioned};
#[test]
fn freeze_step_and_moderation() {
    let mut m = Model::default();
    m.cfg.message_limit = 5;
    for i in 0..12 {
        if i == 3 {
            m.feed.pause()
        }
        let mut line = Line::new(Kind::Chat, "T", "test");
        line.id = i.to_string();
        m.apply(Update::Line(line));
    }
    assert_eq!(m.feed.frozen.as_ref().unwrap().len(), 3);
    assert_eq!(m.feed.pending(), 9);
    m.feed.advance(5);
    assert_eq!(m.feed.frozen.as_ref().unwrap().back().unwrap().id, "3");
    assert_eq!(m.feed.pending(), 8);
    m.apply(Update::Remove(
        vec!["7".into(), "1".into(), "3".into()],
        vec![],
    ));
    assert_eq!(m.feed.frozen.as_ref().unwrap().len(), 2);
    assert_eq!(m.feed.pending(), 7);
    m.feed.pause();
    assert!(m.feed.frozen.is_none() && m.feed.backlog.is_empty());
    assert_eq!(m.feed.chat.len(), 4);
}
#[test]
fn filters_and_labels() {
    assert!(mentioned("Halo @Demo.az!", "demo.az"));
    assert!(!mentioned("email@demo.az", "demo.az"));
    assert!(!mentioned("@demo.az_lain", "demo.az"));
    assert!(!mentioned("@demo.az.lain", "demo.az"));
    let mut m = Model {
        user: "demo".into(),
        ..Default::default()
    };
    let o = &mut m.cfg.extra;
    o.muted = "@raka".into();
    o.blocked = "jualan, spam".into();
    for k in [Flag::Collapse, Flag::Links, Flag::Emoji] {
        o.set(k, true)
    }
    let mut line = Line::new(Kind::Chat, "A", "hello");
    line.handle = "Raka".into();
    assert!(o.blocks(&line));
    for s in [
        "www.test.com",
        "https://example.org",
        "SPAM",
        "jualan",
        "😅😅😅😅😅😅😅😅",
    ] {
        assert!(o.blocks(&Line::new(Kind::Chat, "B", s)))
    }
    for _ in 0..2 {
        m.apply(Update::Line(Line::new(Kind::Chat, "B", "Hai @demo?")));
    }
    assert_eq!(m.feed.chat.len(), 1);
    let l = &m.feed.chat[0];
    assert!(l.first && l.mention && l.count == 2);
    assert_eq!(m.cfg.extra.highlight(l).unwrap().0, "MENTION");
    assert_eq!(m.cue, Some(2));
}
#[test]
fn gifts_share_and_summary() {
    use serde_json::json;
    use tiktok_live_connector_rust::WebcastEvent as W;
    let mut m = Model {
        stage: Stage::Connecting,
        ..Default::default()
    };
    m.apply(Update::Connected);
    m.game = true;
    let mut gift = json!({"user":{"nickname":"Alya","displayId":"alya.01"},"gift":{"type":1,"name":"Rose","diamondCount":50},"repeatCount":2,"repeatEnd":0});
    assert!(decode(W::Gift, &gift, false).is_none());
    gift["repeatEnd"] = json!(1);
    m.apply(decode(W::Gift, &gift, false).unwrap());
    m.apply(decode(W::Share, &gift, false).unwrap());
    assert_eq!(m.feed.stats.gifts, 2);
    assert_eq!(m.feed.alerts[4].as_ref().unwrap().handle, "alya.01");
    assert!(m.feed.alerts[5].is_some());
    m.feed.expire(
        std::time::Instant::now() + std::time::Duration::from_secs(8),
        &m.cfg.extra,
    );
    assert!(m.feed.alerts[4].is_some() && m.feed.alerts[5].is_none());
    for update in [
        Update::Viewers(125),
        Update::Viewers(4),
        Update::Likes(20),
        Update::Likes(28),
        Update::Line(Line::new(Kind::Chat, "A", "a")),
        Update::Line(Line::new(Kind::Chat, "B", "b")),
        Update::Line(Line::new(Kind::Chat, "B", "ok")),
        Update::End("Selesai".into()),
    ] {
        m.apply(update);
    }
    assert!(m.summary && m.game);
    assert_eq!(m.feed.stats.peak, 125);
    assert_eq!(m.feed.like_delta(), Some(8));
    assert_eq!(m.feed.stats.top()[0].1, 2);
}
#[test]
fn migrate_and_preset() {
    let mut c: Config =
        serde_json::from_str(r#"{"gameFont":17,"gameOpacity":29,"width":327,"height":619}"#)
            .unwrap();
    assert_eq!(c.extra.seconds, Options::default().seconds);
    assert!(
        !c.extra.on(Flag::AutoConnect) && !c.extra.on(Flag::Sound) && !c.extra.on(Flag::AutoPreset)
    );
    c.extra.set(Flag::Right, true);
    c.extra.preset = "FPS".into();
    c.extra.set(Flag::Disabled(1), true);
    let p = Preset::from(&c);
    c.extra.presets.push(p.clone());
    c.width = 555;
    c.extra.set(Flag::Right, false);
    p.apply(&mut c);
    assert_eq!(c.width, 327);
    assert!(c.extra.on(Flag::Right));
    assert_eq!(c.game_opacity, 29);
    let json = serde_json::to_string(&c).unwrap();
    let d: Config = serde_json::from_str(&json).unwrap();
    assert_eq!(d.extra.presets[0].name, "FPS");
    assert!(d.extra.on(Flag::Disabled(1)));
}
#[test]
fn moderation_of_merged_comments() {
    let mut m = Model::default();
    m.cfg.extra.set(Flag::Collapse, true);
    for id in ["1", "2", "3", "3"] {
        let mut l = Line::new(Kind::Chat, "Viewer", "private text");
        l.id = id.into();
        m.apply(Update::Line(l));
    }
    assert_eq!(m.feed.chat[0].count, 3);
    m.feed.pause();
    m.apply(Update::Remove(vec!["1".into(), "2".into()], vec![]));
    assert_eq!(m.feed.chat[0].count, 1);
    assert_eq!(m.feed.frozen.as_ref().unwrap()[0].id, "3");
    m.apply(Update::Remove(vec!["3".into()], vec![]));
    assert!(m.feed.chat.is_empty());
    assert!(!m.report().contains("private text"));
}
#[test]
fn palette_and_bounded_burst() {
    let mut m = Model {
        game: true,
        ..Default::default()
    };
    m.cfg.extra.set(Flag::Disabled(2), true);
    for i in 0..12_000 {
        let l = Line::new(Kind::Chat, &i.to_string(), "hi");
        m.apply(Update::Line(l));
    }
    m.apply(Update::Line(Line::new(Kind::Like, "Z", "like")));
    assert!(m.feed.alerts[2].is_none());
    assert_eq!(m.feed.events.len(), 1);
    assert_eq!(m.feed.stats.people.len(), 10000);
    assert_eq!(m.feed.stats.chats, 12000);
    assert_eq!(m.feed.chat.len(), 14);
    m.cfg.extra.colors[2] = usize::MAX;
    m.cfg.extra.normalize();
    assert!(m.cfg.extra.colors[2] < crate::options::PALETTE.len());
}
#[test]
fn pause_overflow_and_replay() {
    let mut m = Model::default();
    m.cfg.message_limit = 40;
    m.feed.pause();
    for i in 1..=260 {
        let mut l = Line::new(Kind::Chat, "Chat", "Hello");
        l.id = i.to_string();
        m.apply(Update::Line(l));
    }
    assert_eq!(m.feed.pending(), 200);
    assert_eq!(m.feed.missed, 60);
    for i in 61..=260 {
        m.feed.advance(40);
        assert_eq!(
            m.feed.frozen.as_ref().unwrap().back().unwrap().id,
            i.to_string()
        );
    }
    assert_eq!(m.feed.pending(), 0);
    m.feed.resume();
    assert_eq!(m.feed.missed, 0);
    let mut old = Line::new(Kind::Chat, "Chat", "Hello");
    old.id = "23".into();
    old.initial = true;
    m.apply(Update::Line(old));
    assert_eq!(m.feed.stats.chats, 260);
}
#[test]
fn reconnect_lifecycle() {
    assert_eq!(retry_delay(0, false), Some(15));
    assert_eq!(retry_delay(1, false), Some(30));
    assert_eq!(retry_delay(2, false), Some(60));
    assert_eq!(retry_delay(3, false), None);
    assert_eq!(retry_delay(100, true), Some(60));
    let mut m = Model::default();
    for n in 0..50 {
        m.stage = Stage::Connecting;
        m.feed = Feed::default();
        m.apply(Update::Connected);
        assert!(m.live());
        let start = m.feed.stats.start;
        m.apply(Update::Stalled);
        m.apply(Update::Retry(15));
        assert!(m.stalled && m.stage == Stage::Retry);
        m.apply(Update::Connected);
        assert!(!m.stalled && start == m.feed.stats.start);
        m.apply(Update::End(if n % 2 == 0 {
            FINISHED.into()
        } else {
            "Gangguan".into()
        }));
        assert_eq!(m.disconnected, n % 2 != 0);
        assert!(!m.live());
    }
}
#[test]
fn cached_overlay_is_faithful() {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap() }
    {
        let mut m = Model {
            game: true,
            stage: Stage::Live,
            ..Default::default()
        };
        let mut u = Ui::default();
        let c = Canvas::new(491, 929, 1.5).unwrap();
        let mut render = |m: &mut Model| {
            c.begin();
            u.draw(&c, m);
            c.finish().unwrap();
            unsafe { std::slice::from_raw_parts(c.pixels.cast::<u8>(), 491 * 929 * 4) }.to_vec()
        };
        m.apply(Update::Line(Line::new(Kind::Chat, "A", "halo chat")));
        let base = render(&mut m);
        assert!(c.has_chat_layer());
        assert!(base == render(&mut m), "cached overlay mismatch");
        m.apply(Update::Line(Line::new(Kind::Join, "B", "bergabung")));
        let join = render(&mut m);
        assert!(join != base);
        assert_eq!(&join[..491 * 100 * 4], &base[..491 * 100 * 4]);
        m.apply(Update::Line(Line::new(Kind::Chat, "B", "test")));
        assert!(render(&mut m) != join);
    }
    unsafe { CoUninitialize() }
}
#[test]
fn alert_storm() {
    let mut m = Model {
        game: true,
        ..Default::default()
    };
    for i in 0..1000 {
        let kind = if i % 2 == 0 { Kind::Gift } else { Kind::Follow };
        let mut line = Line::new(kind, "Viewer", "Rose");
        line.id = i.to_string();
        m.apply(Update::Line(line));
    }
    assert_eq!((m.feed.follows, m.feed.stats.gifts), (500, 500));
    assert_eq!(m.feed.events.len(), m.cfg.message_limit as usize);
    assert_eq!(m.feed.alerts.iter().flatten().count(), 2);
    assert!(m.feed.chat.is_empty());
}
#[test]
#[ignore = "Local off-screen render benchmark"]
fn benchmark_game() {
    use std::time::Instant;
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap() }
    {
        let mut m = Model {
            game: true,
            stage: Stage::Live,
            ..Default::default()
        };
        m.cfg.game_font = 17;
        m.cfg.game_opacity = 29;
        m.cfg.message_limit = 40;
        let c = Canvas::new(491, 929, 1.5).unwrap();
        let mut u = Ui::default();
        for mode in ["new_chat", "cache_hit", "full_redraw"] {
            let mut us = Vec::new();
            for i in 0..500 {
                if mode == "new_chat" {
                    for n in 0..100 {
                        let mut l = Line::new(
                            Kind::Chat,
                            &format!("User{}", i * 100 + n),
                            "Halo, masih main sampai jam berapa?",
                        );
                        l.id = (i * 100 + n).to_string();
                        m.apply(Update::Line(l));
                    }
                }
                if mode == "full_redraw" {
                    c.invalidate_chat()
                }
                let start = Instant::now();
                c.begin();
                u.draw(&c, &mut m);
                c.finish().unwrap();
                us.push(start.elapsed().as_micros());
            }
            us.sort_unstable();
            println!(
                "{mode}: p50={}us p95={}us, history={}",
                us[249],
                us[474],
                m.feed.chat.len()
            );
            assert_eq!(m.feed.chat.len(), 40);
        }
    }
    unsafe { CoUninitialize() }
}
