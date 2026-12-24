# Backlog performa: 100 perbaikan berisiko nol sampai rendah

[English](perf-backlog.md) | [Bahasa Indonesia](perf-backlog.id.md)

> **In short.** Where a run's time goes, measured with `MINIESTRO_DEBUG=1` traces, and 100 ranked
> improvements with their expected gain, risk, and the test that proves each one. Engineering
> notes with the numbers they cite.
>
> **Ringkasnya.** Ke mana waktu satu run pergi, diukur lewat trace `MINIESTRO_DEBUG=1`, plus 100
> perbaikan berurutan beserta perkiraan keuntungan, risiko, dan test yang membuktikannya.
> Catatan teknis dengan angka yang dirujuknya.

Diurutkan menurut perkiraan keuntungan. Cakupan: enam scenario device benchmark (peluncuran
app, navigasi, scroll ke elemen, input teks, assertion burst, tap berulang).

## Ke mana waktu pergi sekarang

Diukur 2026-11-02 di `emulator-5554` (API 36, host GPU), build Windows native, setelah reset
device milik benchmark sendiri (agent dimatikan, data Settings dibersihkan, animasi menyala
lagi), dengan trace `MINIESTRO_DEBUG=1`:

| Scenario | Wall | Rinciannya |
|---|---|---|
| Peluncuran app | 1.5 s | ~0.54 s start proses, start dan teardown agent; `am start -W` 0.5–0.6 s; baca screen pertama setelah launch 0.2–0.26 s |
| Navigasi | 5.4 s | 6 settle setelah tap/back, masing-masing 0.44–0.77 s |
| Input teks | 3.9 s | ketik 16 karakter 0.33 s (~20 ms per tombol); hapus 20 karakter 0.46 s (~23 ms per tombol); hideKeyboard 0.2 s |
| Tap berulang | ~5 s | 10 settle dari 0.34–0.43 s |
| Scroll ke elemen | ~2.6 s | satu drag + settle per layar penuh; settle tap/back |
| Assertion burst | ~1.5 s | launch; lalu 3–4 ms per assertion |

Biaya tetap yang diukur di host ini:
- satu pemanggilan `adb` memakan ~60 ms;
- agent butuh ~200 ms dari `app_process` sampai listening;
- baca screen dari cache memakan 3–25 ms;
- satu `exec` agent memakan 8–35 ms (baca `dumpsys package` 224 KB memakan 21–500 ms).

**Perkiraan keuntungan** adalah waktu yang dihemat untuk satu pass enam scenario (masing-masing
satu run), dalam ms, diperkirakan dari trace itu:
- Item yang menyentuh setiap run dihitung enam kali.
- Item bertanda *measure first* bersandar pada dugaan soal penyebabnya; trace menunjukkan biayanya, belum kenapa.
- Keuntungan saling tumpang tindih bila dua item menyerang biaya yang sama (dicatat), jadi tidak sekadar dijumlahkan.

**Risiko:** *Nol* berarti perilaku tidak bisa berubah: refactoring, round trip lebih sedikit, atau
pekerjaan yang dipindah keluar dari critical path. *Rendah*: perilaku bisa berubah di kasus
langka, dan item menyebut cara kasus itu ditangani (biasanya fallback ke jalur lama).

## Status (2026-11-02)

Setiap perubahan dibuat test-first:
- Test device atau unit ditulis dan dilihat gagal dulu, lalu dibuat lulus.
- Untuk refactor murni, suite yang ada jadi jaring pengaman, dijalankan hijau sebelum dan sesudah.
- Keuntungan yang diukur di emulator dicatat di tempat pengukurannya.

**Selesai (38):**
1, 2, 3, 4, 7, 8, 9, 10, 11, 13, 15, 16, 17, 18, 19, 20, 22, 23, 24, 26, 27, 29, 30, 32, 34, 35, 37, 40, 41, 47, 55, 69, 70, 81, 82, 87, 95, dan 25 (sudah ada: `write_frame` mengirim satu buffer).

