# Benchmark

[English](benchmark.md) | [Bahasa Indonesia](benchmark.id.md)

`miniestro-bench` membandingkan miniestro, speedrun dan Maestro pada scenario yang sama dan device
yang sama, lalu memberikan medal: gold, silver dan bronze per metric, gaya Olimpiade. Hasil
yang selisihnya dalam 2% satu sama lain dianggap seri (keduanya mendapat medal lebih tinggi;
peringkat berikutnya dilewati). Tool yang tidak punya nilai untuk sebuah metric (tidak
mendukungnya, atau gagal lebih dari separuh run-nya) tidak mendapat medal untuk metric itu.

Harness-nya adalah `crates/miniestro-bench`. Flow-nya ada di `bench/`, field yang dinilai
tercantum di bawah, dan satu run berakhir dengan file hasil JSON yang diubah
`miniestro-bench report` menjadi halaman HTML mandiri.

## Contents

- [Metrics](#metrics)
- [Scenarios](#scenarios)
- [Fairness](#fairness)
- [On GitHub Actions, per platform](#on-github-actions-per-platform)
- [Results](#results)
- [Where each tool runs on the reference machine](#where-each-tool-runs-on-the-reference-machine-windows-11)
- [Running it](#running-it)

## Metrics

| Group | Metric | Better | What it measures |
|---|---|---|---|
| Start-up | Install size | lower | Byte di disk yang dibutuhkan untuk mengendalikan Android: binary, plus folder `lib` milik Maestro (bukan Java runtime yang dibutuhkannya). |
| Start-up | CLI start | lower | Median wall time `--version` (10 run): seberapa berat binary saat start. |
| Start-up | Invalid flow reported | lower | Wall time untuk menolak flow dengan perintah tak dikenal. Tool yang keluar dengan kode 0 untuk kasus ini tidak mendapat nilai: CI akan menyebut run itu hijau. |
| Start-up | One-command flow | lower | Wall time flow dengan satu `pressKey: Home`: start agent, koneksi, satu perintah, teardown. |
| Execution | App launch, Navigation, Scroll to element, Text input, Assertion burst, Repeated taps | lower | Median wall time dari run lulus tool untuk tiap scenario, dari awal perintah sampai exit-nya. |
| Execution | Whole suite | lower | Jumlah dari median tiap scenario (hanya untuk tool yang punya nilai untuk semuanya). |
| Resources | Peak host memory | lower | Median dari peak memory per run proses utama tool. |
| Resources | Host CPU time | lower | Jumlah atas scenario dari median CPU time (user + kernel) tool dan setiap proses yang dijalankannya. Di Linux harness adalah child subreaper, jadi proses yang di-orphan tool juga dihitung, dalam CPU time dan, bila proses itu yang terbesar, dalam peak memory; proses yang masih berjalan 5 s setelah tool keluar akan dihentikan. macOS tidak punya subreaper: orphan di sana tidak dihitung. |
| Resources | Peak device agent memory | lower | Median dari resident memory tertinggi per run dari proses tool di device, disampel tiap 0.5 s. |
| Reliability | Runs passed | higher | Bagian dari seluruh run device yang lulus. |
| Reliability | Run-to-run variation | lower | Rata-rata coefficient of variation wall time atas scenario di mana setiap tool di field punya tiga run lulus atau lebih, sehingga setiap tool dirata-ratakan atas scenario yang sama (tidak ada baris bila tidak ada). Report menampilkan mean standard deviation tiap tool dalam ms atas scenario yang sama di sebelahnya (`4.0% (SD 15 ms)`): alat bantu baca, bukan ajang medal. |
| Speedrun Bench app | One per flow, Whole app suite, App flows passed | lower (passed: higher) | Wall time tiap flow dari app benchmark milik speedrun (lihat di bawah), jumlahnya (hanya untuk tool yang lulus setiap flow), dan bagian run flow yang lulus. |
| Tester Army mobile benchmark | One per flow, Whole app suite, App flows passed | lower (passed: higher) | Sama, untuk app mobile benchmark milik Tester Army (lihat di bawah). |
| Features | One per feature in `bench/features.json` where the tools differ | higher | Fitur yang didukung semua tool dengan cara yang sama tidak memberi medal. Dukungan penuh mengalahkan dukungan sebagian; tanpa dukungan tidak menang apa pun. Tiap kategori juga menampilkan skor (didukung 1, sebagian ½) dan jumlah medal-nya. |

## Scenarios

`bench/flows/*.yaml`, file yang sama untuk setiap tool, terhadap app Settings Android (di
setiap image emulator, jadi siapa pun bisa menjalankan ulang):

- `launch`: cold start, lalu satu assertion.
- `navigate`: tiga layar satu level ke bawah lalu kembali.
- `scroll`: `scrollUntilVisible` ke dasar daftar, masuk ke satu layar, lalu kembali ke atas.
- `input`: ketik ke field pencarian, hapus, ketik lagi, sembunyikan keyboard.
- `assertions`: lima belas pemeriksaan satu layar, dengan selector regex, id dan relatif.
- `taps`: masuk dan keluar satu layar lima kali dengan `repeat`.
- `trivial`: satu perintah: overhead start-up.
- `invalid`: perintah tak dikenal: deteksi error.

### Speedrun Bench app

`--scenarios app` menjalankan setiap flow app benchmark milik speedrun
([`bench/app`](https://github.com/hubastard/speedrun/tree/main/bench/app)) sebagai `app/<flow>`:
app React Native yang dibuat agar sulit diuji (layar yang tidak pernah berhenti bergerak,
popup, daftar yang memuat saat di-scroll, keypad kustom, layar Jetpack Compose). Flow-nya
adalah flow Maestro, jadi setiap tool menjalankannya. Penyiapan:

```sh
git -C ../speedrun checkout v0.2.11      # the checkout next to this repository
gh release download bench-app -R hubastard/speedrun -p 'speedrun-bench-<hash>.apk'
adb install -r speedrun-bench-<hash>.apk # <hash>: `bench/app/bench.sh hash` in that checkout
```

`MINIESTRO_BENCH_APP_FLOWS` menunjuk folder flow lain. Maestro butuh sekitar 45 menit untuk
suite ini (lebih dari 20 menit di flow dengan layar yang tidak pernah berhenti bergerak),
jadi jalankan app dengan satu iterasi: `--scenarios app --iterations 1`.

### Tester Army mobile benchmark

`--scenarios tam` menjalankan `bench/tam-flows` sebagai `tam/<flow>`: scenario benchmark
mobile Tester Army (`apps/mobile-benchmark` di
[tester-army/e2e](https://github.com/tester-army/e2e)), app Expo dengan permukaan yang sulit
diotomasi (accessibility tree yang digabung dan disembunyikan, alert native di atas modal,
keyboard di atas tombol submit, daftar virtual, WebView, dialog izin sistem). Setiap tool
menjalankannya. Scenario Apple Pay (khusus iOS) dan scenario Stripe (detail kartu di payment
sheet langsung) tidak dijalankan. Tap berdasarkan posisi memakai persentase bulat layar,
karena Maestro dan speedrun tidak menerima desimal.

## Fairness

- Sebelum setiap run device direset ke keadaan yang sama: agent tes setiap tool yang dikenal
  dihentikan, apa pun tool yang dicakup run (agent yang tertinggal dari run sebelumnya
  memegang koneksi UiAutomation dan memblokir yang lain), forward adb dihapus, data Settings
  dibersihkan (kalau tidak, Android membuka lagi Settings di layar terakhir yang dikunjungi),
  animasi kembali ke default (miniestro dan speedrun mematikannya; Maestro tidak), portrait, mode
  terang, home screen.
- Setiap tool menjalankan setiap scenario sekali tanpa pencatatan lebih dulu (instal agent,
  cache file), lalu run yang dicatat. Di Android tool bergiliran dalam tiap iterasi sehingga
  drift tersebar di antara mereka. Di iOS setiap tool menjalankan warm-up dan run tercatatnya
  sebagai satu blok, setelah agent setiap tool dihentikan (lihat *Agents between runs* di
  bawah).
- Tool tidak pernah diukur sendiri melawan tool lain yang diukur bersama: rerun mencakup
  setiap tool, jadi semuanya melihat keadaan device yang sama (layar Apps Android
  mencantumkan app yang baru dibuka hanya setelah ada app yang dibuka) dan timing yang sama.
- Setiap tool mengendalikan emulator yang sama lewat server adb yang sama.
- Hasil terakumulasi antar run benchmark (`--merge-into`). speedrun dan Maestro menyimpan
  setiap batch yang dicatat pada versi mereka saat ini dan dinilai berdasarkan yang terbaik:
  per scenario, batch dengan median tercepat, dan median memory serta CPU terendah dari
  batch mana pun. miniestro dinilai hanya pada batch terbarunya, jadi regresi miniestro langsung
  terlihat. Versi baru dari pesaing membuang batch lamanya.

## On GitHub Actions, per platform

Hasil berasal dari workflow berikut, masing-masing dijalankan manual (`workflow_dispatch`), jadi
siapa pun bisa menjalankannya ulang di mesin yang sama:

| Workflow | Field | Device | Tools |
|---|---|---|---|
| `android-bench.yml` | Android (runner Linux) | emulator Android 16 di KVM, `ubuntu-latest` | ketiganya, native |
| `android-bench-windows.yml` | Android (runner Windows) | emulator Android 16 di WHPX, `windows-latest` | miniestro (build Windows native-nya; build Linux-nya juga berjalan, di WSL, sebagai suplemen yang tidak dinilai) dan Maestro secara native, speedrun di WSL |
| `ios-bench.yml` | iOS (runner macOS) | simulator iPhone (iOS terbaru di image), `macos-15` | ketiganya, masing-masing dalam blok sendiri |

Setiap workflow menjalankan satu job per grup scenario (scenario Settings bersama-sama, lalu
tiap flow app sendiri-sendiri, atau dua atau tiga yang pendek bersama-sama), setiap job di
device yang baru di-boot sendiri dengan setiap tool bergiliran di atasnya, sehingga
perbandingan tidak pernah melintasi dua mesin. Job terlama mulai lebih dulu, berdasarkan
menit tiap grup pada run penuh terakhir (`bench/ci/minutes-*.txt`), dan folder debug run
miniestro yang gagal disimpan bersama output job, selama seminggu. Di iOS, run yang gagal
diikuti reboot simulator dan warm-up tool tanpa pencatatan, sehingga tidak ada yang
tertinggal darinya (system prompt) yang sampai ke run berikutnya, milik tool mana pun. Job
terakhir menggabungkan hasil job-job itu (`miniestro-bench merge`) dan merender report.
`miniestro-bench readme --field
"<name>=<results.json>"...` lalu menulis tabel medal dan grafik per field ke
`docs/bench/`.

**Setiap field dinilai terpisah.** Metric performa adalah ajang medal tersendiri di tiap
field (Android di runner Linux, Android di runner Windows, iOS di Mac), jadi tool yang menang
di satu platform dan tidak di platform lain akan terlihat. Ke-56 event fitur dihitung sekali.
Grafik menunjukkan waktu tiap tool terhadap waktu miniestro: rata-rata geometrik, atas scenario
yang dilalui keduanya, dari waktu tool dibagi waktu miniestro.

Apa yang dilewati sebuah field, dan alasannya (report menyebutkannya di bawah tiap field,
dari `MINIESTRO_BENCH_NOT_MEASURED` run itu):

- **speedrun di runner Windows.** speedrun hanya untuk POSIX, jadi di Windows ia berjalan di
  WSL. Kernel WSL 1 tidak bisa menjalankannya ("Flow directories do not contain any Flow
  files", bahkan untuk flow di filesystem WSL sendiri); WSL 2 bisa, tetapi networking
  mirrored-nya tidak tersedia di runner ini (`ConfigureNetworking 0x803b0015`), dan tanpanya
  WSL 2 tidak bisa mencapai port yang diteruskan server adb Windows ke agent on-device tiap
  tool.
- **Scenario Settings iOS** adalah flow tersendiri (`bench/flows-ios`), terhadap app Settings
  iOS; iOS tidak punya tombol Back, jadi mereka kembali dengan swipe dari tepi kiri layar,
  yang bisa dilakukan setiap tool. Simulator tidak punya VoiceOver, jadi Accessibility
  diperiksa dari apa yang memang ditampilkannya.
- **Agent antar run.** Reset Android menghentikan agent on-device setiap tool sebelum tiap
  run. Di iOS agent sebuah tool adalah runner XCTest, yang dibiarkan hidup antar run (milik
  speedrun dan miniestro begitu; memulai satu lewat xcodebuild butuh hampir setengah menit), dan
  runner yang idle memperlambat tool yang berjalan berikutnya (navigasi miniestro butuh 27.6 s
  dengan runner speedrun hidup di sebelahnya, 21.1 s tanpanya). Jadi di iOS setiap tool
  berjalan sebagai satu blok: setiap host `xcodebuild
  test-without-building` dihentikan lebih dulu (host meluncurkan ulang runner yang berhenti),
  lalu setiap runner di simulator, lalu warm-up tool memulai agent-nya sendiri dan run
  tercatatnya menyusul. Reset iOS antar run membersihkan state app dan membiarkan agent tool
  yang sedang berjalan tetap hidup, seperti yang dilihat penggunanya pada tes keduanya.

Emulator CI menggambar secara software (SwiftShader), jadi waktunya lebih lambat daripada
desktop dengan GPU, dan runner adalah mesin bersama: waktu absolut bervariasi antar run,
variasinya peringkat jauh lebih kecil.

## Results

Dua field di bawah ini sudah dijalankan di sini: web desktop dan Android, masing-masing di runner
Linux GitHub pada 2026-12-11, dari `web-bench.yml` (`systems=linux`, `fields=desktop`,
`iterations=3`, [run 48706323125](https://github.com/panicDev/miniestro/actions/runs/48706323125)) dan
`android-bench.yml` (`iterations=3`, [run 48713174351](https://github.com/panicDev/miniestro/actions/runs/48713174351)).
Artifact masing-masing run adalah JSON dan laporan HTML-nya (`web-report-desktop-linux`,
`android-report`); tabel dan grafiknya ada di bagian [Benchmark](../README.id.md#benchmark) pada
README dan di `docs/bench/`.

### Web desktop

| Metrik | miniestro | Maestro |
|---|---:|---:|
| Ukuran install | 3.1 MB | 396.3 MB |
| Start CLI (`--version`) | 1 ms | 1,304 ms |
| Memori puncak host | 227.5 MB | 301.3 MB |
| Waktu CPU host, seluruh suite | 23.94 s | 703.73 s |
| Flow lulus | 100% (34 dari 34) | 59% (20 dari 34) |
| Median waktu per flow, 20 yang sama-sama lulus | 0.44 s | 13.33 s |

Maestro menang di satu event yang tidak diambil miniestro, variasi antar-run (0.8% berbanding 2.4%):
run-nya cukup panjang sehingga biaya tetap seperti memuat halaman hanya menggeser mediannya
sedikit. Di 20 flow yang sama-sama lulus, Maestro 26.8 kali lebih lambat (rata-rata geometrik
dari rasio per flow).

Mode web Maestro masih beta, dan 14 dari 34 flow gagal di situ, jadi ia tidak dapat medali untuk
skenario tersebut dan jumlah suite tidak memasukkannya:

| Sebab | Flow |
|---|---|
| Elemen tidak ditemukan (selector yang dipakai flow berhasil di miniestro) | `async_states`, `iframe_form`, `new_tab_flow`, `otp_auto_advance`, `shadow_dom_form`, `stale_dom`, `gift_card_purchase` |
| `scrollUntilVisible` tidak sampai ke elemen | `control_inventory`, `infinite_scroll`, `sticky_chrome`, `virtualized_table` |
| Tidak ada double tap, dan tidak ada penanganan dialog native, di mode web-nya | `deferred_dialog`, `native_dialogs` |
| Tidak ada penekanan tombol (`Press Tab key`) | `onboarding_wizard` |

speedrun tidak ada di field web: ia hanya menggerakkan Android dan iOS.

### Android

Ketiga tool jalan, di satu emulator: Android 16 (API 36), x86_64, GPU software.

| Metrik | miniestro | speedrun | Maestro |
|---|---:|---:|---:|
| Ukuran install | **2.6 MB** | 3.7 MB | 396.3 MB |
| Start CLI (`--version`) | **1 ms** | 1 ms | 1,332 ms |
| Flow invalid dilaporkan | **1 ms** | 2 ms | 2,311 ms |
| Flow satu perintah (connect dan run) | **0.53 s** | 1.14 s | 13.62 s |
| App launch | **1.67 s** | 2.01 s | 16.54 s |
| Scroll ke elemen | **3.48 s** | 3.99 s | 27.32 s |
| Input teks | **4.86 s** | 6.49 s | 42.85 s |
| Assertion burst | **1.70 s** | 2.47 s | 18.71 s |
| Tap berulang | **7.22 s** | 7.58 s | 47.86 s |
| Memori puncak host | **2.0 MB** | 5.4 MB | 661.5 MB |
| Waktu CPU host, seluruh suite | **0.04 s** | 1.65 s | 122.79 s |
| Memori puncak agent di device | **133.3 MB** | 147.7 MB | 160.3 MB |
| Run lulus | **98%** (156/160) | 96% (153/160) | 84% (134/160) |
| Variasi antar-run | 4.1% (SD 137 ms) | 4.0% (SD 169 ms) | **2.6%** (SD 771 ms) |
| Flow app lulus (app speedrun) | **98%** | 93% | 65% |
| Flow Tester Army lulus | **100%** | **100%** | 97% |

miniestro mengambil 59 dari 62 gold, speedrun 2 dan Maestro 2 (start CLI seri: keduanya 1 ms, jadi
keduanya gold). 56 silver speedrun adalah selisih di bawah satu detik: di tiap metrik ia dekat
dengan miniestro, dan di flow app serta Tester Army keduanya berselisih sekitar satu detik per flow.

Dua baris terbaca `—` untuk semua tool. `navigate` gagal 3 dari 3 run di ketiganya, jadi tidak
dapat nilai: Settings Android 16 tidak lagi menampilkan "Recently opened apps", yang di-assert
flow itu (di miniestro, `Element not found: "Recently opened apps"`, setelah tap ke Apps berhasil).
Jumlah "Whole suite" membuang skenario yang gagal untuk tool yang gagal, jadi baris itu juga
kosong. Baris `Runs passed` hanya menghitung delapan skenario Settings (24 run per tool), dan di
situlah ketiganya sama-sama 87.5%: kegagalan `navigate` yang sama, tanpa yang lain. Kalau semua
flow app dan Tester Army dihitung, miniestro lulus 156 dari 160 run, speedrun 153, Maestro 134. Di
miniestro hanya `app/onboarding` yang tidak pernah lulus; di speedrun `app/inputs` dan `app/profile`;
di Maestro `app/cart`, `app/drag`, `app/feed`, `app/inputs`, `app/native`, `app/onboarding`,
`app/shop_checkout` dan `tam/sticky_chrome_target`.

Field Windows (`android-bench-windows.yml`) dan iOS (`ios-bench.yml`) belum dijalankan di sini.
Itu butuh runner WHPX atau macOS dan memakan waktu berjam-jam. Jalankan dengan cara yang sama dan
perintah yang sama menulis tabelnya.

## Where each tool runs on the reference machine (Windows 11)

speedrun hanya untuk macOS/Linux, jadi ia berjalan di WSL 2. Build Linux miniestro juga berjalan
di sana, sehingga keduanya dibandingkan setara (OS sama, pengukuran sama: GNU time di dalam
Linux, yang tidak menghitung start-up wsl.exe). Maestro dan miniestro berjalan native di Windows.
Run native diukur lewat process handle Windows (peak working set) dan job object (CPU time
seluruh process tree). Report menambahkan build Windows native miniestro melawan Maestro sebagai
suplemen, di luar tabel medal.

## Running it

Prasyarat di mesin referensi:
- emulator (`emulator-5554`);
- distribusi WSL (`MiniestroUbuntu`) dengan GNU time, adb Linux dengan versi sama seperti adb
  Windows (yang bicara ke server Windows), serta speedrun (v0.2.11) dan build Linux miniestro di
  bawah `/opt/bench`;
- Maestro 2.12.1 yang diekstrak ke `bench/tools/maestro-2.12.1` (file `maestro.zip` dari
  rilis `cli-2.12.1`-nya; `MAESTRO_HOME` menunjuk lokasi lain) dan Java 17 runtime di `PATH`.
  Harness memulai JVM-nya langsung, seperti `maestro.bat`, jadi proses yang diukur adalah
  proses Maestro;

Build kedua binary miniestro lebih dulu, dengan `sh bench/build.sh`:
- Ia membangun rilis Windows native, yang sekaligus membangun agent.
- Ia menyalin jar agent itu ke `bench/tools/miniestro-agent.jar`.
- Ia membangun rilis Linux di WSL dengan jar yang sama ke `/opt/bench/miniestro`. Build itu
  di-link statis terhadap musl, non-PIE, dan dibersihkan dari unwind table dan note. Ia butuh
  `musl-tools` dan `lld` di distribusi (lihat `docs/install-size-backlog.md`).
- Ia memeriksa binary Linux terhadap anggaran ukurannya (`crates/miniestro/tests/size.rs`).
- Set `MINIESTRO_BENCH_WSL` bila distribusinya memakai nama lain.

```sh
sh bench/build.sh
target/release/miniestro-bench run --iterations 5 --out bench/results/results.json
target/release/miniestro-bench report bench/results/results.json --out report/index.html --no-readme
```

`--tools miniestro,speedrun` dan `--scenarios navigate,scroll` mempersempit sebuah run.
`--version` diukur tersendiri, jadi ia bukan scenario.

`report` menulis halaman HTML mandiri, dan secara default juga menulis ulang bagian hasil
`README.md`: tabel medal dan setiap metric, pemenangnya ditebalkan. Bagian itu berada di
antara penanda `<!-- benchmark:start -->` dan `<!-- benchmark:end -->` bila file memilikinya,
kalau tidak ia diletakkan sebelum heading `## License`. `--readme <path>` menunjuk file lain.

Tabel di README ditulis oleh `miniestro-bench readme`, yang juga menggambar satu grafik per field ke
`docs/bench/`:

```sh
target/harness/miniestro-bench readme --field "Web (desktop, Chrome, Linux runner)=web-desktop-linux.json" \
  --charts docs/bench --readme README.md --section web
```

Ia hanya menulis ulang blok `<!-- benchmark-<section>:start -->` dan
`<!-- benchmark-<section>:end -->`, jadi satu field bisa ditambahkan tanpa menyentuh yang lain.
`--no-readme` pada `report` menjauhkannya dari README, dan itu yang dipakai workflow: JSON dan
HTML-nya diterbitkan sebagai artifact.

Penjaga agar yang diukur bukan build yang salah:
- **Build terbaru:** `miniestro-windows` menjalankan `target/*/release/miniestro.exe` yang paling
  baru dibangun, atau `MINIESTRO_WINDOWS_BIN` bila itu di-set.
- **Agent sama:** run ditolak bila build miniestro menyebut agent yang berbeda di `--version`.
  Build dengan agent berbeda saling menghapus jar agent di device dan mendorong jar miliknya
  sendiri pada setiap run.
- **Tanpa proses anak:** setiap run native mencatat berapa proses yang dimulainya. Run miniestro
  yang memulai lebih dari dirinya sendiri ditandai di output progres.
