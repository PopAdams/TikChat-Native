const MENU: [(Page, &str, &str, char, u32); 12] = [
    (
        Page::Layout,
        "Jendela & overlay",
        "Posisi, ukuran, transparansi, OBS",
        '\u{e740}',
        MINT,
    ),
    (
        Page::Style,
        "Tampilan chat",
        "Font, warna nama, bayangan, urutan",
        '\u{e8d2}',
        BLUE,
    ),
    (
        Page::Alerts,
        "Notifikasi LIVE",
        "Gift, follow, share, join, like",
        '\u{ea8f}',
        PINK,
    ),
    (
        Page::Filter,
        "Sorotan & filter",
        "Mention, VIP, spam, akun dibisukan",
        '\u{e71c}',
        GOLD,
    ),
    (
        Page::Stats,
        "Statistik mini",
        "Data LIVE dan status koneksi",
        '\u{e9d2}',
        LILAC,
    ),
    (
        Page::Audio,
        "Suara",
        "Perangkat, volume, suara khusus",
        '\u{e767}',
        BLUE,
    ),
    (
        Page::Presets,
        "Preset game",
        "Simpan tampilan untuk tiap game",
        '\u{e7fc}',
        MINT,
    ),
    (
        Page::Connect,
        "Koneksi otomatis",
        "Akun utama dan tunggu LIVE",
        '\u{e71b}',
        GOLD,
    ),
    (
        Page::Desktop,
        "Aplikasi & performa",
        "Mode hemat, tray, cadangan profil",
        '\u{e713}',
        BLUE,
    ),
    (
        Page::Diagnostics,
        "Diagnostik koneksi",
        "Status, sambung ulang, event terlewat",
        '\u{e9d9}',
        MINT,
    ),
    (
        Page::Keys,
        "Pintasan keyboard",
        "Kontrol tanpa keluar dari game",
        '\u{e765}',
        LILAC,
    ),
    (
        Page::About,
        "Tentang TikChat",
        "Versi aplikasi, lisensi dan privasi",
        '\u{e946}',
        DIM,
    ),
];
fn title(p: Page) -> &'static str {
    MENU.iter().find(|e| e.0 == p).map_or("Pengaturan", |e| e.1)
}
impl Ui {
    fn choice(&mut self, c: &Canvas, y: f32, k: Choice, label: &str, value: &str, col: u32) {
        let a = Action::Cycle(k);
        let r = rect(16., y, c.w - 32., 38.);
        c.fill(r, 8., if self.hover == a { BORDER } else { CARD });
        let x = if k == Choice::Output { 82. } else { c.w * 0.48 };
        c.label(rect(27., y, x - 30., 38.), label, 13., 1, FG, false);
        c.label(rect(x, y, c.w - x - 45., 38.), value, 13., 2, col, true);
        c.icon(rect(c.w - 45., y, 24., 38.), '\u{e76c}', 12., DIM);
        self.add(c, r, a);
    }
    fn field(&mut self, c: &Canvas, m: &mut Model, y: f32, k: Field, label: &str, hint: &str) {
        let a = Action::Text(k);
        let active = self.focus == a;
        c.label(rect(20., y, c.w - 40., 22.), label, 13., 1, FG, false);
        let pad = if matches!(k, Field::Wav(_) | Field::Exe) {
            self.btn(
                c,
                rect(c.w - 73., y + 25., 54., 34.),
                Action::Browse(k),
                "Pilih",
                0x23374c,
                BLUE,
            );
            61.
        } else {
            0.
        };
        let r = rect(19., y + 25., c.w - 38. - pad, 34.);
        c.fill(
            r,
            8.,
            if active && self.select_all {
                0x244762
            } else {
                0x0b101b
            },
        );
        c.border(
            r,
            8.,
            if active || self.hover == a {
                MINT
            } else {
                BORDER
            },
        );
        let value = if active {
            &self.buffer
        } else {
            &*m.cfg.extra.field(k)
        };
        let inside = rect(29., y + 25., c.w - 58. - pad, 34.);
        if value.is_empty() {
            c.label(inside, hint, 13., 0, DIM, false)
        }
        if active {
            let t = c.layout(value, 14., 0, 10000., 34., false);
            let left = inside.left.min(inside.right - t.w - 3.);
            c.clip(inside);
            c.ink(&t, left, y + 42. - t.h / 2., FG);
            if !self.select_all {
                c.line(left + t.w, y + 33., left + t.w, y + 51., MINT, 1.)
            }
            c.unclip()
        } else if !value.is_empty() {
            c.label(inside, value, 14., 0, FG, false)
        }
        self.add(c, r, a);
    }
    fn settings(&mut self, c: &Canvas, m: &mut Model) {
        use Flag::*;
        let w = c.w;
        m.settings_scroll = m.settings_scroll.max(0.);
        let start = 65. - m.settings_scroll;
        let mut y = start;
        c.clip(rect(1., 53., w - 2., c.h - 54.));
        macro_rules! toggle {
            ($k:expr,$s:expr,$d:expr) => {{
                self.toggle(c, y, Action::Toggle($k), $s, $d, m.cfg.extra.on($k));
                y += 52.;
            }};
        }
        macro_rules! field {
            ($k:expr,$s:expr,$h:expr) => {{
                self.field(c, m, y, $k, $s, $h);
                y += 69.;
            }};
        }
        macro_rules! heading {
            ($s:expr) => {{
                c.label(rect(20., y, w - 40., 29.), $s, 12., 2, MINT, false);
                y += 32.;
            }};
        }
        match m.page {
            Page::Index => {
                for (p, label, subtitle, glyph, color) in MENU {
                    let r = rect(13., y, w - 26., 52.);
                    let a = Action::Page(p);
                    c.fill(r, 10., if self.hover == a { 0x252e43 } else { CARD });
                    c.alpha(rect(23., y + 9., 34., 34.), 9., color, 0.1);
                    c.icon(rect(23., y + 9., 34., 34.), glyph, 17., color);
                    c.label(rect(68., y + 5., w - 112., 22.), label, 14., 2, FG, false);
                    c.label(
                        rect(68., y + 26., w - 108., 20.),
                        subtitle,
                        12.,
                        0,
                        DIM,
                        false,
                    );
                    c.icon(rect(w - 42., y, 22., 52.), '\u{e76c}', 12., DIM);
                    self.add(c, r, a);
                    y += 58.;
                }
            }
            Page::Layout => {
                self.toggle(
                    c,
                    y,
                    Action::Auto,
                    "Mode Game",
                    "Otomatis saat LIVE",
                    m.cfg.auto_game,
                );
                sample(c, m, rect(20., y + 52., w - 40., 96.));
                self.pair(c, m, y + 159., GameFont, GameAlpha);
                c.line(20., y + 217., w - 20., y + 217., BORDER, 1.);
                c.label(
                    rect(20., y + 224., w - 40., 27.),
                    "Posisi jendela",
                    14.,
                    2,
                    FG,
                    false,
                );
                let cw = (w - 64.) / 4.;
                for (i, arrow) in ["↖", "↗", "↙", "↘"].iter().enumerate() {
                    self.btn(
                        c,
                        rect(20. + i as f32 * (cw + 8.), y + 256., cw, 33.),
                        Action::Corner(i as u8),
                        arrow,
                        CARD,
                        FG,
                    );
                }
                self.pair(c, m, y + 300., Width, Height);
                self.pair(c, m, y + 356., Font, Alpha);
                self.slider(c, m, Limit, 20., y + 412., w - 40.);
                self.toggle(
                    c,
                    y + 475.,
                    Action::Obs,
                    "Izinkan Display Capture",
                    "Izinkan overlay ikut tangkapan layar.",
                    m.cfg.show_in_obs,
                );
                c.label(
                    rect(20., y + 532., w - 40., 22.),
                    "Klik nilai untuk edit, lalu tekan Enter.",
                    12.,
                    0,
                    DIM,
                    false,
                );
                c.label(
                    rect(20., y + 556., w - 40., 22.),
                    concat!("TikChat Native   ·   v", env!("CARGO_PKG_VERSION")),
                    12.,
                    1,
                    MINT,
                    false,
                );

                y += 580.;
            }
            Page::Style => {
                sample(c, m, rect(19., y, w - 38., 101.));
                y += 114.;
                self.pair(c, m, y, GameFont, GameAlpha);
                y += 55.;
                let o = &m.cfg.extra;
                self.choice(c, y, Choice::Font, "Jenis font", FONTS[o.font], MINT);
                y += 44.;
                self.choice(
                    c,
                    y,
                    Choice::Weight,
                    "Ketebalan",
                    ["Normal", "Semitebal", "Tebal"][o.weight],
                    MINT,
                );
                y += 44.;
                self.choice(
                    c,
                    y,
                    Choice::Name,
                    "Warna nama",
                    ["Per nama", "Putih", "Kustom"][o.name],
                    name_color(o, "T"),
                );
                y += 44.;
                if o.name == 2 {
                    field!(Field::CustomColor, "Warna kustom · 6 digit HEX", "61EFD5");
                }
                self.pair(c, m, y, Gap, Radius);
                y += 56.;
                toggle!(Shadow, "Bayangan teks", "Bantu baca di latar terang");
                toggle!(Outline, "Garis tepi teks", "Tambahkan kontur hitam");
                toggle!(Stamp, "Waktu pesan", "Jam dan menit di depan nama");
                toggle!(Right, "Rata kanan", "Tempelkan balon di sisi kanan");
                toggle!(Top, "Terbaru di atas", "Matikan untuk terbaru di bawah");
            }
            Page::Alerts => {
                self.pair(c, m, y, AlertSize, AlertOpacity);
                y += 57.;
                toggle!(
                    AlertBottom,
                    "Balik posisi notifikasi",
                    "Tukar sisi area chat dan notifikasi"
                );
                for i in [3, 4, 0, 5, 1, 2] {
                    c.line(20., y, w - 20., y, BORDER, 1.);
                    y += 8.;
                    let o = &m.cfg.extra;
                    self.toggle(
                        c,
                        y,
                        Action::Toggle(Disabled(i)),
                        ALERTS[i],
                        if i == 4 {
                            "Mulai 100 diamond per kiriman"
                        } else {
                            "Tampilkan di Mode Game"
                        },
                        !o.on(Disabled(i)),
                    );
                    y += 48.;
                    if !o.on(Disabled(i)) {
                        let index = o.colors[i];
                        self.choice(
                            c,
                            y,
                            Choice::Color(i),
                            "Warna",
                            crate::options::COLORS[index],
                            PALETTE[index],
                        );
                        y += 44.;
                        self.slider(c, m, Seconds(i), 20., y, w - 40.);
                        y += 56.;
                    }
                }
            }
            Page::Filter => {
                heading!("SOROTAN CHAT");
                toggle!(Mention, "Mention", "Saat @username kamu disebut");
                toggle!(Question, "Pertanyaan", "Tandai chat dengan tanda tanya");
                toggle!(Moderator, "Moderator", "Tampilkan label MOD");
                toggle!(Fan, "Fan Club", "Tandai anggota Fan Club");
                toggle!(New, "Penonton baru", "Chat pertama selama sesi ini");
                field!(Field::Vip, "VIP · pisahkan dengan koma", "@raka, @naya");
                field!(Field::Words, "Kata penting", "mabar, suara, mic");
                heading!("FILTER LOKAL");
                toggle!(Collapse, "Gabung duplikat", "Pesan sama dalam 5 detik");
                toggle!(Links, "Sembunyikan tautan", "Filter alamat web umum");
                toggle!(
                    Emoji,
                    "Saring spam emoji",
                    "8 emoji atau lebih dalam satu chat"
                );
                field!(
                    Field::Blocked,
                    "Sembunyikan kata atau frasa",
                    "promosi, jual akun"
                );
                field!(Field::Muted, "Bisukan akun di sini", "@username, @akunlain");
                self.slider(c, m, Cap, 20., y, w - 40.);
                y += 52.;
            }
            Page::Stats => {
                self.choice(
                    c,
                    y,
                    Choice::Status,
                    "Status LIVE",
                    ["Selalu", "Saat kendala", "Mati"][m.cfg.extra.status],
                    MINT,
                );
                y += 50.;
                toggle!(
                    Ticker,
                    "Statistik mini",
                    &format!("{} saat main", m.cfg.extra.chord(3))
                );
                heading!("DATA YANG TAMPIL");
                for (k, label, d) in [
                    (Viewers, "Penonton", "Jumlah saat ini"),
                    (Likes, "Like", "Total selama LIVE"),
                    (Follows, "Follow", "Sejak terhubung"),
                    (Elapsed, "Durasi", "Waktu sejak tersambung"),
                    (ChatCount, "Chat", "Jumlah pesan masuk"),
                    (GiftCount, "Gift", "Jumlah hadiah diterima"),
                    (Peak, "Puncak penonton", "Jumlah penonton tertinggi"),
                ] {
                    toggle!(k, label, d);
                }
            }
            Page::Audio => {
                toggle!(Sound, "Suara notifikasi", "Matikan untuk bermain senyap");
                let device = &m.cfg.extra.output;
                self.choice(
                    c,
                    y,
                    Choice::Output,
                    "Output",
                    if device.is_empty() {
                        "Default Windows"
                    } else {
                        device
                    },
                    MINT,
                );
                y += 47.;
                self.slider(c, m, Volume, 20., y, w - 40.);
                y += 56.;
                heading!("WAV OPSIONAL · PCM 16 BIT · MAKS. 3 DTK");
                for (i, label) in CUES.iter().enumerate() {
                    toggle!(Cue(i), label, "Putar saat suara aktif");
                    field!(
                        Field::Wav(i),
                        "File WAV · pilih atau tempel lokasi",
                        "Kosong untuk suara bawaan"
                    );
                    self.btn(
                        c,
                        rect(19., y, w - 38., 32.),
                        Action::TestSound(i),
                        "Tes suara",
                        0x193b3d,
                        MINT,
                    );
                    y += 47.;
                }
            }
            Page::Presets => {
                toggle!(
                    AutoPreset,
                    "Deteksi game",
                    "Cek aplikasi aktif tiap 2 detik"
                );
                field!(Field::Preset, "Nama preset", "Misalnya FPS");
                field!(Field::Exe, "Nama proses game · opsional", "Contoh game.exe");
                self.btn(
                    c,
                    rect(19., y, w - 38., 38.),
                    Action::SavePreset,
                    if m.cfg
                        .extra
                        .presets
                        .iter()
                        .any(|p| p.name.eq_ignore_ascii_case(&m.cfg.extra.preset))
                    {
                        "Perbarui preset"
                    } else {
                        "Simpan tampilan sekarang"
                    },
                    MINT,
                    BG,
                );
                y += 49.;
                heading!("PRESET TERSIMPAN");
                if m.cfg.extra.presets.is_empty() {
                    c.label(
                        rect(20., y, w - 40., 26.),
                        "Belum ada preset. Atur posisi lalu simpan.",
                        13.,
                        0,
                        DIM,
                        false,
                    );
                    y += 30.;
                }
                for (i, p) in m.cfg.extra.presets.iter().enumerate() {
                    let r = rect(17., y, w - 89., 54.);
                    let a = Action::LoadPreset(i);
                    c.fill(r, 8., if self.hover == a { BORDER } else { CARD });
                    c.label(rect(28., y + 5., w - 106., 22.), &p.name, 14., 2, FG, false);
                    c.label(
                        rect(28., y + 26., w - 106., 21.),
                        &format!(
                            "{} × {}  ·  {} px  ·  {}%",
                            p.width, p.height, p.size, p.opacity
                        ),
                        12.,
                        0,
                        DIM,
                        false,
                    );
                    self.add(c, r, a);
                    let del = Action::DeletePreset(i);
                    if m.delete == Some(i) {
                        self.btn(
                            c,
                            rect(w - 68., y + 8., 57., 36.),
                            del,
                            "Yakin?",
                            0x432236,
                            PINK,
                        )
                    } else {
                        self.icon_btn(c, rect(w - 60., y + 7., 40., 40.), del, '\u{e74d}')
                    }
                    y += 61.;
                }
            }
            Page::Connect => {
                field!(
                    Field::Account,
                    "Akun utama TikTok",
                    "@username atau tautan LIVE"
                );
                toggle!(
                    AutoConnect,
                    "Hubungkan saat dibuka",
                    "Gunakan akun utama otomatis"
                );
                toggle!(Wait, "Tunggu LIVE", "Cek tiap 60 detik hingga mulai");
                toggle!(
                    PersistentRetry,
                    "Terus coba sambungkan",
                    "Gangguan sementara · sesi berikutnya"
                );
                self.toggle(
                    c,
                    y,
                    Action::Auto,
                    "Mode Game",
                    "Otomatis saat LIVE",
                    m.cfg.auto_game,
                );
                y += 60.;
                heading!("KONEKSI PUBLIK");
                for s in [
                    "Tanpa login atau cookie TikTok.",
                    "Batalkan kapan saja dari halaman utama.",
                ] {
                    c.label(rect(20., y, w - 40., 23.), s, 13., 0, DIM, false);
                    y += 24.;
                }
            }
            Page::Desktop => {
                heading!("SAAT DIPAKAI");
                toggle!(Eco, "Mode hemat", "Kurangi pembaruan saat LIVE ramai");
                toggle!(
                    MinTray,
                    "Minimalkan ke tray",
                    "Klik ikon TikChat untuk membuka"
                );
                self.toggle(
                    c,
                    y,
                    Action::Startup,
                    "Mulai bersama Windows",
                    "Jalankan saat masuk ke akun ini",
                    m.startup,
                );
                y += 53.;
                heading!("PROFIL PENGATURAN");
                for (action, label, detail) in [
                    (
                        Action::ExportProfile,
                        "Ekspor profil",
                        "Simpan pengaturan dan preset ke JSON",
                    ),
                    (
                        Action::ImportProfile,
                        "Impor profil",
                        "Ganti pengaturan dari file JSON",
                    ),
                    (
                        Action::Reset,
                        if m.confirm_reset {
                            "Klik lagi untuk reset"
                        } else {
                            "Reset pengaturan"
                        },
                        "Kembalikan tampilan dan preset bawaan",
                    ),
                ] {
                    let r = rect(16., y, w - 32., 53.);
                    c.fill(r, 9., if self.hover == action { BORDER } else { CARD });
                    c.label(
                        rect(29., y + 4., w - 73., 24.),
                        label,
                        14.,
                        2,
                        if action == Action::Reset { PINK } else { FG },
                        false,
                    );
                    c.label(rect(29., y + 25., w - 65., 23.), detail, 12., 0, DIM, false);
                    c.icon(rect(w - 47., y, 26., 53.), '\u{e76c}', 12., DIM);
                    self.add(c, r, action);
                    y += 60.;
                }
                for s in [
                    "Profil memuat akun dan kata filter.",
                    "Opsi mulai bersama Windows tetap terpisah.",
                ] {
                    c.label(rect(19., y, w - 38., 22.), s, 12., 0, DIM, false);
                    y += 23.;
                }
            }
            Page::Diagnostics => {
                let (state, color) = match m.stage {
                    Stage::Live => ("LIVE terhubung", MINT),
                    Stage::Retry => ("Menyambung ulang", GOLD),
                    Stage::Connecting => ("Menghubungkan…", BLUE),
                    Stage::Idle if m.disconnected => ("Koneksi terputus", PINK),
                    Stage::Idle if m.feed.stats.end.is_some() => ("Sesi selesai", DIM),
                    _ => ("Belum terhubung", DIM),
                };
                c.fill(rect(16., y, w - 32., 76.), 12., CARD);
                c.fill(rect(31., y + 22., 9., 9.), 4.5, color);
                c.label(
                    rect(49., y + 10., w - 80., 32.),
                    state,
                    17.,
                    2,
                    color,
                    false,
                );
                let label = if !m.status.is_empty() {
                    m.status.clone()
                } else if !m.user.is_empty() {
                    format!("@{}", m.user)
                } else {
                    "TikTok LIVE publik".into()
                };
                c.label(rect(31., y + 40., w - 58., 25.), &label, 13., 0, DIM, false);
                y += 91.;
                heading!("SESI INI");
                for (label, v) in [
                    ("Durasi", m.feed.stats.elapsed()),
                    (
                        "Data terakhir",
                        m.last_activity.map_or("—".into(), |t| {
                            format!("{} dtk lalu", t.elapsed().as_secs())
                        }),
                    ),
                    ("Percobaan ulang", m.retries.to_string()),
                    ("Event terlewat", m.skipped.to_string()),
                    ("Chat diterima", m.feed.stats.chats.to_string()),
                    (
                        "Riwayat chat",
                        format!("{} / {}", m.feed.chat.len(), m.cfg.message_limit),
                    ),
                    (
                        "Mode hemat",
                        if m.cfg.extra.on(Eco) { "Aktif" } else { "Mati" }.into(),
                    ),
                ] {
                    c.label(rect(20., y, w - 144., 37.), label, 14., 1, FG, false);
                    c.label(rect(w - 127., y, 108., 37.), &v, 14., 2, MINT, true);
                    c.line(20., y + 37., w - 20., y + 37., BORDER, 1.);
                    y += 38.;
                }
                y += 15.;
                self.btn(
                    c,
                    rect(19., y, w - 38., 38.),
                    Action::Page(Page::Connect),
                    "Pengaturan koneksi",
                    CARD,
                    MINT,
                );
                y += 50.;
                for s in [
                    "Log lokal hanya memuat waktu dan kode",
                    "kesalahan. Isi chat tidak dicatat.",
                ] {
                    c.label(rect(20., y, w - 40., 21.), s, 12., 0, DIM, false);
                    y += 21.;
                }
            }
            Page::Keys => {
                heading!("TAHAN CTRL + SHIFT SAAT BERMAIN");
                for (i, label) in [
                    (0, "Ganti mode"),
                    (1, "Jeda atau lanjutkan chat"),
                    (4, "Baca satu pesan"),
                    (2, "Sembunyikan overlay"),
                    (3, "Statistik mini"),
                ] {
                    let active = m.recording == Some(i);
                    let key = if active {
                        "…".into()
                    } else {
                        m.cfg.extra.key(i)
                    };
                    self.btn(
                        c,
                        rect(19., y, 63., 34.),
                        Action::Bind(i),
                        &key,
                        if active { MINT } else { 0x193b3d },
                        if active { BG } else { MINT },
                    );
                    c.label(rect(95., y, w - 110., 34.), label, 14., 1, FG, false);
                    y += 46.;
                }
                let info = if m.recording.is_some() {
                    "Tekan tombol baru atau Esc untuk batal."
                } else {
                    "Klik tombol berwarna untuk mengubahnya."
                };
                for s in [
                    info,
                    "Pilih huruf, angka, F1–F11, Home, End,",
                    "PgUp atau PgDn. Ctrl + Shift tetap dipakai.",
                    "Jika bentrok, gunakan ikon di tray.",
                ] {
                    c.label(rect(20., y, w - 40., 23.), s, 12., 0, DIM, false);
                    y += 23.;
                }
                y += 10.;
                self.btn(
                    c,
                    rect(19., y, w - 38., 36.),
                    Action::DefaultKeys,
                    "Pulihkan pintasan bawaan",
                    CARD,
                    FG,
                );
                y += 44.;
            }
            Page::About => {
                c.alpha(rect(16., y, w - 32., 103.), 12., MINT, 0.07);
                c.label(
                    rect(18., y + 12., w - 36., 44.),
                    "TikChat Native",
                    25.,
                    2,
                    FG,
                    true,
                );
                c.label(
                    rect(18., y + 54., w - 36., 26.),
                    concat!(
                        "v",
                        env!("CARGO_PKG_VERSION"),
                        " Stable    /    Windows x64"
                    ),
                    14.,
                    1,
                    MINT,
                    true,
                );
                y += 120.;
                heading!("TENTANG APLIKASI");
                for s in [
                    "Overlay chat TikTok LIVE untuk satu layar.",
                    "Rust  ·  Direct2D  ·  DirectWrite",
                    "Konektor komunitas TikTok LIVE 0.2.0",
                    "Lisensi aplikasi AGPL-3.0-only",
                ] {
                    c.label(rect(20., y, w - 40., 25.), s, 13., 0, FG, false);
                    y += 26.;
                }
                y += 12.;
                heading!("DATA & PRIVASI");
                for s in [
                    "Koneksi publik melalui TikTok dan layanan",
                    "Euler Stream. Tidak perlu login TikTok.",
                    "Preferensi tersimpan di komputer ini.",
                    "Ekspor sesi berisi statistik dan nama",
                    "penonton teraktif tanpa isi chat.",
                ] {
                    c.label(rect(20., y, w - 40., 22.), s, 13., 0, DIM, false);
                    y += 22.;
                }
            }
        }
        c.unclip();
        self.max_settings = (y - start + 78. - c.h).max(0.);
        if self.max_settings > 0. {
            let length = c.h - 68.;
            let h = (length * length / (length + self.max_settings)).max(24.);
            c.fill(
                rect(
                    w - 7.,
                    58. + (length - h) * (m.settings_scroll / self.max_settings).min(1.),
                    3.,
                    h,
                ),
                1.5,
                0x52617c,
            );
        }
    }
    fn summary(&mut self, c: &Canvas, m: &Model) {
        let w = c.w;
        let f = &m.feed;
        c.label(
            rect(18., 0., w - 66., 52.),
            "Ringkasan LIVE",
            18.,
            2,
            FG,
            false,
        );
        self.icon_btn(c, rect(w - 45., 9., 34., 34.), Action::Home, '\u{e711}');
        c.label(
            rect(19., 53., w - 38., 30.),
            &format!("@{}   ·   {}", m.user, m.status),
            13.,
            1,
            DIM,
            false,
        );
        let small = c.h < 480.;
        let step = if small { 48. } else { 65. };
        let width = (w - 45.) / 2.;
        for (i, (s, n)) in f.summary_values().iter().enumerate() {
            let x = 18. + (i % 2) as f32 * (width + 9.);
            let y = 85. + (i / 2) as f32 * step;
            c.fill(rect(x, y, width, step - 5.), 8., CARD);
            c.label(
                rect(x + 10., y + 2., width - 18., 18.),
                s,
                12.,
                0,
                DIM,
                false,
            );
            c.label(
                rect(x + 10., y + 17., width - 18., step - 22.),
                n,
                17.,
                2,
                PALETTE[i],
                false,
            );
        }
        let mut y = 87. + 3. * step;
        c.label(
            rect(19., y, w - 38., 23.),
            "PALING AKTIF",
            11.,
            2,
            MINT,
            false,
        );
        y += 24.;
        for (i, (name, count)) in f.stats.top().into_iter().enumerate() {
            c.label(
                rect(19., y, w - 110., 22.),
                &format!("{}.   {name}", i + 1),
                13.,
                1,
                FG,
                false,
            );
            c.label(
                rect(w - 90., y, 76., 22.),
                &format!("{count} chat"),
                13.,
                1,
                DIM,
                true,
            );
            y += if small { 22. } else { 32. };
        }
        self.btn(
            c,
            rect(17., c.h - 51., width, 36.),
            Action::Summary,
            "Lihat chat",
            CARD,
            FG,
        );
        self.btn(
            c,
            rect(w - width - 17., c.h - 51., width, 36.),
            Action::Export,
            "Simpan .txt",
            MINT,
            BG,
        );
    }
}