47 menjaga agent yang ditinggalkan satu run tetap hidup: port dan token-nya ada di `~/.miniestro/agent-<serial hash>.json`, dan start berikutnya meminta `info` (dalam 500 ms) alih-alih memulai yang baru. Agent dari build lain, atau yang sudah mati, akan dimulai ulang. Test: `tests/agent_kept.rs`, ditambah test device di `tests/device_agent.rs`.

Diukur di emulator yang sama, median dari 7 run, dengan reset benchmark di antara run:
- Peluncuran app turun dari 2255 ms ke 1330 ms.
- Sebagian besar berasal dari 1, 2, 3, 9, 10 dan 11, yaitu start dan teardown agent.
- Menghapus seluruh field pencarian (7) turun dari 630 ms ke sekitar 200 ms; sisanya Settings menyegarkan hasilnya.

**Diukur, tanpa keuntungan, tidak dipakai (8):**
- 5: diagnostik settle (4) tidak menunjukkan event SystemUI selama settle.
- 6: port forward selesai sebelum agent siap, jadi tidak ada yang tumpang tindih.
- 12: baca pertama yang dingin tetap 240–310 ms, karena biayanya adalah app membangun tree-nya.
- 28: QuickJS start dalam 0.8 ms.
- 31 dan 33: setiap settle di benchmark berakhir karena event, tidak pernah lewat jalur stable-tree.
- 42 dan 43: tidak ada keuntungan start-up yang terukur; pembuatan proses mendominasi.

Diagnostik juga menunjukkan bahwa settle menunggu event terakhir app itu sendiri plus quiet period 80 ms. Settings mengirim perubahan sungguhan sampai 280–450 ms setelah tap. Biaya itu tetap ada kecuali quiet period atau aturan settle berubah, dan perubahan itu tercantum di bawah "left out on purpose".

**Digantikan (6):**
- 44 dan 45: mendaftar device sekarang memakan sekitar 1 ms lewat server adb (1).
- 83: digantikan oleh 3.
- 84: digantikan oleh 9.
- 14: digantikan oleh 13, tanpa reflection hidden API milik 14.
- 36: memeriksa launcher activity yang di-cache sama mahalnya dengan me-resolve-nya (8 ms).

**Sudah begitu, tidak perlu diubah (5):**
- 49: nama class dibaca sekali.
- 57 dan 79: tunggu tanpa perubahan hanya berlaku bila tidak ada event, dan mengetik serta back selalu mengirim event.
- 59: baca kosong pertama sudah langsung kembali.
- 61: pattern `id` hanya dibangun bila selector punya `id`.

**Belum dikerjakan (43):**
21, 38, 39, 46, 48, 50–54, 56, 58, 60, 62–68, 71–78, 80, 85, 86, 88–94, 96–100.

Masing-masing menurut perkiraan bernilai di bawah ~5 ms per pass, atau nol di benchmark, kecuali:
- 58 (memakai ulang screen antar assertion): Compose tidak mengirim event, jadi perlu hati-hati.
- 48 (melewati hint pada node yang tidak editable): bisa mengubah elemen mana yang dicocokkan selector.
- 78 (tunggu tanpa perubahan yang lebih pendek setelah drag): menghemat 200 ms hanya di ujung daftar, yang tidak pernah dicapai benchmark, dan daftar yang memuat lagi saat di-scroll bisa menjawab terlambat.

## Daftarnya

