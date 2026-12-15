# Backlog CPU dan memori: 100 perbaikan berisiko nol sampai rendah

[English](cpu-mem-backlog.md) | [Bahasa Indonesia](cpu-mem-backlog.id.md)

> **In short.** Host CPU, host peak memory and the on-device agent's memory, as the benchmark
> measures them, and 100 ranked improvements. Engineering notes with the numbers they cite.
>
> **Ringkasnya.** CPU host, memori puncak host, dan memori agent di perangkat seperti yang
> diukur benchmark, plus 100 perbaikan berurutan. Catatan teknis dengan angka yang
> dirujuknya.

Diurutkan menurut perkiraan keuntungan. Cakupan: CPU host, memori puncak host, dan memori
serta CPU agent di perangkat, seperti yang diukur benchmark.

## Posisi miniestro saat ini

Median benchmark (semua batch di `bench/results/results.json`):

| | miniestro (Linux, WSL) | miniestro (Windows) | speedrun |
|---|---|---|---|
| CPU host per flow | 8–30 ms | 141–297 ms | 400–1200 ms |
| RSS puncak host, flow device | 6.4–7.1 MB | 7.2–8.1 MB | **5.9 MB** |
| RSS puncak host, `--version` | 4.0 MB | 4.8 MB | **2.8 MB** |
| RSS agent di perangkat | **133–141 MB** | | 147–154 MB |
| Ukuran instalasi | 4.9 MB | 4.2 MB | **3.6 MB** |

Temuan survei (diukur di mesin ini, 2026-11-02):
- **Angka Windows sebagian besar berasal dari binary lama.** Bench menjalankan
  `target/release/miniestro.exe` (dibangun 2026-11-01 23:55), yang lebih tua dari `adb_wire` dan
  memunculkan `adb.exe` untuk setiap operasi adb (50–60 ms CPU job masing-masing). Kode saat
  ini terhadap device palsu memakai 11–47 ms CPU job per flow dan tidak memunculkan proses
  anak.
- **Dua jar agent.** `target/release` menyematkan jar agent yang berbeda dari `target/dev3`
  dan `bench/tools/miniestro-agent.jar` (yang dipakai build Linux). Start agent menghapus jar
  build lain, jadi build Windows dan Linux bisa saling menghapus jar dan push di setiap
  iterasi (+26 hingga +45 ms CPU job dan tambahan wall time per run, diukur pada device
  palsu).
- **Memori start-up adalah dynamic loader dan relokasi.** Build Linux statis non-PIE dengan
  fat LTO terukur 2776 KB untuk `--version` (speedrun 2780) dibanding 3992–4108 KB sekarang.
  `opt-level = "s"` mengecilkan binary 22% tetapi tidak menurunkan RSS.
- **Selama run** memori tambahan adalah QuickJS (147 KB heap plus kode, dibangun bahkan saat
  tidak ada flow yang memakai JS), pohon `serde_json::Value` per pembacaan layar (~221 KB
  untuk 250 node, dibanding ~31 KB bertipe), dan `Pattern::new` (~340 KB sementara per
  selector baru, 22 KB disimpan, cache 512).
- **Di perangkat** sebagian besar RSS agent adalah memori framework bersama yang tidak bisa
  diubah agent. Yang bisa diubah adalah heap privatnya dan CPU yang diambil dari app: dump
  layar penuh setiap 10 ms saat menunggu, semua tipe event aksesibilitas dilanggan, buffer
  32 KB per balasan, dan jalur screenshot (bitmap 10 MB, ~8× PNG dalam salinan sementara).

Cara mengukur:
- Host: `/usr/bin/time -f %M` di WSL; peak working set dan CPU job (dengan `TotalProcesses`)
  di Windows.
- Device: `cat /proc/$(pidof miniestro-agent)/status` (`RssAnon`, `Threads`) dan `smaps_rollup`
  untuk memori; `/proc/<pid>/stat` utime+stime selama flow tetap untuk CPU, untuk agent dan
  untuk app yang diuji.

