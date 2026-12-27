<h1 align="center">TikChat Native</h1>

<p align="center">
  Baca chat TikTok LIVE sambil main di satu monitor.<br>
  Chat tetap di depan, klik tetap masuk ke game.
</p>

<p align="center">
  <a href="https://github.com/PopAdams/TikChat-Native/releases/tag/v1.0.0"><img alt="Rilis stabil v1.0.0" src="https://img.shields.io/badge/stable-v1.0.0-60ead6?labelColor=171f33"></a>
  <a href="https://github.com/PopAdams/TikChat-Native/actions/workflows/windows.yml"><img alt="Status tes Windows x64" src="https://github.com/PopAdams/TikChat-Native/actions/workflows/windows.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="Lisensi AGPL-3.0-only" src="https://img.shields.io/badge/lisensi-AGPL--3.0--only-b3bffc?labelColor=171f33"></a>
</p>

<p align="center">
  <a href="https://github.com/PopAdams/TikChat-Native/releases/download/v1.0.0/TikChat-Native-v1.0.0-windows-x64.zip"><img src=".github/unduh.svg" width="254" alt="Unduh TikChat Native untuk Windows x64 (ZIP)"></a><br>
  <sub>Portable · 2,66 MB · <a href="https://github.com/PopAdams/TikChat-Native/releases/download/v1.0.0/TikChat-Native-v1.0.0-windows-x64.zip.sha256">SHA-256</a> · <a href="CHANGELOG.md">Catatan rilis</a></sub>
</p>

![Simulasi Mode Game dengan chat di kiri atas serta gift, follow, join dan like di area terpisah](Pratinjau/Mode-Game.png)