| # | Perbaikan | Di mana | Membantu | Perkiraan keuntungan | Risiko |
|---|---|---|---|---|---|
| 1 | Bicara langsung ke server adb lewat protokol TCP-nya (`host:devices`, `host-serial:…:forward`, `shell:`) alih-alih memanggil `adb` untuk daftar device, persiapan agent, forward dan teardown; fallback ke `adb` bila ada error protokol | `android.rs` (`Adb::run`, `devices`, `AndroidAgent::start`, `Drop`) | keenamnya | ~1500 (5 spawn × ~55 ms × 6) | Rendah |
| 2 | Saat exit, suruh agent quit lewat socket-nya dan jangan tunggu: buang loop tunggu `STOP_AGENT` (≥100 ms `sleep 0.1`) dan `adb shell`-nya dari `Drop` (start berikutnya tetap akan membunuh agent yang basi) | `android.rs:21`, `android.rs` `impl Drop for AndroidAgent`; op `quit` baru di `Channel.java` | keenamnya | ~1000 (~170 ms × 6) | Rendah |
| 3 | Taruh cek-dan-matikan animasi ke shell persiapan agent, yang sudah berjalan sebelum agent start, alih-alih dua `exec` agent sesudahnya (82 + 90 ms saat reset menyalakan lagi animasi) | `android_device.rs:73` `disable_animations`, `main.rs:814`, `android.rs:178` prep | keenamnya | ~1000 (~170 ms × 6) | Nol |
| 4 | Cari apa yang membuat settle terus berjalan setelah tap atau back (10–12 event selama 0.35–0.75 s): catat tipe event dan package per settle di bawah `MINIESTRO_DEBUG` | `Idle.java` `onEvent`, `waitSettled` | pembuka jalan untuk 5, 31, 33 | 0 (diagnostik) | Nol |
| 5 | Jangan biarkan perubahan konten SystemUI (jam status bar, baterai, ikon sinyal) memperpanjang settle untuk aksi di window app lain; perubahan window-state tetap dihitung, jadi dialog dan shade tetap ikut | `Idle.java` `onEvent` | navigasi, tap, input, scroll | ~1000 perkiraan, rentang 0–3000 (21 settle); *measure first* dengan 4 | Rendah |
| 6 | Tandai agent listening sebelum `UiAutomation.connect()` selesai: bind socket dan cetak `listening` lebih dulu, sambungkan UiAutomation di thread sendiri, dan tahan request pertama sampai siap, sehingga forward host dan connecting tumpang tindih dengan connect | `Main.java` `main`, `connect` | keenamnya | ~500 (~80 ms × 6); *measure first* | Rendah |
| 7 | `eraseText` yang mencakup seluruh field: kosongkan dengan satu `ACTION_SET_TEXT ""` pada node editable yang fokus, bukan N tombol DEL sinkron; kasus lain tetap memakai tombol | `Touch.java:204` `erase` | input teks | ~440 (benchmark menghapus 20 karakter di field 16 karakter) | Rendah |
| 8 | Baca permission yang belum diberikan tanpa `dumpsys package` 224 KB: `PackageManager.getPackageInfo(GET_PERMISSIONS)` + `checkPermission` di agent (atau filter dengan `grep` di device); dumpsys tetap jadi fallback | `android_device.rs:198` `grant_all`; `android.rs` `ungranted_runtime_permissions` | keenamnya (setiap flow launch) | ~360 (21–34 ms warm, sampai 500 ms dingin, × 6) | Rendah |
| 9 | Satu `adb shell` untuk persiapan dan launch agent: jalankan persiapan, lalu `exec app_process` di shell yang sama (satu round trip lebih sedikit) | `android.rs:178–200` | keenamnya | ~360 (60 ms × 6) | Nol |
| 10 | Buat `adb forward` selagi agent boot, bukan setelah `listening` (forward tidak butuh listener) | `android.rs:220` | keenamnya | ~360 (60 ms × 6) | Nol |
| 11 | Pakai port lokal tetap per serial (`tcp:<hash(serial)>`, di-bind ulang tiap run) alih-alih `tcp:0`, jadi tidak perlu `forward --remove` saat exit; bila bind bentrok, fallback ke `tcp:0` | `android.rs:220`, `Drop` | keenamnya | ~360 (60 ms × 6) | Rendah |
| 12 | Minta seluruh tree dalam satu fetch di API 33+: `getRoot(FLAG_PREFETCH_DESCENDANTS_HYBRID or DEPTH_FIRST)` per window, untuk memotong IPC saat baca dingin (baca pertama setelah launch memakan 200–260 ms) | `Tree.java:59,73` | keenamnya (baca pertama), navigasi | ~300 (~50 ms × 6); *measure first* | Rendah |
| 13 | Jalankan `force-stop`, pemberian permission, `mark` dan `am start -W` dalam satu `exec` agent (script `sh -c`, nama sudah dicek aman) alih-alih 3–4 `exec` | `android_device.rs` `launch_app` | keenamnya | ~240 | Nol |
| 14 | Start activity, force-stop dan beri permission lewat system service di agent (IActivityTaskManager / IActivityManager / IPackageManager via reflection), dengan `exec` sebagai fallback per panggilan | `android_device.rs` `launch_app`; op agent baru | keenamnya | ~240 (tumpang tindih dengan 13) | Rendah |
| 15 | `wait_for_app`: satu baca screen per poll; sekarang tiap poll membaca dua kali (`raw_screen` lalu `screen()` untuk dialog error) | `android_device.rs:176` | keenamnya | ~180 | Nol |
| 16 | Hanya Windows native: naikkan resolusi timer selama berjalan (`timeBeginPeriod(1)`), supaya poll `sleep(20 ms)` tidak dibulatkan ke ~31 ms | `main.rs` start-up | keenamnya (native) | ~200 native, 0 di WSL | Nol |
| 17 | `hideKeyboard`: lewati `settle()` ekstra dari runner setelah device sudah memastikan window keyboard hilang | `runner.rs` `Cmd::HideKeyboard`, `android_device.rs:345` | input teks | ~100 | Rendah |
| 18 | `scrollUntilVisible`: drag 55% layar per langkah (dari 75% ke 20%) alih-alih 40% (dari 70% ke 30%), dengan overlap 45% supaya tidak ada yang terlewat | `runner.rs:918–921` | scroll | ~150 (drag + settle lebih sedikit di daftar panjang) | Rendah |
| 19 | Op `windows` yang hanya mengembalikan info window, untuk `wait_for_app` dan `keyboard_shown`, alih-alih dump node penuh | `android_device.rs:176,193`; `Channel.java`, `Tree.java` | keenamnya, input | ~120 | Nol |
| 20 | Screen dump: panggil `getRoot()` sekali per window; sekarang ia dipanggil di loop windows dan lagi di loop node | `Tree.java:59,73` | keenamnya | ~100 (~0.5 ms × ~180 baca) | Nol |
| 21 | Deserialize balasan screen langsung ke struct (node `#[derive(Deserialize)]`) alih-alih lewat `serde_json::Value` | `screen.rs` `from_agent`, `android_device.rs:160` | keenamnya | ~90 (~0.5 ms × ~180 baca) | Nol |
| 22 | Simpan pattern selector yang sudah dikompilasi antar poll dalam satu lookup (sekarang `Pattern::new` membangun fancy-regex di tiap poll) | `select.rs:42`, `runner.rs:751` | keenamnya | ~80 | Nol |
| 23 | Op agent gabungan `tap+settle`, `key+settle` dan `swipe+settle`: satu round trip, bukan dua, setelah tiap aksi | `android_device.rs` `tap`/`press_key`/`swipe`/`settle`; `Channel.java` | navigasi, tap, scroll, input | ~80 | Nol |
| 24 | `find_within` / `wait_gone`: poll tiap 10 ms alih-alih 20 ms saat menunggu elemen | `runner.rs:747,762` | navigasi, tap, assertion | ~75 | Nol |
| 25 | Kirim tiap frame dalam satu write (length dan body sekaligus); sekarang dua `send` dengan `TCP_NODELAY` keluar sebagai dua paket | `agent.rs:16` `write_frame` | keenamnya | ~60 (~0.1 ms × ~600 panggilan) | Nol |
| 26 | `wait_for_app`: poll tiap 10 ms alih-alih 30 ms | `android_device.rs:176` | keenamnya | ~60 | Nol |
| 27 | Bungkus socket agent dengan `BufReader` di host (satu `recv` per frame alih-alih header dan body terpisah) | `agent.rs:26` `read_frame` | keenamnya | ~30 | Nol |
| 28 | Buat runtime QuickJS hanya saat flow pertama kali butuh JavaScript (`${…}`, script, condition) | `runner.rs` `Runner::new`, `js.rs` | keenamnya | ~30 (~5 ms × 6) | Nol |
| 29 | `awaitInputFocus`: poll tiap 5 ms alih-alih 20 ms | `Touch.java:190` | input teks | ~30 | Nol |
| 30 | Buat baris `listening` agent membawa width, height, rotation dan SDK, lalu lewati panggilan `info` terpisah | `Main.java`, `android_device.rs` `refresh_info` | keenamnya | ~18 | Nol |
| 31 | Idle: mulai cek stable-tree di 200 ms alih-alih 300 ms (hanya menentukan pada screen yang event-nya tak berhenti) | `Idle.java:29` | navigasi, tap (screen dengan animasi tanpa akhir) | 0–100; *measure first* dengan 4 | Rendah |
| 32 | Lewati `ping` setelah connect; request nyata pertama sudah membuktikan agent menjawab | `android.rs` `start` | keenamnya | ~12 | Nol |
| 33 | Idle: bila event yang memulai perubahan adalah `TYPE_WINDOW_STATE_CHANGED` untuk app target dan probe idle lulus, berhenti di akhir quiet period alih-alih memeriksa ulang stabilitas | `Idle.java` `waitSettled` | navigasi, tap | 0–300; *measure first* dengan 4 | Rendah |
| 34 | `hide_keyboard`: poll tiap 10 ms alih-alih 30 ms | `android_device.rs:345` | input teks | ~10 | Nol |
| 35 | Lewati `am force-stop` bila app tidak punya proses (`pidof`), dilipat ke script launch di 13 | `android_device.rs` `launch_app` | keenamnya | ~40 (tumpang tindih dengan 13) | Nol |
| 36 | Cache launcher activity di disk (per serial, package dan `lastUpdateTime`) supaya run berikutnya melewati `resolve-activity` | `android_device.rs:164` | keenamnya | ~48 (8 ms × 6) | Rendah |
| 37 | Lipat `mark` sebelum `am start` ke request `exec` (flag `mark: true`) | `android_device.rs` `launch_app`; `Channel.java` | keenamnya | ~6 | Nol |
| 38 | Precompute label huruf kecil tiap elemen sekali per screen tree, bukan di setiap `Pattern::matches` | `select.rs:33`, `screen.rs` | keenamnya | ~20 | Nol |
| 39 | Precompute `matchable()` sekali per screen tree (bitset), bukan per elemen per selector | `screen.rs:146`, `select.rs` | keenamnya | ~15 | Nol |
| 40 | `error_dialog_button`: uji `package == "android"` sebelum mengubah tiap teks node ke huruf kecil | `android_device.rs` `error_dialog_button` | keenamnya | ~10 | Nol |
| 41 | Beri `Codec.Emit` agent buffer awal 16 KB (mulai dari 4 KB, jadi dump 12.5 KB menumbuhkannya dua kali) | `Codec.java:107` | keenamnya | ~2 | Nol |
| 42 | Profil release: `lto = "fat"`, `codegen-units = 1` | `Cargo.toml` | keenamnya | ~10 | Nol |
| 43 | Windows: link C runtime secara statis (`+crt-static`), supaya lebih sedikit DLL yang dimuat saat proses start | `.cargo/config.toml` | keenamnya (native) | ~10 | Nol |
| 44 | Bila `--device` (atau `ANDROID_SERIAL`) menyebut satu device, lewati `adb devices` dan biarkan panggilan `adb -s` pertama melaporkan device yang tidak ada | `main.rs` `pick_devices` | keenamnya (dengan serial) | ~360 bila serial diberikan; 0 di benchmark | Rendah |
| 45 | Daftar device selagi flow di-parse (dua thread), bukan sesudahnya | `main.rs` `test` | keenamnya | ~10 | Nol |
| 46 | Bangun nama step dengan `describe()` tanpa `format!("{:?}")` atas seluruh command (mencetak Debug sebuah `repeat` mencetak seluruh subtree-nya) | `runner.rs:1068` | tap (repeat) | ~5 | Nol |
| 47 | Jaga agent tetap hidup antar run `miniestro` (token-nya disimpan di file state per serial, hash jar dicek) dan pakai ulang bila ia menjawab | `android.rs` `start` | keenamnya | 0 di benchmark (reset-nya membunuh agent); ~400 per run dalam pemakaian harian | Rendah |
| 48 | Screen dump: lewati panggilan `getHintText` / `getError` pada node yang tidak editable | `Tree.java` `walk` | keenamnya | ~20 | Nol |
| 49 | Screen dump: baca `getClassName()` sekali per node (sekarang dikonversi dua kali, untuk `cls` dan cek Compose) | `Tree.java` `walk` | keenamnya | ~5 | Nol |
| 50 | Baca signature untuk cek restless: satu `StringBuilder` per node alih-alih konkatenasi string | `Tree.java` `sign` | navigasi, tap (screen restless) | ~5 | Nol |
| 51 | `Busy.stableAfter`: bandingkan dengan baca sebelumnya memakai array berindeks path node, bukan `HashMap`/`HashSet` yang dibangun ulang tiap baca | `Idle.java` `Busy` | navigasi, tap (screen restless) | ~5 | Nol |
| 52 | Probe `idle()`: pakai ulang root dari probe terakhir bila window aktif tidak berubah | `Idle.java` `idle` | keenamnya | ~10 | Rendah |
| 53 | Kembalikan error mengetik tanpa `awaitInputFocus` bila node editable yang fokus sudah ditemukan oleh tap sebelumnya (kirim id node) | `Touch.java` `type` | input teks | ~5 | Rendah |
| 54 | Fallback `insert()`: cari node yang fokus sekali per rangkaian karakter non-tombol, bukan sekali per karakter | `Touch.java` `insert` | input teks (non-ASCII) | 0 di benchmark | Nol |
| 55 | `KeyCharacterMap.load` sekali per agent, bukan sekali per `type` | `Touch.java` `type` | input teks | ~4 | Nol |
| 56 | `stamped()`: beri ulang timestamp event dengan satu baca jam per karakter, bukan per event | `Touch.java` `stamped` | input teks | ~2 | Nol |
| 57 | Setelah `inputText`, settle dengan tunggu tanpa perubahan 100 ms hanya bila field tidak menghasilkan event text-changed | `runner.rs:665` `settle_typed` | input teks | ~30 | Rendah |
| 58 | `assertVisible` tepat setelah lookup yang sudah membaca screen yang sama: pakai ulang tree bila tidak ada aksi yang dikirim dan agent melaporkan tidak ada event sejak itu (hanya bila dump terakhir tidak menunjukkan Compose, yang tidak mengirim event) | `runner.rs` `find`, `android_device.rs`, counter event agent | assertion burst | ~45 (3 ms × 15) | Rendah |
| 59 | `assertNotVisible` tanpa kecocokan di baca pertama: kembali tanpa baca kedua | `runner.rs:736` `wait_gone` | assertion burst | ~3 | Nol |
| 60 | Selector relatif (`below:`): evaluasi anchor sekali per screen tree, bukan sekali per kandidat | `select.rs` | assertion burst | ~2 | Nol |
| 61 | Kompilasi pattern `id` sebuah selector hanya bila selector punya `id` (sekarang pattern kosong juga dibangun) | `select.rs:44` | keenamnya | ~2 | Nol |
| 62 | `expand_selector`: lewati cloning selector yang tidak mengandung `${` | `runner.rs` `expand_selector` | keenamnya | ~2 | Nol |
| 63 | Output callback step: buffer baris live view dan flush sekali per step | `main.rs` `Ui` | keenamnya | ~5 | Nol |
| 64 | Tulis report JUnit/JSON dari hasil di memori tanpa menelusuri ulang step (hanya dengan `--format`) | `summary.rs` | tidak ada di benchmark (`noop`) | 0 | Nol |
| 65 | `collect()`: lewati baca `config.yaml` bila path-nya satu file flow | `workspace.rs` | keenamnya | ~1 | Nol |
| 66 | Cache sub-flow yang sudah di-parse dalam satu run: `repeat` di sekitar `runFlow: file` mem-parse ulang file itu tiap iterasi | `runner.rs` `run_file` | tidak ada di benchmark | 0 | Nol |
| 67 | Jalankan thread server agent dengan prioritas lebih tinggi (`Process.setThreadPriority(THREAD_PRIORITY_DISPLAY)` bila user shell boleh) | `Main.java` | keenamnya, di emulator yang sibuk | ~20; *measure first* | Rendah |
| 68 | Turunkan churn GC agent: pakai ulang satu `Rect` dan satu `StringBuilder` antar node (`Rect` sudah dipakai bersama, builder-nya belum) | `Tree.java` | keenamnya | ~5 | Nol |
| 69 | Buang field `layer` dari tiap window di dump; host tidak pernah membacanya | `Tree.java` `dump` | keenamnya | ~1 | Nol |
| 70 | JSON lebih pendek: hilangkan `"c":""`, `"i":""`, `"t":""` bila kosong (host sudah memberi default) | `Tree.java` `walk`, `screen.rs` | keenamnya | ~10 (~30% dump lebih kecil) | Nol |
| 71 | Hilangkan `"k"` (class) untuk node yang class-nya sama dengan parent-nya; atau kirim nama class sebagai indeks ke tabel | `Tree.java`, `screen.rs` | keenamnya | ~5 | Rendah |
| 72 | Host: pakai ulang satu buffer `String` untuk JSON request (`serde_json::to_writer` ke `Vec` yang disimpan) | `agent.rs` | keenamnya | ~1 | Nol |
| 73 | `launch_app`: bangun argv `am start` tanpa alokasi ganda `Vec<String>`/`Vec<&str>` | `android_device.rs` | keenamnya | <1 | Nol |
| 74 | Lewati refresh `rotation` setelah aksi yang tidak bisa memutar layar (hanya perlu setelah `setOrientation`) | `android_device.rs` | tidak ada di benchmark | 0 | Nol |
| 75 | `swipe` untuk scroll: drag 250 ms yang di-backdate alih-alih 300 ms (jarak sama; tanpa biaya real-time, tapi event move yang di-inject lebih sedikit) | `runner.rs:924` | scroll | ~2 | Rendah |
| 76 | `Input.swipe`: inject event move dengan langkah lebih sedikit (jarak 16 ms alih-alih 8 ms, masih di atas 60 fps) | `Touch.java:25` | scroll | ~5 | Rendah |
| 77 | `scrollUntilVisible`: bila elemen cocok tapi belum 100% terlihat di tepi screen, drag hanya bagian yang kurang, bukan satu langkah penuh | `runner.rs` `scroll_until_visible` | scroll | ~100 bila berlaku; *measure first* | Rendah |
| 78 | `scrollUntilVisible`: settle dengan tunggu tanpa perubahan 100 ms setelah drag yang menghasilkan event scroll (daftar bergerak), tetap 300 ms bila tidak (ujung daftar) | `runner.rs:924–925` | scroll | ~50 | Rendah |
| 79 | `back`: settle tanpa batas bawah tunggu tanpa perubahan bila Back menghasilkan perubahan window-state (screen tertutup) | `runner.rs` `Cmd::Back` | navigasi, tap | ~20 | Rendah |
| 80 | `tapOn` pada elemen yang screen-nya sudah settle: lewati round trip `mark` (op tap sudah menandai) | `android_device.rs` | navigasi, tap | ~2 | Nol |
| 81 | `exec` agent: baca dengan chunk 64 KB ke buffer berukuran pas (sekarang chunk 8 KB; `dumpsys` 224 KB menumbuhkan buffer berkali-kali) | `Shell.java` | keenamnya (launch) | ~5 | Nol |
| 82 | `exec` agent: decode output dengan `buf.toString(UTF_8)` alih-alih `new String(buf.toByteArray(), …)` (satu copy lebih sedikit) | `Shell.java` | keenamnya (launch) | ~1 | Nol |
| 83 | `settings get` untuk cek animasi: baca ketiga nilai dengan `settings list global` dalam satu panggilan (bila 3 belum dikerjakan) | `android_device.rs:73` | keenamnya | ~30 (tumpang tindih dengan 3) | Nol |
| 84 | Push jar agent dengan `adb push --sync` (melewati transfer bila ukuran dan waktu cocok, tanpa shell cek bernama hash) | `android.rs:178–188` | run pertama setelah build | ~100, sekali saja | Rendah |
| 85 | Jaga output `d8` tetap kecil: build agent dengan `--release` dan `--min-api 26` supaya ART memverifikasi lebih sedikit method saat start-up | `build.rs` | keenamnya | ~10; *measure first* | Nol |
| 86 | Start agent: tunda reflection `Class.forName` untuk injeksi input sampai op input pertama | `Touch.java` constructor | keenamnya | ~5 | Nol |
| 87 | `ScreenTree::from_agent`: cari package tiap window sekali per window; sekarang `String` dibangun untuk setiap node | `screen.rs:134` | keenamnya | ~10 | Nol |
| 88 | Start host: hindari `std::env::current_exe` dan lookup sejenis di jalur `test` | `main.rs` | keenamnya | <1 | Nol |
| 89 | Start host: parse hanya subcommand clap yang dibutuhkan (derive `clap` dengan konstruksi subcommand lazy sudah default; buang fitur yang tidak dipakai seperti `suggestions`) | `Cargo.toml` (fitur clap) | keenamnya | ~2 | Nol |
| 90 | Start host: build `regex`/`fancy-regex` tanpa tabel Unicode yang tidak pernah dibutuhkan selector (fitur default dipangkas) | `Cargo.toml` | keenamnya | ~2 | Rendah |
| 91 | `ScreenTree::new`: reservasi stack parent sekali lalu pakai ulang | `screen.rs:89` | keenamnya | <1 | Nol |
| 92 | Hashing `fingerprint()`: hash bounds dan teks tanpa memformat string | `screen.rs:167` | navigasi, tap | ~2 | Nol |
| 93 | Trace mati: hindari cloning JSON request di `call` saat tracing mati (sudah return lebih awal; jalur restart meng-clone setiap request) | `android_device.rs` `call` | keenamnya | ~2 | Nol |
| 94 | Jalur restart: clone request hanya setelah gagal (simpan byte hasil serialisasi saja) | `android_device.rs` `call` | keenamnya | ~2 | Nol |
| 95 | Masking secret: lewati `mask()` bila tidak ada variabel yang di-set (tanpa `-e`, tanpa `env`) | `runner.rs` `mask` | keenamnya | ~1 | Nol |
| 96 | Timing step: pakai satu `Instant` per step alih-alih beberapa | `runner.rs` `run_steps` | keenamnya | <1 | Nol |
| 97 | Callback `on_step`: kirim `&StepResult` tanpa meng-clone string error | `runner.rs` | keenamnya | <1 | Nol |
| 98 | Server agent: lewati `Json.parse` untuk field frame hello yang tidak dipakai | `Channel.java:59` | keenamnya | <1 | Nol |
| 99 | Server agent: balas `ping` dengan frame konstan (tanpa JSON builder) | `Channel.java` | keenamnya | <1 | Nol |
| 100 | Kebersihan benchmark, supaya keuntungan terlihat: catat `waited` dan `method` tiap settle ke JSON `--profile` di samping hasil step, supaya regresi pada salah satu di atas terlihat per command | `runner.rs`, `main.rs` | keenamnya | 0 (pengukuran) | Nol |