**Perkiraan keuntungan** adalah per flow kecuali disebutkan. Ditandai *(m)* jika diukur,
*(g)* jika perkiraan. W = build Windows native, L = build Linux. Item yang hanya membantu
command yang tidak dijalankan bench (screenshot, `--video`, `http`) diperingkat menurut
keuntungannya saat command itu berjalan, di bawah item yang membantu setiap flow.

## Status (2026-11-02)

Selesai: item 1–19, masing-masing test dulu. Semua suite miniestro lulus, termasuk setiap device
test (dijalankan dua kali), dan clippy bersih.

| # | Cara dibuktikan | Hasil |
|---|---|---|
| 1 | Bench test: memilih build `target/*/release` terbaru | bench tidak lagi menjalankan binary lama |
| 2 | `/usr/bin/time` pada build Linux (merah: 3972–4132 KB, dynamically linked) | `--version` 2936 KB, flow invalid 3896 KB; binary 5.9 MB, naik dari 4.9 MB |
| 3 | Bench test: run ditolak saat build miniestro menyebut agent berbeda; `bench/build.sh` membangun keduanya dengan satu jar | kedua build melaporkan agent yang sama |
| 4 | Device test: agent build lain tetap, yang lama hilang | |
| 5–7 | Device test: tunggu 1 s untuk elemen yang hilang mengirim 66 request (merah), sekarang ≤ 20; menyembunyikan keyboard mengirim 6, sekarang ≤ 4 | suite flow device turun dari 101–138 s ke 41 s |
| 8 | Test fake-server untuk protokol sync; device test: push dari memori mendarat, dan agent yang hilang di-push lalu start | |
| 9 | Test CLI: `--version` menyebut agent (`miniestro 0.1.0 (agent …)`) | |
| 10 | Test measure: run native menghitung proses yang dijalankannya | |
| 11 | Test JS: tidak ada engine hingga flow memakai JavaScript | |
| 12 | Golden test: parse bertipe memberi elemen yang sama dengan jalur `Value` | |
| 13 | Test select: teks biasa tidak mengompilasi regex | |
| 14 | Device test: tipe event yang dilanggan adalah yang kritis untuk cache | |
| 15 | Test CLI: `miniestro.exe` tidak mengimpor winmm.dll (merah: sebelumnya iya) | |
| 16–19 | Device test: screenshot PNG, teks di luar BMP; pengukuran `agent_memory` (test diabaikan) | setelah screenshot, RSS agent 148–149 MB (sebelumnya 162), RssAnon 47–48 MB (sebelumnya 60) |

Run pemeriksaan kedua build miniestro setelahnya (3 iterasi, median, terhadap median miniestro
benchmark sebelumnya):

| | Sebelum | Sesudah |
|---|---|---|
| RSS puncak host, build Linux, flow device | 5.9–6.8 MB | 3.8–4.9 MB (speedrun 5.9 MB) |
| RSS puncak host, build Windows, flow device | 7.2–8.0 MB | 6.6–7.2 MB |
| CPU host, build Windows | 141–297 ms | 0–31 ms, satu proses |
| CPU host, build Linux | 8–30 ms | 2–7 ms |
| RSS agent | 133–140 MB | 133–138 MB |

Input teks lebih lama pada run pemeriksaan: 5.6–9.8 s dibanding 4.2 s sebelumnya. speedrun
juga lebih lambat dengan porsi serupa pada emulator yang sama di waktu yang sama (6.3–7.8 s
dibanding terbaiknya 5.4 s). Bagian yang lambat, `type` pertama yang menunggu fokus input,
sama lambatnya dengan filter event (14) dihapus. Tidak ada hal lain yang berubah pada
pengetikan. Jadi emulator melambat dan miniestro tidak regresi; rerun benchmark penuh pada
emulator yang baru di-boot akan memastikan.

## Daftarnya