[Mulai bermain](#mulai-bermain) · [Pengaturan OBS](#game-dan-obs) · [Pintasan](#pintasan-mode-game) · [Panduan lengkap](#panduan-lengkap) · [Bantuan](#bantuan)

## Mulai bermain

1. [Unduh ZIP untuk Windows x64](https://github.com/PopAdams/TikChat-Native/releases/download/v1.0.0/TikChat-Native-v1.0.0-windows-x64.zip), ekstrak semua file, lalu jalankan **TikChat Native 1.0.0.exe**. Tidak perlu memasang Rust atau membuka tab browser.
2. Pindahkan panel ke sudut yang tidak menutupi HUD game. Tarik pojok kanan bawah untuk mengatur ukuran. Mode Game mengikuti posisi dan ukuran panel.
3. Atur **Teks game** dan **Latar teks**. Pilih **Coba 10 detik** untuk melihat simulasi sebelum siaran. Panel kembali otomatis.
4. Saat LIVE, tempel @username atau tautan TikTok dan klik **Hubungkan**. Aktifkan **Mode Game** untuk langsung melihat chat di atas game.

> **Catatan Windows** — EXE v1.0.0 belum ditandatangani secara digital. Unduh dari [rilis proyek ini](https://github.com/PopAdams/TikChat-Native/releases/tag/v1.0.0) dan periksa checksum sebelum menjalankannya.

<details>
<summary>Memperbarui dari Beta atau RC 1</summary>

Tutup versi lama sebelum menjalankan Stable. Pengaturan RC 1 tetap terbaca dan pengaturan Beta dimigrasikan jika profil baru belum tersedia. Jika fitur **Mulai bersama Windows** aktif, matikan dari aplikasi lama dan aktifkan kembali di aplikasi baru agar lokasi EXE sesuai.

</details>

<details>
<summary>Periksa integritas ZIP dengan PowerShell</summary>

Unduh juga [file checksum](https://github.com/PopAdams/TikChat-Native/releases/download/v1.0.0/TikChat-Native-v1.0.0-windows-x64.zip.sha256). Jalankan perintah ini di folder tempat kedua file disimpan.

```powershell
$zip = "TikChat-Native-v1.0.0-windows-x64.zip"
$expected = (Get-Content -LiteralPath "$zip.sha256" -Raw).Split(" ")[0]
(Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -eq $expected
```

Hasil `True` berarti isi ZIP sesuai dengan checksum yang diunduh. Jika hasilnya `False`, jangan jalankan EXE. Unduh ulang kedua file dari rilis yang sama.

</details>

## Game dan OBS

| Di mana | Pengaturan yang disarankan |
| --- | --- |
| Game | Pilih **Borderless Fullscreen** atau **Windowed**. Fullscreen eksklusif bisa menutupi overlay. |
| TikChat | Biarkan **Izinkan Display Capture** mati. Aktifkan **Mode hemat** bila perlu. |
| OBS | Pilih **Game Capture** untuk game yang dimainkan. Matikan **Capture third-party overlays**. |

**Sebelum LIVE**, rekam pratinjau 10 detik di OBS dan putar hasilnya. Pastikan chat terlihat di monitor dan tidak muncul di rekaman. Hasilnya bergantung pada Windows, game, dan sumber tangkapan. Suara notifikasi bisa ikut terekam melalui audio desktop.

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

## Panduan lengkap

<p align="center">
  <img src="Pratinjau/Tampilan-Chat.png" width="30%" alt="Mengatur font dan latar teks di TikChat">
  <img src="Pratinjau/Jeda.png" width="30%" alt="Chat yang dijeda dengan antrean satu pesan">
  <img src="Pratinjau/Ringkasan.png" width="30%" alt="Ringkasan setelah LIVE berakhir">
</p>

<details>
<summary><b>Panel, chat dan notifikasi</b></summary>

Seret bilah judul atau pilih tombol sudut di **Pengaturan → Jendela & overlay**. Untuk mengatur angka dengan tepat, klik nilai di samping slider, ketik angkanya dan tekan **Enter**. Membuka aplikasi dua kali akan menampilkan kembali panel yang sudah berjalan. Klik kanan ikon tray untuk keluar.

Mode Game meneruskan klik ke game dan menempati batas jendela yang sama dengan panel. Komentar tetap ada tanpa batas waktu. Komentar baru menggeser komentar lama saat ruang habis. Tiap tab menyimpan 5–40 baris sesuai pengaturan. Gulir di panel untuk membaca riwayat.

- **Tampilan chat** mengatur ukuran, jenis dan ketebalan font, garis tepi, bayangan, warna nama, cap waktu, jarak, sudut, arah urutan, posisi dan latar teks 0–100%. Klik baris pilihan untuk beralih nilai.
- **Notifikasi LIVE** mengatur tampilan tiap jenis, warna dan durasi 1–60 detik, serta posisi, ukuran dan opasitas area notifikasi. Ruang notifikasi tetap terpisah supaya chat tidak bergeser saat event muncul. Jika ruang sempit, gift dan follow didahulukan. Aktivitas juga masuk ke tab Event. Notifikasi sejenis dapat digabung atau diganti oleh yang terbaru.
- Durasi awal join dan like 4 detik, share 5 detik, follow 12 detik, gift 15 detik, gift besar 25 detik. Ambang gift besar 100 diamond per kiriman termasuk jumlah pengulangan jika nilainya tersedia.
- **Sorotan & filter** menandai mention, pertanyaan, kata penting, moderator, Fan Club, VIP dan chat pertama per sesi. Gunakan koma untuk memisahkan akun atau kata. Filter berlaku secara lokal untuk pesan masuk. Penyaringan tautan dan emoji memakai aturan sederhana. Duplikat berturut-turut dari akun yang sama dalam 5 detik dapat digabung saat tidak dijeda. Batas karakter 0 menampilkan teks selengkap ruang yang tersedia.
- **Statistik mini** menyediakan status koneksi, penonton saat ini dan puncaknya, like, follow baru, chat, gift dan durasi. Status awal ditampilkan saat koneksi bermasalah.
- Jika sambungan terputus setelah masuk LIVE, aplikasi mencoba lagi setelah 15, 30 dan 60 detik untuk gangguan sementara. Saat LIVE berakhir di Mode Game, buka panel untuk melihat ringkasan tanpa mengganggu game.

</details>

<details>
<summary><b>Performa, profil dan diagnostik koneksi</b></summary>

Buka **Pengaturan → Aplikasi & performa**. Ketiga pilihan berikut mati secara bawaan.

- **Mode hemat** mengelompokkan event Mode Game sekitar 160 ms per pembaruan, dibanding sekitar 90 ms dalam mode biasa. Ini dapat sedikit menunda pembaruan tampilan. Gambar chat yang tidak berubah digunakan ulang saat notifikasi dan statistik berubah. Saat overlay disembunyikan penerimaan tetap berjalan.
- **Minimalkan ke tray** menyembunyikan panel ketika tombol minimalkan ditekan. Klik ikon TikChat di area notifikasi Windows untuk kembali atau klik kanan untuk keluar.
- **Mulai bersama Windows** mendaftarkan lokasi EXE saat ini untuk akun Windows yang sedang dipakai. Matikan sebelum memindahkan EXE, lalu aktifkan lagi dari lokasi baru bila diperlukan. Opsi ini terpisah dari profil dan tetap sama saat reset.

Simpan profil lewat **Ekspor profil**. File JSON memuat nama akun, filter, lokasi WAV, preset dan preferensi lainnya. Simpan sebagai data pribadi. **Impor profil** mengganti pengaturan dengan file yang dipilih. Tinjau kembali suara, koneksi otomatis dan deteksi preset karena ketiganya dimatikan setelah impor manual. **Reset pengaturan** membutuhkan dua klik dan mengembalikan profil bawaan.

### Diagnostik koneksi

Menu **Diagnostik koneksi** menampilkan durasi, waktu sejak aktivitas terakhir, jumlah percobaan ulang, event terlewat dan chat tersimpan. Angka event terlewat mengacu pada antrean konektor, terpisah dari antrean jeda. Tidak ada aktivitas dari konektor selama 120 detik memicu upaya penyambungan ulang. Status koneksi putus dan siaran selesai dibedakan. Aplikasi menyimpan 2.048 ID komentar terakhir di memori untuk mengurangi duplikasi ketika tersambung kembali.

Opsi **Koneksi otomatis → Terus coba sambungkan** melanjutkan percobaan tiap 60 detik setelah tiga percobaan biasa, selama gangguan bersifat sementara. Berlaku mulai sambungan berikutnya. Akun offline, pembatasan layanan, dan kesalahan akses bisa menghentikan percobaan. Batalkan lewat panel.

</details>

<details>
<summary><b>Preset game, suara, koneksi otomatis dan ringkasan LIVE</b></summary>

Klik **Stop** untuk memutus koneksi. Pada ringkasan, pilih **Lihat chat** untuk membuka riwayat, **Simpan .txt** untuk mengekspor ringkasan atau **×** untuk kembali ke beranda.

**Preset game** menyimpan hingga 16 tata letak termasuk posisi, ukuran, font dan latar teks. Atur tampilan, beri nama, lalu simpan. Klik nama untuk menerapkan. Simpan dengan nama yang sama untuk memperbarui. Pilih file game atau masukkan nama proses seperti `game.exe` untuk deteksi otomatis. Saat diaktifkan, deteksi hanya membaca nama aplikasi di depan setiap dua detik di luar pengaturan. Aplikasi tidak menjalankan file game.

**Suara** menyediakan notifikasi follow, gift, mention dan koneksi putus. Pilih perangkat dan volume aplikasi. Gunakan bunyi bawaan atau pilih WAV PCM 16-bit, mono atau stereo, 8–96 kHz, maksimal 3 detik. Hapus lokasi untuk memakai bunyi bawaan lagi. **Tes suara** tetap bekerja saat sakelar utama mati. Bunyi tidak ditumpuk. Audio desktop OBS bisa ikut merekam bunyi ini.

**Koneksi otomatis** memakai akun utama yang diisi di pengaturan. Opsi **Tunggu LIVE** memeriksa tiap 60 detik sampai siaran tersedia atau dibatalkan. Saat pengecekan status mengalami gangguan sementara, aplikasi mencoba koneksi publik biasa. Suara, deteksi aplikasi, koneksi otomatis, tunggu LIVE dan statistik mini mati secara bawaan.

**Ringkasan** memakai data yang berhasil diterima selama sesi. Like baru adalah selisih angka terakhir dan pertama yang diterima. Chat dan gift mengikuti filter lokal. Peringkat tiga teratas dan label chat pertama melacak hingga 10.000 akun per sesi. Ekspor manual berisi akun siaran, angka sesi dan nama penonton paling aktif tanpa isi chat. Aplikasi tidak otomatis menulis ringkasan ke disk.

</details>

<details>
<summary><b>Data lokal dan layanan pihak ketiga</b></summary>

TikChat Native menyimpan preferensinya sendiri di `%APPDATA%\TikChat Native\settings-v1.json` dengan cadangan `settings-v1.bak`. Saat profil Stable atau RC 1 belum ada, pengaturan Beta dari `settings.json` dibaca tanpa menimpa file tersebut. Log `diagnostics.log` dibatasi 64 KiB dan hanya memuat waktu serta kode kesalahan. Preferensi ini termasuk akun utama, daftar kata dan nama akun, serta lokasi file suara yang kamu isi. Aplikasi tidak menyimpan komentar ke disk. Jika profil Native belum tersedia, aplikasi mencoba membaca pengaturan TikChat Overlay lama. Pengaturan posisi menggunakan area kerja layar utama.

Koneksi hanya membaca LIVE publik menggunakan [tiktok-live-connector-rust 0.2.0](https://docs.rs/crate/tiktok-live-connector-rust/0.2.0). Ini konektor komunitas yang bergantung pada TikTok dan layanan pihak ketiga Euler Stream. Akses atau kuota dapat berubah. Sebagian lookup cadangan dibatasi penyedia. Tidak ada kolom kata sandi, cookie atau token TikTok. Kode ini tidak mengirim komentar, like atau hadiah.

</details>

## Bantuan

- [Laporkan bug](https://github.com/PopAdams/TikChat-Native/issues/new?template=bug.yml) dengan versi TikChat, versi Windows dan langkah untuk mengulanginya.
- [Usulkan fitur](https://github.com/PopAdams/TikChat-Native/issues/new?template=feature.yml) dengan contoh situasi saat bermain atau siaran.

Laporan bersifat publik. Samarkan nama akun dan isi chat. Simpan file profil, cookie, token serta log lengkap untuk diri sendiri.

## Pengembangan di Windows

TikChat menggunakan Rust, Win32, Direct2D dan DirectWrite. [GitHub Actions](https://github.com/PopAdams/TikChat-Native/actions/workflows/windows.yml) menjalankan tes dan memeriksa versi EXE pada setiap push ke `main` dan pull request menuju `main`.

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