## Keuntungan lebih besar yang sengaja ditinggalkan (bukan risiko rendah)

Ini akan menghemat lebih dari sebagian besar daftar. Masing-masing mengubah kapan miniestro
bertindak, jadi sebuah flow bisa berperilaku berbeda:

- **Lazy settle:** setelah tap, lanjut begitu elemen command berikutnya muncul, bukan menunggu screen settle. Bisa menghemat sekitar 3–6 s per pass, tapi tap bisa mendarat di tengah transisi.
- **Quiet period lebih pendek:** settle setelah 50 ms hening alih-alih 80 ms. Bisa menghemat sekitar 0.6 s untuk 21 settle, tapi app yang lambat akan dibaca terlalu awal.
- **Mengetik dan menghapus lebih cepat:** kirim karakter yang diketik, atau tombol DEL, secara asinkron dalam chunk. Karakter sempat hilang karena composing IME (itu alasan `TYPE_CHUNK` bernilai 1); input teks bisa untung sekitar 0.5 s.
- **Node accessibility lebih sedikit:** buang `FLAG_INCLUDE_NOT_IMPORTANT_VIEWS`, dump jadi lebih kecil dan lebih cepat. Selector tidak lagi melihat sebagian node yang dicocokkan Maestro.
- **Launch tumpang tindih:** mulai launch app selagi agent masih boot, menghemat sekitar 0.25 s per launch. Ini mengubah urutan hook `onFlowStart` di flow.