| # | Perbaikan | Di mana | Perkiraan keuntungan | Risiko | Merah/hijau |
|---|---|---|---|---|---|
| 1 | Benchmark build saat ini: arahkan `miniestro-windows` ke binary yang baru dibangun (atau rebuild `target/release`) sebelum setiap run | `miniestro-bench/src/main.rs:33`, `docs/benchmark.md` | W CPU 141–297 → 11–47 ms *(m)* | Nol | Bench test: path tool adalah build terbaru; `strings` menemukan `host:transport:` |
| 2 | glibc statis + non-PIE + fat LTO untuk rilis Linux (`--target x86_64-unknown-linux-gnu`, `+crt-static`, `relocation-model=static`) | `.cargo/config.toml`, `Cargo.toml:12` | L RSS −1.0 to −1.3 MB saat start-up dan di setiap flow *(m)*; binary +1.0 MB | Rendah (tidak ada ASLR untuk exe; std tidak memakai NSS di sini) | `/usr/bin/time` `--version` ≤ 2900 KB; `file` menyatakan statically linked |
| 3 | Bangun Linux dan Windows dengan jar agent yang sama (`MINIESTRO_AGENT_JAR`) untuk bench | `docs/benchmark.md`, langkah build bench | W 26–45 ms CPU per run *(m)*, plus wall time push; L serupa *(g)* | Nol | Kedua build `--version` melaporkan hash jar yang sama (lihat 9) |
| 4 | Berhenti menghapus jar agent build lain di setiap start (simpan, atau hapus hanya yang lama) | `android.rs:244` | Sama seperti 3 bila dua build berbagi device | Rendah (15 KB per jar di perangkat) | Device test: start A, B, A; start ketiga tidak push |
| 5 | Agent: lewati dump yang tidak berubah (`screen` dengan `ifUnchanged` → `{"unchanged":true}` saat tidak ada event sejak dump terakhir dan tidak ada Compose) | `Tree.java:53`, `Idle.java`, `android_device.rs:222` | CPU device saat menunggu elemen −50 hingga −90% *(g)*; parse host dilewati per pengulangan | Rendah (hanya view yang berubah tanpa event; Compose ditangani) | Device test: dua baca tanpa perubahan, yang kedua `unchanged`; perubahan teks memberi dump penuh |
| 6 | Lookup long-poll: `screen` menerima `waitMs`, agent memblokir hingga ada event atau timeout; host membuang sleep 10 ms-nya | `Channel.java:117`, `runner.rs:737-765,1005` | Hingga 10× lebih sedikit dump saat menunggu *(g)*; W host 2–10 ms *(g)* | Rendah (timeout mencakup Compose) | Device test: elemen yang muncul setelah 1 s ditemukan dalam ~20 ms; jumlah dump per wait |
| 7 | Wait `windows` berbasis event: `wait_for_app` dan `hide_keyboard` menunggu kondisi di agent, bukan polling setiap 10 ms | `android_device.rs:238-254,424-437`, `Tree.java:67` | ~90% dari panggilan itu *(g)*; W host 3–6 ms pada input *(g)* | Rendah (op lama tetap ada) | Device test: keyboard tersembunyi; round trip di trace `MINIESTRO_DEBUG` |
| 8 | Push jar agent lewat adb wire `sync:` dari memori (tanpa file temp, tanpa `adb.exe`) | `adb_wire.rs`, `android.rs:250-254` | W ~50 ms CPU per push *(m: biaya spawn)* | Rendah (fallback ke `adb push`) | Test fake-server; `TotalProcesses` job = 1 pada device baru |
| 9 | Taruh hash jar agent dan hash git di `--version`; bench memeriksa binary cocok dengan tree | `main.rs:22`, `build.rs` | Enabler: menangkap 1 dan 3 | Nol | Test CLI: `--version` memuat hash jar |
| 10 | Catat `TotalProcesses` job per run dan tandai run miniestro yang memunculkan proses anak | `miniestro-bench/src/timing.rs:175` | Enabler: menangkap regresi spawn | Nol | Unit test pada field record |
| 11 | Buat QuickJS saat pertama dipakai (`OnceCell`); antrekan `set_var` hingga saat itu | `js.rs:28-50`, `runner.rs:102,142-156` | RSS −350 hingga −650 KB per flow device *(m 147 KB heap + g halaman kode)*; CPU ~1 ms *(m)* | Rendah | Test: flow tanpa `${}` tidak pernah membangun engine |
| 12 | Parse balasan layar ke struct `Deserialize` bertipe, bukan pohon `Value` | `agent.rs:26-36`, `android_device.rs:222`, `screen.rs:107-140` | RSS −190 hingga −260 KB per pembacaan 250 node *(m)*; CPU 169 → 51 µs per dump 16 KB *(m)* | Rendah (default harus cocok) | Golden test: `ScreenTree` yang sama dari JSON yang sama |
| 13 | Fast path literal di `Pattern`: tidak ada kompilasi regex saat pattern tidak punya metakarakter | `select.rs:24-27` | RSS −340 KB sementara per selector biasa baru *(m)*; CPU ~0.2 ms masing-masing *(m)* | Rendah (case folding Unicode jarang) | Test select termasuk kasus Unicode; probe menunjukkan ~0 byte |
| 14 | Agent: langganan hanya tipe event yang dipakai (`info.eventTypes`) | `Main.java:59-63` | Lebih sedikit event dibangun app dan dikirim ke agent, 5–20% *(g)* | Rendah (pastikan focus/checked tetap diperbarui) | Device test: flag focused dan checked muncul setelah tap |
| 15 | Windows: muat winmm hanya untuk run device (`timeBeginPeriod` lewat `LoadLibraryW`) dan `timeEndPeriod` di akhir | `main.rs:181-185`, `Cargo.toml:32` | W RSS −250 KB untuk `--version`, lint dan invalid *(m)*; laju timer seluruh mesin mati di luar run | Rendah | Peak WS `--version` < 4900 KB |
| 16 | Agent: daur ulang bitmap screenshot setelah `compress` | `Tree.java:163-167` | Puncak agent ~10 MB lebih rendah setelah screenshot *(g)* | Nol | `RssAnon` setelah `screenshot`, sebelum dan sesudah |
| 17 | Agent: kirim screenshot sebagai frame biner, bukan base64 di dalam JSON | `Tree.java:167`, `Channel.java:94`, `android_device.rs:439` | Agent 5–10 MB sementara per screenshot *(g)*; host 0.3–1.5 MB | Rendah (host dan agent dikirim bersama) | Device test: PNG yang didekode berukuran display |
| 18 | Agent: pakai ulang satu `Codec.Emit` per koneksi (`setLength(0)`; kecilkan setelah dump besar) | `Codec.java:107`, `Channel.java:79` | Sampah ~3 MB/s lebih sedikit saat polling; high-water heap −0.5 hingga −2 MB *(g)* | Nol | Balasan identik byte; jumlah GC di logcat |
| 19 | Agent: encode balasan ke buffer byte yang disimpan, bukan `toString().getBytes()` | `Channel.java:93-96` | Dua salinan lebih sedikit per balasan; puncak −0.3 hingga −1 MB pada dump besar *(g)* | Nol (tangani surrogate) | Test round-trip emoji |
| 20 | Agent: ingat package tiap window id; `getRoot()` hanya untuk id yang belum terlihat | `Tree.java:72-89` | Sebagian besar biaya op `windows` *(g)* | Rendah | Device test: package tepat setelah app B terbuka di atas A |
| 21 | Agent: pada layar Compose bersihkan hanya subtree cache window itu (API 34+) | `Tree.java:44-51` | IPC ke SystemUI 20–40% lebih sedikit per dump *(g)* | Rendah | Perubahan teks Compose tetap terlihat |
| 22 | `wait_for_app`: `screen()` penuh untuk dialog error paling banyak sekali per wait | `android_device.rs:249-251` | Hingga ratusan dump per launch saat ada window sistem *(g; trace dulu)* | Rendah | FakeDevice dengan window sistem: jumlah baca |
| 23 | `Cmd::Alert`: satu wait gaya `find_within`, bukan baca penuh setiap 100 ms selama 7 s | `runner.rs:500-515` | Hingga 70 baca; W ~25–35 ms CPU saat tidak ada alert *(g)* | Rendah | FakeDevice menghitung panggilan `screen()` |
| 24 | Agent: batasi probe `idle()` settle jadi satu per frame (16 ms) | `Idle.java:87-89,119` | Probe ke main thread app hingga 3× lebih sedikit *(g)* | Rendah (settle ≤ 11 ms lebih lambat) | `probes` settle turun; timing bench dalam batas noise |
| 25 | Agent: settle menunggu monitor, bukan loop poll 5 ms | `Idle.java:104` | 200 wake-up lebih sedikit per detik selama settle *(g)* | Rendah | Device test settle tidak berubah |
| 26 | Agent: hash signature ke `long` selama settle restless | `Tree.java:151-160`, `Idle.java:134-156` | CPU dan sampah 2–5× lebih sedikit selama animasi *(g)* | Rendah | Unit test `Busy`; fixture spinner tetap `stable` |
| 27 | Agent: tunggu event fokus, bukan `findFocus` setiap 5 ms | `Touch.java:187-194` | Hingga 400 IPC per wait kasus terburuk *(g)* | Rendah | Device test: type ke field yang dibuka oleh tap |
| 28 | Agent: tambahkan string tanpa escape secara utuh di writer JSON | `Codec.java:129-146` | 10–30% dari waktu build dump *(g)* | Nol | Unit test escaper; `us` pada dump 500 node |
| 29 | Agent: `getRoot(0)` tanpa prefetch di jalur `windows` (API 33+) | `Tree.java:77` | Waktu main thread app per cache miss *(g)* | Rendah | Output `windows` tidak berubah |
| 30 | Agent: prefetch depth-first di `walk` (ukur terhadap default hybrid) | `Tree.java:123` | IPC 0–30% lebih sedikit pada dump dingin *(g)* | Rendah | Dump identik; `us` dump pertama setelah navigasi |
| 31 | Agent: `trimHeap()` setelah balasan di atas ~1 MB atau screenshot | `Channel.java` | 5–20 MB setelah screenshot atau dump besar *(g)* | Rendah | `RssAnon` 2 s setelah screenshot |
| 32 | Agent: `setTargetHeapUtilization(0.9f)` saat start | `Main.java` | Heap agent −1 hingga −4 MB *(g)* | Rendah (sedikit lebih banyak GC) | `RssAnon` steady-state |
| 33 | Agent: `updateProcessState` ke state yang tak terasa supaya ART memangkas dan memadatkan | `Main.java` | Agent −2 hingga −8 MB *(g)* | Rendah (periksa p99 balasan) | `RssAnon` dan p99 bench |
| 34 | Agent: jaga stack GPU tetap di luar (fallback screencap) jika `takeScreenshot` pertama memetakannya masuk, ukur dulu | `Tree.java:163` | 10–30 MB yang tetap ada setelah screenshot pertama *(g)* | Rendah (fallback dipertahankan) | RSS sebelum/sesudah satu screenshot dan 60 s kemudian |
| 35 | Agent: piksel terdeflate mentah pada `BEST_SPEED`, PNG di-encode di host | `Tree.java:166` | CPU device 100–300 ms per screenshot *(g)* | Rendah | Piksel sama di host |
| 36 | Kecilkan cache pattern host dari 512 ke ~64 entri (LRU) | `select.rs:36` | Hingga ~11 MB tersimpan di suite panjang; ~0 di bench *(m: 22 KB per entri)* | Nol | Panjang cache tetap ≤ batas |
| 37 | Hanya non-PIE, jika libc statis tidak diinginkan | rustflags | L RSS −350 KB, binary −310 KB *(m)* | Rendah | `size -A` relro < 50 KB |
| 38 | Relokasi packed RELR (alternatif 37) | rustflags | L RSS −290 KB, binary −295 KB *(m)* | Rendah (glibc ≥ 2.36) | `readelf -S` |
| 39 | `lto = "fat"` | `Cargo.toml:12` | L RSS −250 KB, W −50 hingga −80 KB, binary −95 hingga −165 KB *(m)* | Nol | Ukuran dan `/usr/bin/time` |
| 40 | Perbandingan `assertScreenshot` streaming (baris per baris) | `runner.rs:367-369` | Host −20 MB untuk command itu *(g)* | Rendah | % kemiripan sama |
| 41 | Crop streaming untuk `cropOn` | `runner.rs:619-626`, `png.rs:12-25` | Host −8 hingga −10 MB untuk command itu *(g)* | Rendah | Crop sama piksel |
| 42 | Fallback wire dulu: saat wire tidak bisa konek, `adb start-server` sekali lalu coba lagi, bukan spawn per operasi | `android.rs:96-101,145-150,309-325` | W 120+ ms saat tidak ada server berjalan *(g)* | Rendah | Server berhenti: 2 proses di job |
| 43 | Fallback forward `tcp:0` lewat wire | `android.rs:267` | W ~60 ms saat port tetap terpakai *(g)* | Rendah | Fake server menggagalkan port tetap; tanpa proses anak |
| 44 | Instal `--app-file` lewat wire (`exec:cmd package install -S`) | `main.rs:744` | W ~60 ms per APK *(g)* | Rendah | Test `exec:` fake-server |
| 45 | Push `addMedia` lewat wire sync | `android_device.rs:515` | W ~60 ms per file *(g)* | Rendah | Seperti 8 |
| 46 | `--video`: start lewat shell wire, tarik lewat wire sync | `android_device.rs:562-569,579` | W ~120 ms per flow dengan `--video` *(g)* | Rendah | Proses job = 1 dengan `--video` |
| 47 | Polling boot emulator lewat shell wire | `android.rs:83` | W ~60 ms per detik boot *(g)* | Rendah | `--auto-start-emulator`: hanya emulator yang spawn |
| 48 | Agent: buang `String.format` dari escaper JSON | `Codec.java:140` | 0.1–0.5 MB kelas Formatter setelah terpicu *(g)* | Nol | `"\u0001"` ter-escape sama |
| 49 | Agent: buffer exec lebih kecil (chunk 16 KB, ukuran dari baca pertama) | `Shell.java:20-22` | Churn ~100 KB per exec *(g)* | Nol | Output `dumpsys package` tidak berubah |
| 50 | Agent: jalankan argv langsung saat tidak butuh fitur shell | `Shell.java`, `exec` callers | CPU device 2–5 ms per `sh` yang dihindari *(g)* | Nol/Rendah | Exit code dan output sama |
| 51 | Agent: batasi thread binder (`BinderInternal.setMaxThreads(4)`) | `Main.java` | 0.1–1 MB *(g)* | Rendah | `Threads:` setelah banjir event |
| 52 | Agent: opsi heap VM di baris `app_process` (pastikan berlaku) | `android.rs:246` | 1–5 MB jika efektif *(g)* | Rendah | Catat nilai efektif; `RssAnon` |
| 53 | Agent: buffer output socket 8 KB, bukan 64 KB | `Channel.java:65` | 56 KB | Nol | Test lulus |
| 54 | Agent: output dump lebih kecil (buang `"w"` per node, delta `"d"`) | `Tree.java:110`, `screen.rs` | Byte balasan 5–10% lebih sedikit untuk dibangun, dikirim, dan di-parse *(g)* | Rendah (kedua sisi berubah) | Test parse host; byte per dump |
| 55 | Agent: cache `Method` `clearCache` | `Tree.java:47` | Reflection per dump | Nol | Tidak berubah |
| 56 | Agent: cache lookup display | `Tree.java:34-42` | Reflection per poll `info` | Nol | Test rotasi |
| 57 | Agent: cache reflection Clipboard | `Pasteboard.java:34` | `getMethods()` per panggilan | Nol | Test clipboard |
| 58 | Agent: simpan dex tanpa kompresi (atau push `.dex` polos) | `build.rs:66-70`, `android.rs:246` | Puluhan KB private dirty | Nol | Agent start; `RssAnon` |
| 59 | Agent: tanpa alokasi per karakter di `type` | `Touch.java:156-159` | Kecil | Nol | Test mengetik non-BMP |
| 60 | Agent: JIT mati vs hidup, ukur | `android.rs:246` | ±2–4 MB, bisa memakan CPU *(g)* | Rendah | `RssAnon` dan `us` dump |
| 61 | Agent: turunkan nilai nice, ukur | `android.rs:246` | Menggeser CPU ke app *(g)*; bisa memperlambat langkah | Rendah | Frame time app vs latensi langkah |
| 62 | Delay-load `ws2_32.dll` di Windows | rustflags `/DELAYLOAD` | W −100 hingga −300 KB untuk `--version`/lint *(g)* | Rendah | Peak WS `--version` |
| 63 | Pangkas fitur clap (tanpa warna, tanpa saran) | `Cargo.toml:24` | RSS −40 hingga −80 KB, binary −36 hingga −55 KB *(m)* | Rendah (help polos) | Golden test `--help` |
| 64 | `Context::base` plus hanya intrinsic yang dibutuhkan prelude | `js.rs:30` | Hingga −40 KB per engine *(m)* | Rendah | Test JS |
| 65 | Ambang GC QuickJS 64 KB dan batas memori | `js.rs:29` | 0–200 KB di flow berat script *(g)* | Nol/Rendah | Loop alokasi tetap terbatas |
| 66 | Satu engine QuickJS per device, reset antar flow (atau buang sebelum berikutnya) | `main.rs:833` | 0–150 KB, ~1 ms per retry *(g)* | Rendah | Tidak ada `output` bocor antar percobaan |
| 67 | Batas build regex yang lebih murah | `select.rs:25` | 50–200 KB sementara *(g)* | Rendah | Test select |
| 68 | Pakai ulang satu buffer frame di `AgentClient` | `agent.rs:33,533-553` | High-water heap 0–150 KB; 2 alokasi per panggilan *(g)* | Nol | Test protokol |
| 69 | `BufReader` 64 KB → 8 KB | `agent.rs:49` | ~56 KB | Nol | p50 `latency` tidak berubah |
| 70 | Batasi arena glibc dan perbaiki ambang mmap (`mallopt`) | `main.rs` (Linux gnu) | 50–300 KB pada run device *(g)* | Rendah | `/usr/bin/time` pada flow device |
| 71 | Pinjam atau ambil base64 dari screenshot, bukan menyalin | `android_device.rs:439-443` | 0.3–1.5 MB pada jalur screenshot *(g)* | Rendah | Byte sama |
| 72 | Dekode base64 dan buang frame lebih dulu | `android_device.rs:439-443` | Hingga 1× ukuran PNG *(g)* | Nol | Seperti 71 |
| 73 | `find` hanya mengembalikan `Rect`; buang tree sebelum tap/settle | `runner.rs:731` | ~70–100 KB (satu tree) | Nol | Test runner |
| 74 | Balasan bertipe untuk `windows`, `settle`, `exec`; ambil array windows, bukan `.cloned()` | `android_device.rs:257-260,346-353` | <0.5 ms; 1–5 KB per poll | Nol | Test yang ada |
| 75 | Elemen menyimpan indeks window (atau `Rc<str>`), bukan `String` package masing-masing | `screen.rs:135` | 10–20 KB per baca; 156 alokasi *(m)* | Rendah | Test screen |
| 76 | `Box<str>` atau satu arena string per `ScreenTree` | `screen.rs` | 5–30 KB per baca *(g)* | Rendah | Test screen |
| 77 | `eq_ignore_ascii_case` ASCII / perbandingan tanpa alokasi di `Pattern::matches` | `select.rs:48,244` | 10–50 µs per poll; ~300 alokasi *(g)* | Nol | Test select |
| 78 | Hitung flag matchable dan label huruf kecil sekali per tree | `screen.rs:147`, `select.rs:253` | <0.1 ms | Nol | Test select |
| 79 | Lewati `devices()` saat `--device` atau `ANDROID_SERIAL` diset | `main.rs:459-480` | 0.1–0.3 ms, satu start-up Winsock lebih awal *(g)* | Rendah (kata-kata error) | Serial buruk tetap exit 2 |
| 80 | Lakukan forward di thread pemanggil; buang thread forward | `android.rs:234-237,264` | Satu thread, 0.05–0.1 ms W *(g)* | Nol | Test start agent |
| 81 | Kasus wire: baca baris ready dengan read timeout, tanpa thread reader | `android.rs:327-350` | Satu thread dan arena, 10–40 KB *(g)* | Rendah (tetap kuras) | Test start/restart agent |
| 82 | Stack 64 KB untuk thread helper yang tersisa | `android.rs:236,328` | 0–16 KB | Nol | Test start agent |
| 83 | Jalur retry menyimpan byte terserialisasi, bukan `req.clone()` | `android_device.rs:151-152` | <0.1 ms, <1 KB per panggilan | Nol | Test agent hilang |
| 84 | Lewati kerja `flush()` di `Drop` saat tidak ada yang tertunda | `android_device.rs:62` | Teardown ~0.3 ms *(g)* | Nol | Trace siklus |
| 85 | `runShell`: wait blocking dengan timeout, bukan `try_wait` setiap 10 ms | `runner.rs:1041-1050` | ~1 ms per detik command *(g)* | Nol | Test runShell |
| 86 | `tap_when_uncovered` dan `set_orientation` memakai wait agent (6/7) | `runner.rs:816-840`, `android_device.rs:454-464` | Kecil; 0 di bench | Rendah | Hitungan FakeDevice |
| 87 | Hitung hash jar dan nama remote di `build.rs` | `android.rs:231` | ~15 µs per start | Nol | Unit test nama |
| 88 | stdout ter-buffer dan terkunci untuk live view | `main.rs:669-671` | ~0.05 ms per langkah *(g)* | Nol | Test output CLI |
| 89 | Jangan `format!` baris langkah yang tidak akan dicetak | `main.rs` `Ui::step` | Hanya churn | Nol | Golden test output |
| 90 | Pindahkan flow ke antrean, bukan menyalin | `main.rs:795-802` | Beberapa KB per flow | Nol | Test sharding |
| 91 | Cache sub-flow yang di-parse di dalam `repeat` | `runner.rs:552-556` | ~40 µs per iterasi; 0 di bench | Nol | Test jumlah parse |
| 92 | `--continuous`: notifikasi perubahan OS atau interval lebih panjang | `main.rs:690-697` | Hanya CPU idle | Nol | Unit test deteksi perubahan |
| 93 | `opt-level = "s"` per package untuk dependensi dingin (rquickjs-sys, clap_builder, unsafe-libyaml, regex-syntax, png) | `Cargo.toml` profile | Binary −300 hingga −600 KB *(g)*, ~0 RSS | Nol (periksa timing) | Ukuran; timing bench |
| 94 | Satu `miniz_oxide` (png 0.18 atau flate2 yang cocok) | `Cargo.toml:22` | Binary −50 hingga −120 KB *(g)* | Rendah | `cargo tree -d`; test image |
| 95 | Buang dependensi `regex` langsung (matcher glob kecil) | `Cargo.toml:21`, `workspace.rs:58-79` | Binary −20 hingga −80 KB *(g)* | Rendah | Test glob |
| 96 | `-C force-unwind-tables=no` (panic=abort sudah aktif) | rustflags | Binary −250 KB, ~0 RSS | Rendah (backtrace lebih buruk) | `size -A` |
| 97 | Pengumpulan env `MAESTRO_*` lazy | `main.rs` | <1 KB | Nol | Test |
| 98 | Laporan `--format` dibangun sekali dari hasil di memori | `main.rs:909` | Hanya dengan `--format` | Nol | Test laporan |
| 99 | Build id mati, teks panic lebih pendek | linker flags | Binary −5 hingga −20 KB | Nol | Ukuran |
| 100 | `http.*`: satu curl per script, atau klien Rust kecil di balik feature | `js.rs:166-209` | CPU W 20–40 ms per request *(g)*; 0 di bench | Rendah/Menengah (dependensi TLS) | Test http JS terhadap server lokal |

## Diperiksa dan ditinggalkan

- **`timeBeginPeriod` untuk CPU:** tidak ada perubahan CPU job yang terukur (masih layak
  dibatasi, lihat 15, untuk memori dan timer seluruh mesin).
- **Fast path pattern literal untuk CPU:** di bawah 1 M siklus di tempat, karena pattern
  sudah di-cache per thread. Tetap ada di daftar (13) untuk memori.
- **`opt-level = "s"` untuk seluruh binary:** ukuran −22%, tanpa keuntungan RSS.
- **Node agent `recycle()`, `KeyCharacterMap`, map `sources`:** sudah baik (`recycle` adalah
  no-op di API 33+, map di-cache, `sources` dibersihkan di setiap mark).
- **Bukan risiko rendah:** membuang `FLAG_INCLUDE_NOT_IMPORTANT_VIEWS`, `notificationTimeout`
  bukan nol, precompile agent dengan `dex2oat`, panggilan service in-process sebagai ganti
  exec, mengeluarkan window status bar dan nav bar dari dump.
