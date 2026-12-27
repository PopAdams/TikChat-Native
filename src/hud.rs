fn shadow(c: &Canvas, t: &Text, x: f32, y: f32) {
    for (dx, dy) in [(0., 1.5), (1., 0.), (-1., 0.), (0., -1.)] {
        c.ink(t, x + dx, y + dy, 0x02050b)
    }
}
fn name_color(o: &Options, name: &str) -> u32 {
    match o.name {
        1 => FG,
        2 => u32::from_str_radix(o.custom_color.trim_start_matches('#'), 16).unwrap_or(MINT),
        _ => tint(name),
    }
}
fn body(o: &Options, l: &Line) -> String {
    let mut s = if o.cap > 0 && l.body.chars().nth(o.cap as usize).is_some() {
        let mut s: String = l.body.chars().take(o.cap as usize).collect();
        s.push('…');
        s
    } else {
        l.body.clone()
    };
    if l.count > 1 {
        s.push_str(&format!("  ×{}", l.count))
    }
    s
}
struct Bubble {
    t: Text,
    prefix: u32,
    ink: u32,
    accent: bool,
}
impl Bubble {
    fn new(c: &Canvas, m: &Model, l: &Line, w: f32, h: f32) -> Self {
        let o = &m.cfg.extra;
        let mark = o.highlight(l);
        let mut prefix = if o.on(Flag::Stamp) {
            format!("{}  ", l.stamp)
        } else {
            String::new()
        };
        if let Some((tag, _)) = mark {
            prefix.push_str(tag);
            prefix.push_str("  ")
        }
        prefix.extend(l.name.chars().take(20));
        let face = (if o.font == 0 { 0 } else { 1 + o.font * 3 }) + o.weight;
        let t = c.layout(
            &format!("{prefix}  {}", body(o, l)),
            m.cfg.game_font as f32,
            face as u8,
            w - 22.,
            h - 10.,
            true,
        );
        Self {
            t,
            prefix: prefix.encode_utf16().count() as u32,
            ink: mark.map_or_else(|| name_color(o, &l.name), |v| v.1),
            accent: mark.is_some(),
        }
    }
    fn draw(&self, c: &Canvas, m: &Model, r: Rect, y: f32) {
        let o = &m.cfg.extra;
        let w = self.t.w + 22.;
        let x = if o.on(Flag::Right) {
            r.right - w
        } else {
            r.left
        };
        let h = self.t.h + 10.;
        let area = rect(x, y, w, h);
        c.alpha(
            area,
            (o.radius as f32).min(h / 2.),
            VANISH,
            m.cfg.game_opacity as f32 / 100.,
        );
        if self.accent {
            c.fill(rect(x + 2., y + 6., 3., h - 12.), 1.5, self.ink)
        }
        let (x, y) = (x + 11., y + 5.);
        if o.on(Flag::Shadow) {
            c.ink(&self.t, x + 1., y + 1.8, 0x000107)
        }
        if o.on(Flag::Outline) {
            shadow(c, &self.t, x, y)
        }
        c.highlight(&self.t, self.prefix, self.ink);
        c.ink(&self.t, x, y, FG);
    }
}
fn bubbles<'a>(
    c: &Canvas,
    m: &Model,
    r: Rect,
    lines: impl Iterator<Item = &'a Line>,
    bottom: bool,
) {
    let o = &m.cfg.extra;
    let gap = o.gap as f32;
    let mut used = 0.;
    let mut list = Vec::new();
    for l in lines.take(m.cfg.message_limit as usize) {
        let bubble = Bubble::new(c, m, l, r.right - r.left, r.bottom - r.top);
        if used + bubble.t.h + 10. > r.bottom - r.top {
            break;
        }
        used += bubble.t.h + 10. + gap;
        list.push(bubble);
    }
    if !o.on(Flag::Top) {
        list.reverse()
    }
    let mut y = if bottom {
        r.bottom - (used - gap).max(0.)
    } else {
        r.top
    };
    c.clip(r);
    for b in list {
        b.draw(c, m, r, y);
        y += b.t.h + 10. + gap
    }
    c.unclip();
}
fn sample(c: &Canvas, m: &Model, r: Rect) {
    let contrast = c.contrast.replace(false);
    c.landscape(r);
    let lines = [
        Line::new(Kind::Chat, "Raka", "Awas kiri 👀"),
        Line::new(Kind::Chat, "Naya", "Suara aman, Kak!"),
    ];
    bubbles(
        c,
        m,
        rect(
            r.left + 9.,
            r.top + 3.,
            r.right - r.left - 18.,
            r.bottom - r.top - 10.,
        ),
        lines.iter(),
        true,
    );
    c.border(r, 1., BORDER);
    c.contrast.set(contrast);
}
fn notification(c: &Canvas, o: &Options, l: &Line, i: usize, y: f32) {
    let fs = o.alert_size as f32;
    let h = fs + 15.;
    let color = PALETTE[o.colors[i]];
    let detail = match i {
        0 => {
            if l.count == 1 {
                "Follow baru".into()
            } else {
                format!("Follow  +{}", l.count - 1)
            }
        }
        1 => {
            if l.count == 1 {
                "bergabung".into()
            } else {
                format!("+{} bergabung", l.count - 1)
            }
        }
        2 => format!(
            "{}{} like",
            if l.body == "dkk." { "dkk. " } else { "" },
            format_count(l.count)
        ),
        3 | 4 => format!("{}  ×{}", l.body.trim_start_matches("mengirim "), l.count),
        _ => "membagikan LIVE".into(),
    };
    let strong = matches!(i, 0 | 3 | 4);
    let glyph = [
        '\u{e8fa}', '\u{e77b}', '\u{eb51}', '\u{e734}', '\u{e735}', '\u{e72d}',
    ][i];
    let dt = c.layout(&detail, fs, 2, c.w * 0.56, h, false);
    let nt = c.layout(&l.name, fs, 2, c.w - dt.w - 57., h, false);
    let width = (dt.w + nt.w + 55.).min(c.w - 2.);
    let x = if o.on(Flag::Right) {
        c.w - width - 1.
    } else {
        1.
    };
    let area = rect(x, y, width, h);
    c.alpha(area, 8., VANISH, o.alert_opacity as f32 / 100.);
    if strong {
        c.border(area, 8., color);
        c.fill(rect(x + 3., y + 3., dt.w + 31., h - 6.), 5., color);
        c.icon(rect(x + 4., y, 24., h), glyph, fs.min(17.), BG);
        c.ink(&dt, x + 27., y + (h - dt.h) / 2., BG);
    } else {
        c.icon(rect(x + 4., y + 1., 27., h), glyph, fs, BLACK);
        c.icon(rect(x + 4., y, 27., h), glyph, fs, color);
        let (tx, ty) = (x + 41. + nt.w, y + (h - dt.h) / 2.);
        shadow(c, &dt, tx, ty);
        c.ink(&dt, tx, ty, color);
    }
    let (tx, ty) = (
        x + if strong { 42. + dt.w } else { 33. },
        y + (h - nt.h) / 2.,
    );
    shadow(c, &nt, tx, ty);
    c.ink(&nt, tx, ty, FG);
}
fn info(c: &Canvas, s: &str, y: f32, color: u32, right: bool) {
    if s.is_empty() {
        return;
    }
    let t = c.layout(s, 13., 1, c.w - 20., 25., false);
    let x = if right { c.w - t.w - 20. } else { 0. };
    c.alpha(rect(x, y, t.w + 20., 26.), 7., 0x09121f, 0.9);
    c.ink(&t, x + 10., y + (26. - t.h) / 2., color)
}
fn game(c: &Canvas, m: &Model) {
    use Flag::*;
    let f = m.demo.as_ref().map(|v| &v.0).unwrap_or(&m.feed);
    let o = &m.cfg.extra;
    let step = o.alert_size as f32 + 20.;
    // Reserve a fixed band, even when empty. Activity never pushes a comment out of view.
    let slots = (0..6)
        .filter(|&i| !o.on(Disabled(i)))
        .count()
        .min(((c.h * 0.34) / step).floor() as usize);
    let enabled = [Viewers, Likes, Follows, ChatCount, GiftCount, Peak, Elapsed]
        .iter()
        .filter(|&&k| o.on(k))
        .count();
    let cols = ((c.w - 8.) / 102.).floor() as usize;
    let row_count = enabled.div_ceil(cols.max(1));
    let bar = if o.on(Ticker) {
        28. * row_count as f32 + 2.
    } else {
        0.
    };
    let band = step * slots as f32 + bar + 31.;
    let above = m.bottom ^ o.on(AlertBottom);
    let r = rect(0., if above { band } else { 0. }, c.w, c.h - band);
    let lines = f.frozen.as_ref().unwrap_or(&f.chat);
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (
        f.revision,
        m.demo.is_some(),
        m.bottom,
        m.cfg.game_font,
        m.cfg.game_opacity,
        r.top.to_bits(),
        r.bottom.to_bits(),
        o.font,
        o.weight,
        o.radius,
        o.gap,
    )
        .hash(&mut h);
    c.chat_layer(h.finish(), || {
        bubbles(c, m, r, lines.iter().rev(), m.bottom)
    });
    let mut y = if above { 1. } else { r.bottom + 1. };
    let right = o.on(Right);
    let status = if o.status != 2 && m.demo.is_none() && m.stage == Stage::Idle {
        Some((
            format!(
                "●  {}  ·  {}",
                if m.disconnected {
                    "Koneksi putus"
                } else {
                    "LIVE selesai"
                },
                m.hint()
            ),
            PINK,
        ))
    } else if o.status != 2 && m.demo.is_none() && m.stage == Stage::Retry {
        Some((
            if m.stalled {
                "●  Koneksi macet · menyambung lagi"
            } else {
                "●  Menyambung ulang"
            }
            .into(),
            GOLD,
        ))
    } else if f.frozen.is_some() {
        Some((
            if f.missed > 0 {
                format!("Jeda  ·  {} tersisa  ·  {} terlewat", f.pending(), f.missed)
            } else {
                format!(
                    "Jeda  ·  {} baru  ·  Ctrl + Shift + {} / {}",
                    f.pending(),
                    o.key(4),
                    o.key(1)
                )
            },
            GOLD,
        ))
    } else if m.notice_until.is_some() {
        Some((m.notice.clone(), MINT))
    } else if o.status == 0 {
        Some(("●  LIVE".into(), MINT))
    } else {
        None
    };
    if let Some((text, col)) = status {
        info(c, &text, y, col, right)
    }
    y += 30.;
    if o.on(Ticker) {
        let mut metrics = Vec::new();
        for (k, label, n) in [
            (Viewers, "Nonton", f.viewers),
            (Likes, "Like", f.likes),
            (Follows, "Follow", Some(f.follows)),
            (ChatCount, "Chat", Some(f.stats.chats)),
            (GiftCount, "Gift", Some(f.stats.gifts)),
            (Peak, "Puncak", Some(f.stats.peak)),
        ] {
            if o.on(k) {
                metrics.push(format!("{label} {}", n.map(compact).unwrap_or("–".into())))
            }
        }
        if o.on(Elapsed) {
            metrics.push(f.stats.elapsed())
        }
        let rows = cols.max(1);
        for (i, items) in metrics.chunks(rows).enumerate() {
            info(c, &items.join("  ·  "), y + i as f32 * 28., FG, right)
        }
        y += bar;
    }
    for i in [4, 3, 0, 5, 1, 2]
        .into_iter()
        .filter(|&i| f.alerts[i].is_some() && !o.on(Disabled(i)))
        .take(slots)
    {
        notification(c, o, f.alerts[i].as_ref().unwrap(), i, y);
        y += step;
    }
}
fn compact(n: u64) -> String {
    match n {
        0..1000 => n.to_string(),
        1000..1000000 => format!("{:.1}k", n as f64 / 1000.),
        _ => format!("{:.1}jt", n as f64 / 1000000.),
    }
}
