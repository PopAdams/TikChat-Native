# TikChat Native

Baca chat TikTok LIVE di atas game tanpa membuka tab browser. TikChat berjalan sebagai satu jendela Windows yang tetap di depan dan meneruskan klik ke game. Dibuat dengan Rust, Win32, Direct2D dan DirectWrite untuk streamer yang memakai satu monitor.

**v1.0.0 Stable** · Windows x64 · [Catatan rilis](CHANGELOG.md) · [Panduan pintasan](#pintasan-mode-game) · [Lisensi AGPL-3.0-only](LICENSE)

![Contoh Mode Game dengan data simulasi](Pratinjau/Mode-Game.png)

## Unduh dan jalankan

1. Buka **Releases** di halaman repo, lalu pilih **v1.0.0**.
2. Di bagian **Assets**, unduh `TikChat-Native-v1.0.0-windows-x64.zip`. Ekstrak ZIP ke folder pilihan.
3. Tutup TikChat versi lama, lalu jalankan **TikChat Native 1.0.0.exe**. Tidak perlu memasang Rust untuk menjalankan versi portable.

Jika pindah dari RC 1, preferensi lama tetap terbaca. Jika fitur **Mulai bersama Windows** aktif, matikan dari aplikasi lama dan aktifkan kembali di aplikasi baru agar lokasi EXE sesuai.

<details>
<summary>Periksa integritas ZIP dengan PowerShell</summary>

Unduh juga file `.sha256` dari rilis yang sama. Jalankan perintah ini di folder tempat kedua file disimpan.

```powershell
$zip = "TikChat-Native-v1.0.0-windows-x64.zip"
$expected = (Get-Content -LiteralPath "$zip.sha256" -Raw).Split(" ")[0]
(Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -eq $expected
```

Hasil `True` berarti isi ZIP sesuai dengan checksum yang diunduh.

</details>

## Mulai

1. Sesuaikan ukuran panel sebelum masuk ke game. Membuka aplikasi dua kali akan menampilkan kembali panel yang sudah berjalan.
2. Seret bilah judul untuk memindahkan panel atau gunakan tombol sudut di **Pengaturan → Jendela & overlay**. Tarik ujung kanan bawah untuk mengubah ukuran. Klik angka di samping slider, ketik nilainya, lalu tekan **Enter**.
3. Pilih **Coba 10 detik** untuk melihat contoh chat di atas game. Panel kembali otomatis.
4. Saat akun sedang LIVE, ketik atau tempel username, @username, atau link TikTok lengkap dengan **Ctrl + V**, lalu tekan **Hubungkan**. Mode Game aktif otomatis jika sakelarnya menyala.
5. **Ctrl + Shift + F8** berganti antara panel dan Mode Game selama tersambung. Klik ikon tray untuk membuka panel jika pintasan dipakai aplikasi lain. Klik kanan ikon untuk keluar.
6. Klik **Stop** untuk memutus koneksi. Ringkasan ditampilkan setelah sesi berakhir. Pilih **Lihat chat** untuk melihat riwayat, **Simpan .txt** untuk memilih tujuan ekspor, atau **×** untuk kembali ke beranda.

Pilih **Borderless Fullscreen** atau **Windowed**. Fullscreen eksklusif dapat menutupi jendela desktop. Untuk OBS gunakan Game Capture yang diarahkan ke game, matikan Capture third-party overlays dan biarkan Izinkan Display Capture mati. Verifikasi dengan rekaman singkat sebelum siaran. Izin tangkapan bergantung pada versi Windows, game, dan cara capture.

## Pintasan Mode Game

Tahan **Ctrl + Shift** lalu tekan satu tombol berikut.

| Tombol | Fungsi |
| --- | --- |
| F8 | Ganti mode saat terhubung atau keluar dari pratinjau |
| F9 | Jeda tampilan chat atau kembali ke komentar terbaru |
| Page Down | Baca satu pesan berikutnya saat dijeda |
| F10 | Sembunyikan seluruh overlay atau tampilkan lagi. Koneksi tetap aktif |
| F11 | Tampilkan atau sembunyikan statistik mini |

Jeda membekukan komentar di layar dan membuka antrean terpisah sampai 200 pesan. Notifikasi tetap berjalan. Setelah 260 komentar baru, misalnya, 200 pesan terakhir bisa dibaca satu per satu dan indikator menunjukkan 60 terlewat. Melanjutkan chat langsung kembali ke pesan terbaru dan mengosongkan antrean jeda. Penghapusan dari TikTok juga berlaku pada antrean ini.

Untuk mengganti pintasan, buka **Pengaturan → Pintasan keyboard** dan klik tombol berwarna. Pilih huruf, angka, F1–F11, Home, End, Page Up atau Page Down. Ctrl + Shift tetap digunakan. Tekan Esc untuk batal. Ikon tray bisa membuka panel jika terjadi benturan pintasan.

## Chat dan notifikasi

Mode Game meneruskan klik ke game dan menempati batas jendela yang sama dengan panel. Komentar tetap ada tanpa batas waktu. Komentar baru menggeser komentar lama saat ruang habis. Tiap tab menyimpan 5–40 baris sesuai pengaturan. Gulir di panel untuk membaca riwayat.

- **Tampilan chat** mengatur ukuran, jenis dan ketebalan font, garis tepi, bayangan, warna nama, cap waktu, jarak, sudut, arah urutan, posisi dan latar teks 0–100%. Klik baris pilihan untuk beralih nilai.
- **Notifikasi LIVE** mengatur tampilan tiap jenis, warna dan durasi 1–60 detik, serta posisi, ukuran dan opasitas area notifikasi. Ruang notifikasi tetap terpisah supaya chat tidak bergeser saat event muncul. Jika ruang sempit, gift dan follow didahulukan. Aktivitas juga masuk ke tab Event. Notifikasi sejenis dapat digabung atau diganti oleh yang terbaru.
- Durasi awal join dan like 4 detik, share 5 detik, follow 12 detik, gift 15 detik, gift besar 25 detik. Ambang gift besar 100 diamond per kiriman termasuk jumlah pengulangan jika nilainya tersedia.
- **Sorotan & filter** menandai mention, pertanyaan, kata penting, moderator, Fan Club, VIP dan chat pertama per sesi. Gunakan koma untuk memisahkan akun atau kata. Filter berlaku secara lokal untuk pesan masuk. Penyaringan tautan dan emoji memakai aturan sederhana. Duplikat berturut-turut dari akun yang sama dalam 5 detik dapat digabung saat tidak dijeda. Batas karakter 0 menampilkan teks selengkap ruang yang tersedia.
- **Statistik mini** menyediakan status koneksi, penonton saat ini dan puncaknya, like, follow baru, chat, gift dan durasi. Status awal ditampilkan saat koneksi bermasalah.
- Jika sambungan terputus setelah masuk LIVE, aplikasi mencoba lagi setelah 15, 30 dan 60 detik untuk gangguan sementara. Saat LIVE berakhir di Mode Game, buka panel untuk melihat ringkasan tanpa mengganggu game.

## Aplikasi dan performa

Buka **Pengaturan → Aplikasi & performa**. Ketiga pilihan berikut mati secara bawaan.

- **Mode hemat** mengelompokkan event Mode Game sekitar 160 ms per pembaruan, dibanding sekitar 90 ms dalam mode biasa. Ini dapat sedikit menunda pembaruan tampilan. Gambar chat yang tidak berubah digunakan ulang saat notifikasi dan statistik berubah. Saat overlay disembunyikan penerimaan tetap berjalan.
- **Minimalkan ke tray** menyembunyikan panel ketika tombol minimalkan ditekan. Klik ikon TikChat di area notifikasi Windows untuk kembali atau klik kanan untuk keluar.
- **Mulai bersama Windows** mendaftarkan lokasi EXE saat ini untuk akun Windows yang sedang dipakai. Matikan sebelum memindahkan EXE, lalu aktifkan lagi dari lokasi baru bila diperlukan. Opsi ini terpisah dari profil dan tetap sama saat reset.

Simpan profil lewat **Ekspor profil**. File JSON memuat nama akun, filter, lokasi WAV, preset dan preferensi lainnya. Simpan sebagai data pribadi. **Impor profil** mengganti pengaturan dengan file yang dipilih. Tinjau kembali suara, koneksi otomatis dan deteksi preset karena ketiganya dimatikan setelah impor manual. **Reset pengaturan** membutuhkan dua klik dan mengembalikan profil bawaan.

### Diagnostik koneksi

Menu **Diagnostik koneksi** menampilkan durasi, waktu sejak aktivitas terakhir, jumlah percobaan ulang, event terlewat dan chat tersimpan. Angka event terlewat mengacu pada antrean konektor, terpisah dari antrean jeda. Tidak ada aktivitas dari konektor selama 120 detik memicu upaya penyambungan ulang. Status koneksi putus dan siaran selesai dibedakan. Aplikasi menyimpan 2.048 ID komentar terakhir di memori untuk mengurangi duplikasi ketika tersambung kembali.

Opsi **Koneksi otomatis → Terus coba sambungkan** melanjutkan percobaan tiap 60 detik setelah tiga percobaan biasa, selama gangguan bersifat sementara. Berlaku mulai sambungan berikutnya. Akun offline, pembatasan layanan, dan kesalahan akses bisa menghentikan percobaan. Batalkan lewat panel.

## Fitur opsional

**Preset game** menyimpan hingga 16 tata letak termasuk posisi, ukuran, font dan latar teks. Atur tampilan, beri nama, lalu simpan. Klik nama untuk menerapkan. Simpan dengan nama yang sama untuk memperbarui. Pilih file game atau masukkan nama proses seperti `game.exe` untuk deteksi otomatis. Saat diaktifkan, deteksi hanya membaca nama aplikasi di depan setiap dua detik di luar pengaturan. Aplikasi tidak menjalankan file game.

**Suara** menyediakan notifikasi follow, gift, mention dan koneksi putus. Pilih perangkat dan volume aplikasi. Gunakan bunyi bawaan atau pilih WAV PCM 16-bit, mono atau stereo, 8–96 kHz, maksimal 3 detik. Hapus lokasi untuk memakai bunyi bawaan lagi. **Tes suara** tetap bekerja saat sakelar utama mati. Bunyi tidak ditumpuk. Audio desktop OBS bisa ikut merekam bunyi ini.

**Koneksi otomatis** memakai akun utama yang diisi di pengaturan. Opsi **Tunggu LIVE** memeriksa tiap 60 detik sampai siaran tersedia atau dibatalkan. Saat pengecekan status mengalami gangguan sementara, aplikasi mencoba koneksi publik biasa. Suara, deteksi aplikasi, koneksi otomatis, tunggu LIVE dan statistik mini mati secara bawaan.

**Ringkasan** memakai data yang berhasil diterima selama sesi. Like baru adalah selisih angka terakhir dan pertama yang diterima. Chat dan gift mengikuti filter lokal. Peringkat tiga teratas dan label chat pertama melacak hingga 10.000 akun per sesi. Ekspor manual berisi akun siaran, angka sesi dan nama penonton paling aktif tanpa isi chat. Aplikasi tidak otomatis menulis ringkasan ke disk.

## Data dan koneksi

TikChat Native menyimpan preferensinya sendiri di `%APPDATA%\TikChat Native\settings-v1.json` dengan cadangan `settings-v1.bak`. Saat profil Stable atau RC 1 belum ada, pengaturan Beta dari `settings.json` dibaca tanpa menimpa file tersebut. Log `diagnostics.log` dibatasi 64 KiB dan hanya memuat waktu serta kode kesalahan. Preferensi ini termasuk akun utama, daftar kata dan nama akun, serta lokasi file suara yang kamu isi. Aplikasi tidak menyimpan komentar ke disk. Jika profil Native belum tersedia, aplikasi mencoba membaca pengaturan TikChat Overlay lama. Pengaturan posisi menggunakan area kerja layar utama.

Koneksi hanya membaca LIVE publik menggunakan [tiktok-live-connector-rust 0.2.0](https://docs.rs/crate/tiktok-live-connector-rust/0.2.0). Ini konektor komunitas yang bergantung pada TikTok dan layanan pihak ketiga Euler Stream. Akses atau kuota dapat berubah. Sebagian lookup cadangan dibatasi penyedia. Tidak ada kolom kata sandi, cookie atau token TikTok. Kode ini tidak mengirim komentar, like atau hadiah.

## Pengembangan di Windows

Jalankan `.\build.ps1 -Test` di PowerShell untuk menjalankan tes dan menghasilkan EXE portable. Script memilih toolchain lokal di `.tools` jika tersedia. Untuk komputer lain siapkan Rust 1.100 atau lebih baru dengan MSVC dan Windows SDK atau toolchain GNU dengan MinGW-w64 dan windres. Cargo mengunduh dependensi yang dikunci di Cargo.lock. Folder .tools dan target tidak dibutuhkan untuk memakai EXE.

```powershell
cargo test --locked --release
cargo build --locked --release
```

Tes default menggunakan data simulasi dan jendela uji Win32. Untuk uji opsional konektor tanpa mencetak isi chat, gunakan `cargo run --release --example check_live -- USERNAME` pada akun publik yang sedang LIVE. Untuk uji aplikasi selama satu menit, set variabel lingkungan `TIKCHAT_TEST_LIVE` ke username publik saat menjalankan tes native.

Untuk tes tambahan gunakan `cargo test --release --locked --bin tikchat-native benchmark_game -- --ignored --nocapture`. Set `TIKCHAT_SWITCH_TEST=1` untuk 500 pergantian mode di jendela uji. Uji publik memakai `TIKCHAT_TEST_LIVE` dan `TIKCHAT_SECONDS` antara 1 dan 14.400 detik. Tes koneksi ini khusus pemantauan, terpisah dari penggunaan game dan OBS.

Untuk membuat paket rilis lokal, jalankan `.\build.ps1 -Test -Package`. Hasil ZIP dan checksum SHA-256 berada di folder `dist`.

## Lisensi

Manifest aplikasi mencantumkan [AGPL-3.0-only](LICENSE). Bagian *Additional Permissions & Exceptions* dan *Project and Third-Party Notices* di akhir file tersebut berasal dari paket `tiktok-live-connector-rust` 0.2.0. ZIP rilis juga menyertakan `THIRD-PARTY-NOTICES.txt` untuk dependensi Rust. TikChat Native merupakan proyek komunitas independen dan tidak berafiliasi dengan TikTok. EXE v1.0.0 belum memiliki tanda tangan digital Windows.
