# miniestro

[English](README.md) | [Bahasa Indonesia](README.id.md)

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-2021-orange.svg?logo=rust)](https://www.rust-lang.org)

Runner test end-to-end yang kompatibel dengan Maestro untuk Android, iOS dan web, dalam satu binary Rust.

Arahkan ke flow yang sudah ada. miniestro menjalankan YAML Maestro tanpa perubahan, jadi suite yang
ditulis untuk Maestro berjalan di sini tanpa ditulis ulang, di device, simulator, atau browser.

- **Satu binary, tidak ada yang perlu diinstal di sampingnya.** Agent Android dikompilasi ke
  dalamnya dan didorong ke device saat run time. Tanpa JVM, tanpa Node, tanpa plugin Gradle,
  tanpa perubahan pada app yang diuji.
- **Menunggu app stabil, bukan menunggu timer.** Satu step selesai saat event accessibility
  berhenti dan main thread serta tree stabil, jadi device lambat tidak menggagalkan suite dan
  device cepat tidak menunggu tanpa alasan.
- **Membaca accessibility tree, bukan screenshot.** Selector mencocokkan apa yang dilihat screen
  reader. Di iOS, saat tree tidak punya apa-apa, miniestro membaca teks yang digambar di layar, dan
  menemukan simbol tunggal, misalnya panah di dalam label gabungan, di tempat ia digambar.

```yaml
appId: com.example.app
---
- launchApp
- tapOn: "Sign in"
- inputText: "user@example.com"
- tapOn: "Continue"
- assertVisible: "Welcome"
```

```sh
miniestro test flows/                              # a folder, as `maestro test` takes it
miniestro test login.yaml -e PASSWORD=secret --format junit --output report.xml
miniestro --device emulator-5554,emulator-5556 test flows/ --shard-split 2
miniestro lint flows/                              # check flows without a device
miniestro hierarchy                                # what is on screen now
miniestro --platform web test web-flows/           # headless Chrome (`url:` in the flow)
miniestro --platform ios test flows/               # an iOS simulator, on a Mac
```

## Kenapa Dinamai miniestro?

Nama ini dipilih karena satu kata sudah cukup menjelaskan fungsi tool ini:

- **Pengganti Maestro yang kompatibel.** Flow YAML yang sudah ditulis untuk Maestro bisa dijalankan
  tanpa diubah. Bagian estro mengingatkan ke Maestro, jadi tim langsung paham bahwa tool ini
  membaca format yang sama.
- **Versi yang lebih ringan.** Bagian mini menggambarkan keunggulan utamanya: satu binary kecil
  tanpa JVM, memori hemat, dan start cepat. Cocok untuk laptop developer maupun CI.
- **Tidak membingungkan di satu mesin.** Binary bernama miniestro, jadi bisa dipasang berdampingan
  dengan maestro asli tanpa bentrok, dan mudah dibedakan di script maupun pipeline.
- **Jelas bahwa ini project internal.** Nama "Maestro" tidak dipakai persis, sehingga tidak
  terkesan sebagai produk resmi mobile.dev.

miniestro adalah project internal dan tidak berafiliasi dengan Maestro atau mobile.dev. "Maestro"
dipakai di sini hanya untuk menyebut kompatibilitas format flow.

## Yang didukung

Format flow Maestro: tap, teks, swipe, scroll, assertion, kontrol app, link, key, clipboard,
screenshot dan assertion visual, rekaman, lokasi, orientasi, permission, media, dark mode,
`runFlow`, `repeat`, `retry`, script. Ditambah ekstensi maestro-runner `wait`, `runShell`,
`dragAndDrop`, `openNotifications`, `acceptAlert`, `dismissAlert`, dan `else` milik
maestro-runner.

Selector: regex teks dan id dengan sintaks penuh, index, state, posisi relatif, hierarchy, size,
trait. Ekspresi JavaScript `${...}` berjalan di QuickJS dengan `http` (termasuk multipart form),
`faker` dan `require()`. `config.yaml` mendukung glob, tag dan urutan eksekusi.
Report: JUnit, HTML, JSON, Allure. Juga video, variabel yang disamarkan di report, sharding antar
device, dan restart agent device jika mati di tengah run.

| Platform | Cara dijalankan |
|---|---|
| Android | Device dan emulator, melalui agent Java di device (tanpa Gradle, tanpa instal app) |
| iOS | Simulator, melalui bundle XCUITest yang di-build saat pertama dipakai. Butuh Mac dengan Xcode |
| Web | Chrome lewat DevTools Protocol, headless kecuali `--headed`. Firefox lewat WebDriver BiDi |

Di iOS, simulator tidak punya mode pesawat, tidak punya tombol Back, tidak punya tombol volume,
dan tidak bisa mengatur permission kamera atau notifikasi: itu urusan app untuk meminta, seperti
di Maestro. Di web, flow menyebut halamannya dengan `url:` di tempat flow ponsel memakai
`appId:`; `--emulate pixel-7` memberi halaman ukuran, sentuhan dan user agent ponsel.

Instance apksim adalah satu app yang sudah menjalankan APK-nya: tap, swipe, tombol, teks, tree
layar dari accessibility, screenshot, permission, dan `appearance` lewat kanal kontrolnya; app
yang dilayani instance adalah satu-satunya yang bisa `launchApp` restart, dan menghapus data app
adalah `ctl.py erase` di luar kanal.

## Perintah

| Perintah | Fungsinya |
|---|---|
| `miniestro test <paths>` | Jalankan flow dari file atau folder |
| `miniestro lint <paths>` | Parse dan periksa flow tanpa device |
| `miniestro devices` | Daftar device yang terhubung |
| `miniestro hierarchy` | Cetak accessibility tree dari yang ada di layar |
| `miniestro screenshot [path]` | Simpan yang ada di layar |
| `miniestro doctor` | Periksa toolchain: adb, JDK, SDK, emulator, Chrome |
| `miniestro latency` | Ukur round trip agent |
| `miniestro skills [--print]` | Instal file skill AI (`SKILL.md`) untuk agent |
| `miniestro mcp` | Sajikan antarmuka MCP |
| `miniestro session start/log/save/clear/stop/serve` | Kendalikan app satu perintah sekaligus, lalu simpan yang berhasil sebagai flow |
| `miniestro look`, `miniestro do` | Baca layar, jalankan perintah ad-hoc di sesi live |

Flag global diletakkan sebelum atau sesudah perintah: `--device`, `--platform`,
`--auto-start-emulator`, `--start-emulator`, `--headed`, `--emulate`.
`miniestro test` juga menerima `-e/--env`, `--env-file`, `--include-tags`, `--exclude-tags`,
`--format`, `--output`, `--config`, `--retries`, `--shard-split`, `--shard-all`, `--app-file`,
`--video`, `--continuous`, `--find-timeout`, `--slow-mo`, `--debug-output`,
`--update-screenshots`, `--failed`.

`--failed` menjalankan ulang hanya flow yang gagal pada run terakhir, tercatat di
`~/.miniestro/last-failed.json`, jadi perbaikan diuji tepat pada yang tadi rusak.

`--slow-mo MS` menunggu selama itu sebelum setiap perintah, untuk mengamati jalannya run
atau menemani perangkat yang lambat. `slowMo: MS` di `config.yaml` melakukan hal yang sama.
Nilai bawaan 0 membiarkan tempo mengikuti app.

## Struktur repository

| Path | Isinya |
|---|---|
| `crates/miniestro` | Runner dan CLI: parsing flow, pencocokan selector, trait `Device` dan back end-nya, JavaScript, report, session, MCP |
| `crates/miniestro-bench` | Harness benchmark: menjalankan flow yang sama dengan tiap tool dan merender report medali |
| `crates/miniestro-hotpaths` | Micro-benchmark sisi host (divan, di bawah CodSpeed) |
| `agent/android` | Agent device Java, dikompilasi oleh `build.rs` dengan `javac` + `d8` dan ditanam di binary |
| `agent/ios` | Agent XCUITest dan app fixture, dihasilkan dari `project.yml` dengan XcodeGen |
| `bench` | Korpus flow (`flows`, `flows-ios`, `tam-flows`, `web-flows`), `features.json`, dan skrip shell CI |
| `docs` | Metodologi benchmark dan backlog performa |

Agent Android berjalan sebagai user shell lewat `app_process`, membaca accessibility tree tiap
window lewat `UiAutomation` tersembunyi, menyuntikkan input langsung ke input manager, dan
memutuskan UI sudah stabil dari event accessibility yang berhenti, probe idle main thread, dan
pengecekan tree stabil. Host berbicara dengannya lewat satu koneksi TCP melalui `adb forward`,
dalam JSON dengan prefix panjang, setelah token per run. Web tidak punya agent: miniestro
mengendalikan Chrome lewat CDP dengan klien WebSocket-nya sendiri.

## Build

Rust, JDK (17+) dan Android SDK (`ANDROID_HOME`, dengan platform dan build-tools):

```sh
cargo build --release          # target/release/miniestro, agent included
```

Tanpa JDK atau SDK, binary tetap di-build tanpa agent dan menolak device Android.
`MINIESTRO_AGENT_JAR=<path>` menanam agent yang di-build di tempat lain, untuk cross build.

Untuk iOS tidak ada tambahan saat build. Di Mac dengan Xcode, run `--platform ios` pertama akan
build agent untuk simulator (sekitar satu menit) ke `~/Library/Caches/miniestro` dan menyimpannya
sampai agent berubah. `MINIESTRO_IOS_AGENT=<path>` memakai agent yang di-build di tempat lain.

## Test

```sh
cargo test --workspace                                              # no device needed
MINIESTRO_DEVICE=emulator-5554 cargo test -p miniestro -- --test-threads=1   # also on a device
MINIESTRO_WEB=1 cargo test -p miniestro --test device_web                   # real headless Chrome
```

Sebagian besar test tidak butuh device: runner berjalan terhadap `FakeDevice` yang diskrip
(`crates/miniestro/src/testing.rs`), parser dan selector terhadap literal. Test yang butuh device
atau emulator lolos begitu saja kecuali `MINIESTRO_DEVICE` menyebutkan satu. Test device iOS butuh
simulator yang sudah boot dengan app fixture terpasang. `MINIESTRO_DEBUG=1` melacak tiap panggilan
agent beserta waktunya.

Setiap perubahan test dulu: test yang gagal, lalu kode yang membuatnya lolos. Line coverage
harus tetap di atas floor di `.github/coverage-floor`, dan baris yang ditambahkan pull request
minimal 95% tercakup.

## CI

| Workflow | Jalan pada | Fungsinya |
|---|---|---|
| `ci.yml` | push, pull request | `cargo test --workspace` dan clippy, di Ubuntu |
| `coverage.yml` | push, pull request | `cargo llvm-cov` dengan coverage floor, lalu test web dan Firefox |
| `web.yml` | push, pull request | Test web di Chrome asli (Chrome milik runner, atau Chrome for Testing dengan headless shell-nya) di Linux, Windows dan macOS, plus satu job Firefox |
| `ios.yml` | push, manual | Test simulator iOS di runner macOS |
| `firefox-android.yml` | pull request | Jalur Firefox di Android |
| `release.yml` | tag versi, manual | Binary release untuk macOS, Windows dan Linux (lihat di bawah) |

Workflow benchmark (`android-bench.yml`, `android-bench-windows.yml`, `ios-bench.yml`,
`web-bench.yml`, `web-android-bench.yml`) hanya berjalan pada `workflow_dispatch`, jadi tidak
memakan biaya sampai seseorang memulainya. Itu butuh emulator KVM, runner macOS dan app
benchmark pihak ketiga. Lihat `docs/benchmark.md` (atau versi Indonesianya, `docs/benchmark.id.md`).

## Benchmark

Dua field yang sudah dijalankan, keduanya di runner Linux GitHub pada 2026-12-11, tiga run
tercatat per tool dan skenario: web desktop lewat `web-bench.yml` (Chrome for Testing
159.0.8154.59, headless, 1280 x 800) dan Android lewat `android-bench.yml` (emulator Android 16
di KVM, GPU software). Tabel medali lengkap per metrik, grafik, dan tabel semua skenario ada di
[README Inggris](../README.md#benchmark) dan [docs/benchmark.id.md](docs/benchmark.id.md#results),
grafiknya di `docs/bench/`.

**Web desktop** (miniestro menang 41 dari 42 event; Maestro menang di variasi antar-run):

| Metrik | miniestro | Maestro |
|---|---:|---:|
| Ukuran install | 3.1 MB | 396.3 MB |
| Start CLI (`--version`) | 1 ms | 1,304 ms |
| Memori puncak host | 227.5 MB | 301.3 MB |
| Waktu CPU host, seluruh suite | 23.94 s | 703.73 s |
| Flow lulus | 100% (34 dari 34) | 59% (20 dari 34) |
| Median waktu per flow, 20 yang sama-sama lulus | 0.44 s | 13.33 s |

Mode web Maestro masih beta: 14 dari 34 flow gagal di situ (elemen tidak ditemukan, scroll tidak
sampai, tidak ada double tap atau dialog native, tidak ada penekanan tombol), jadi ia tidak dapat
medali untuk skenario tersebut. Di 20 flow yang sama-sama lulus, Maestro 26.8 kali lebih lambat.

**Android** (miniestro 59 gold, speedrun 2, Maestro 2 dari 62 event):

| Metrik | miniestro | speedrun | Maestro |
|---|---:|---:|---:|
| Ukuran install | **2.6 MB** | 3.7 MB | 396.3 MB |
| Start CLI (`--version`) | **1 ms** | 1 ms | 1,332 ms |
| App launch | **1.67 s** | 2.01 s | 16.54 s |
| Input teks | **4.86 s** | 6.49 s | 42.85 s |
| Memori puncak host | **2.0 MB** | 5.4 MB | 661.5 MB |
| Waktu CPU host, seluruh suite | **0.04 s** | 1.65 s | 122.79 s |
| Run lulus | **98%** (156/160) | 96% (153/160) | 84% (134/160) |

speedrun selalu dekat dengan miniestro, dengan selisih di bawah satu detik per flow. Skenario
`navigate` gagal di ketiga tool karena Settings Android 16 tidak lagi punya "Recently opened
apps", jadi barisnya tidak dapat nilai untuk semua tool.

Field Windows dan iOS ada di harness yang sama dan dijalankan dengan cara yang sama; lihat
`docs/benchmark.id.md`.

## Memasang release

Binary untuk macOS, Windows dan Linux ada di
[halaman release](https://github.com/panicDev/miniestro/releases), masing-masing dengan agent Android
tertanam di dalamnya. Tidak ada yang perlu diinstal di sampingnya: tanpa JVM, tanpa Node, tanpa
plugin Gradle. `v0.1.0` adalah release pertama; ganti `v0.1.1` di bawah dengan tag yang lebih baru
kalau sudah ada.

| Platform | Asset |
|---|---|
| Linux, x86_64 | `miniestro-x86_64-unknown-linux-musl` (statis, tidak butuh glibc) |
| macOS, Apple silicon | `miniestro-aarch64-apple-darwin` |
| macOS, Intel | `miniestro-x86_64-apple-darwin` |
| Windows, x86_64 | `miniestro-x86_64-pc-windows-msvc.exe` |

### Linux

```sh
V=v0.1.1
curl -fsSL -o miniestro "https://github.com/panicDev/miniestro/releases/download/$V/miniestro-x86_64-unknown-linux-musl"
chmod +x miniestro
sudo install -m 755 miniestro /usr/local/bin/miniestro
miniestro --version
```

Binary-nya statis, jadi distro apa pun jalan tanpa paket tambahan. Untuk menggerakkan Android
kamu butuh `adb` dan emulator atau ponsel:

```sh
# Debian dan Ubuntu
sudo apt install android-tools-adb
# Fedora
sudo dnf install android-tools
# Arch
sudo pacman -S android-tools
```

SDK lengkap yang memberi kamu `emulator` dan AVD: Android Studio memasangnya, atau command line
tools. Kalau sudah ada, set `ANDROID_HOME` dan miniestro memakai `adb` serta `emulator` dari situ:

```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export PATH="$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$PATH"
miniestro doctor
```

Web butuh Chrome (atau Firefox) di `PATH`, atau `MINIESTRO_CHROME` yang menunjuk ke binary-nya.

### macOS

Binary-nya tidak di-sign, jadi Gatekeeper menghentikan run pertama ("cannot be opened because the
developer cannot be verified"). Menghapus flag quarantine pada file unduhannya sama dengan tombol
"Open Anyway" di System Settings, dan di sini dilakukan sebelum file dipasang:

```sh
V=v0.1.1
# Apple silicon
curl -fsSL -o miniestro "https://github.com/panicDev/miniestro/releases/download/$V/miniestro-aarch64-apple-darwin"
# Intel
# curl -fsSL -o miniestro "https://github.com/panicDev/miniestro/releases/download/$V/miniestro-x86_64-apple-darwin"

chmod +x miniestro
xattr -d com.apple.quarantine miniestro 2>/dev/null   # tidak ada yang perlu dihapus bila dari browser
sudo install -m 755 miniestro /usr/local/bin/miniestro
miniestro --version
```

Android di macOS: `brew install --cask android-commandlinetools`, lalu
`sdkmanager --install "platform-tools" "emulator"` dan set `ANDROID_HOME`.

Simulator iOS butuh Xcode dan command line tools-nya (`xcode-select --install`). Run
`--platform ios` pertama membangun agent XCUITest untuk simulator, sekitar satu menit, ke
`~/Library/Caches/miniestro`:

```sh
miniestro --platform ios doctor
```

Web butuh Chrome, yang di macOS ada di `/Applications/Google Chrome.app`.

### Windows

Unduh `miniestro-x86_64-pc-windows-msvc.exe` dari
[halaman release](https://github.com/panicDev/miniestro/releases), ganti namanya jadi `miniestro.exe`, dan
taruh di folder yang ada di `PATH`:

```powershell
$V = "v0.1.1"
New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\miniestro" | Out-Null
Invoke-WebRequest -Uri "https://github.com/panicDev/miniestro/releases/download/$V/miniestro-x86_64-pc-windows-msvc.exe" -OutFile "$env:LOCALAPPDATA\miniestro\miniestro.exe"
$env:PATH = "$env:LOCALAPPDATA\miniestro;$env:PATH"   # tambahkan permanen lewat System Properties
miniestro --version
```

SmartScreen bisa memperingatkan di run pertama (binary tanpa signature): "More info", lalu "Run
anyway".

Android di Windows: pasang Android Studio, atau command line tools, lalu set `ANDROID_HOME` dan
tambahkan `platform-tools` serta `emulator` ke `PATH`. `miniestro doctor` menyebut mana yang belum ada
di antara adb, device dan curl.

### Semua platform

`miniestro doctor` memeriksa kebutuhan platform-nya, dan `miniestro doctor --platform web` atau
`--platform ios` memeriksa yang itu. Exit code 0 hanya kalau semua yang dicarinya ada.

Jar agent juga dilampirkan di tiap release, untuk build di tempat lain:
`MINIESTRO_AGENT_JAR=<path> cargo build`.

`.github/workflows/release.yml` membangun kelimanya saat ada tag versi (`v*`) lalu
menerbitkannya sebagai release; kalau dijalankan manual, hasilnya menjadi artifact run itu.
Agent dibangun sekali di Linux, dan tiap target menanamkan jar yang sama: `--version` menyebutnya,
dan dua agent berbeda saling menimpa di device.

## Dokumentasi

| Dokumen | Isi | Bahasa Inggris |
|---|---|---|
| [docs/benchmark.id.md](docs/benchmark.id.md) | Metrik, field, skenario, dan cara menjalankan benchmark | [benchmark.md](docs/benchmark.md) |
| [docs/perf-backlog.id.md](docs/perf-backlog.id.md) | Ke mana waktu run pergi, dan pekerjaan perf yang diperingkat | [perf-backlog.md](docs/perf-backlog.md) |
| [docs/cpu-mem-backlog.id.md](docs/cpu-mem-backlog.id.md) | Backlog CPU dan memori host | [cpu-mem-backlog.md](docs/cpu-mem-backlog.md) |
| [docs/install-size-backlog.id.md](docs/install-size-backlog.id.md) | Anggaran ukuran binary dan pekerjaan yang mengecilkannya | [install-size-backlog.md](docs/install-size-backlog.md) |

## Lisensi

MIT, lihat [LICENSE](LICENSE).
