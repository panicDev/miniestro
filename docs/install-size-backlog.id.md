# Backlog ukuran install

[English](install-size-backlog.md) | [Bahasa Indonesia](install-size-backlog.id.md)

> **In short.** The binary's size budget, held by `crates/miniestro/tests/size.rs` for each OS, and
> every item that shrank the release build to meet it. Engineering notes with the numbers they
> cite.
>
> **Ringkasnya.** Anggaran ukuran binary yang dijaga `crates/miniestro/tests/size.rs` untuk tiap OS,
> dan setiap perubahan yang mengecilkan build release agar sesuai anggaran. Catatan teknis dengan
> angka yang dirujuknya.

Diurutkan berdasarkan perkiraan penghematan. Install size adalah yang dihitung benchmark:
ukuran di disk binary `miniestro`, dengan jar agent tertanam di dalamnya. speedrun adalah
3,636,152 B (3.47 MiB), binary glibc yang di-link dinamis, jadi libc-nya tidak dihitung.

## Status (2026-11-03)

Selesai, test lebih dulu. `crates/miniestro/tests/size.rs` menyimpan budget untuk tiap OS: sebelum
tiap item budget diturunkan satu byte di bawah ukuran saat itu (red), dan item itu harus
mengecilkan binary agar lulus (green). Pemeriksaan Linux berjalan di WSL terhadap binary
terpasang dari `bench/build.sh`. Setiap item yang bisa mengubah perilaku juga punya test sendiri
(fitur regex, parser argumen, built-in script, PNG round trip, kalimat error, base64, small
sort, dan budget ukuran agent). Semua suite lulus, termasuk di device, dan clippy bersih.

| Build | Sebelum | Sesudah |
|---|---|---|
| Windows | 4,190,208 B | **2,223,104 B** (−47%) |
| Linux (static) | 5,883,888 B (glibc) | **2,229,392 B** (musl, −62%) |
| speedrun, sebagai pembanding | | 3,636,152 B |

Windows, tiap item diukur di atas item-item sebelumnya (byte):

| # | Item | Penghematan |
|---|---|---|
| 2 | Semua di `opt-level = "z"` (3: semua di "s" −441 KB, 4: deps di "z" −240 KB, 5: deps di "s" −212 KB, diukur dan tidak dipakai) | −565,760 |
| 6, 35 | fancy-regex 0.19 dengan fitur regex yang dipakai selector | −610,816 |
| 11 | Parser argumen tulisan tangan sebagai ganti clap (mencakup 15 dan 16) | −337,920 |
| 10 | QuickJS di `opt-level = "s"` | −247,296 |
| 18 | Printer nilai satu baris untuk error flow sebagai ganti emitter YAML | −41,472 |
| 20 | Flow dibagi lewat `Arc`, bukan di-clone | −32,768 |
| 19 | Nama perintah tanpa format Debug | −32,256 |
| 23 | Matcher glob sebagai ganti crate `regex` | −25,600 |
| 22 | PNG ditulis dengan blok deflate stored | −19,456 |
| 24 | Small sort stabil untuk path workspace | −11,776 |
| 17 | Hanya built-in JavaScript yang dipakai flow | −7,680 |
| 12 | Alamat loopback tanpa name resolver | −6,656 |
| 31 | Small sort untuk flow berurutan | −5,120 |
| 32 | Small sort untuk secret | −5,120 |
| 21 | Satu request builder sebagai ganti literal `json!` | −4,608 |
| 26 | Report JSON ringkas (satu formatter) | −3,072 |
| 36 | base64 ditulis di sini, crate dihapus | −2,560 |
| 27 | Unstable sort untuk hasil match selector | −2,048 |
| 28 | Unstable sort untuk sampel latency | −2,048 |
| 33 | Agent dikecilkan dengan R8 (jar 16,932 → 14,644 B) | −2,048 |
| 29 | Format `{:?}` diganti (10 situs) | −512 |
| 37 | CSS report diminifikasi (113 B teks; melewati batas alignment) | −512 |
| 30 | Prelude JS diminifikasi: 550 B teks lebih sedikit, diserap padding section | 0, dikembalikan |
| 38 | Fitur `classes`/`properties` rquickjs dihapus | 0, dikembalikan |

Linux, diukur di WSL dengan urutan ini (byte):

| # | Item | Ukuran | Penghematan |
|---|---|---|---|
| | Semua perubahan kode di atas, glibc static seperti sebelumnya | 3,683,744 | −2,200,144 |
| 1 | musl static | 2,548,424 | −1,135,320 |
| 13 | QuickJS tanpa unwind table | 2,470,600 | −77,824 |
| 14 | lld dengan identical-code folding | 2,457,928 | −12,672 |
| 9 | `.eh_frame` dan `.eh_frame_hdr` dihapus setelah linking | 2,232,496 | −225,432 |
| 25 | Tanpa build id, notes atau comments | 2,232,080 | −416 |
| 34 | Path build diambil dari pesan panic | 2,229,392 | −2,688 |

Perubahan yang terlihat pengguna: teks help dan error argumen datang dari parser miniestro sendiri;
pesan error flow menampilkan nilai inline (`[a, b]`); kelas `\p{…}` di selector cocok sebagai
teks biasa; script tidak lagi punya Proxy, typed array, BigInt atau WeakRef; report JSON
ditulis ringkas; bounds tercetak sebagai `[0,10][100,50]`.

## Ke mana byte-nya pergi

Baseline (2026-11-02): Windows `miniestro.exe` 4,190,208 B. Linux, glibc yang di-link static
seperti dibangun `bench/build.sh`, 5,883,888 B. Diukur dengan cargo-bloat (`.text`) dan ukuran
section:

| Area | Windows | Linux |
|---|---|---|
| Regex stack (regex-automata, regex-syntax, aho-corasick, fancy-regex, memchr) dan tabel Unicode-nya | 743 KB | 770 KB |
| QuickJS (C) | 610 KB | ~630 KB |
| std | 619 KB | 663 KB |
| kode miniestro sendiri | 482 KB | 480 KB |
| clap | 314 KB | 303 KB |
| serde_yaml + unsafe-libyaml | 136 KB | 134 KB |
| serde_json | 84 KB | 87 KB |
| png + deflate | 73 KB | 81 KB |
| instansiasi sort std | 74 KB | 94 KB |
| Static glibc: DNS/NSS/dlopen ditarik satu `getaddrinfo` | — | 223 KB |
| Static glibc: scanf/printf/strto* | — | 192 KB |
| Backtrace symbolisation (gimli/addr2line) | — | 166 KB |
| `.eh_frame` + `.eh_frame_hdr` | — | 372 KB |

Build glibc static memakan sekitar 1.1 MB dalam metrik ini. Build dinamis 4,746,696 B, tapi
static linking dipilih karena menghemat ~1.1 MB resident memory.

## Daftarnya

1 KB = 1024 B. "(m)" diukur pada build varian; "(g)" adalah perkiraan. Item "Alt" adalah
alternatif dari item yang disebut, bukan tambahan. Item yang mengubah kecepatan perlu run
benchmark selain test-nya.

| # | Perbaikan | Di mana | Linux KB | Windows KB | Risiko | Red/green |
|---|---|---|---|---|---|---|
| 1 | **musl** static sebagai ganti glibc static untuk release Linux | `bench/build.sh` (`--target x86_64-unknown-linux-musl`; install musl-tools) | **−1229 (m)** | — | Rendah-sedang: malloc musl bisa lebih lambat (bench CPU dan timing); RSS turun (lint 4.6 → 2.7–3.0 MB) | Test budget ukuran (di bawah); bench penuh |
| 2 | `opt-level = "z"` untuk semuanya | `Cargo.toml` `[profile.release]` | −1136 (m) | −1110 (m) | Nol secara fungsional; bisa memperlambat selector dan JSON (bench) | Timing bench |
| 3 | Alt untuk 2: `opt-level = "s"` untuk semuanya | sama | −1024 (m) | −933 (m) | Sama seperti 2 | Timing bench |
| 4 | Dependencies di `"z"`, kode miniestro sendiri di 3 | `[profile.release.package."*"] opt-level = "z"` | −765 (m) | −704 (m) | Rendah: kode panas milik kita dan mesin regex | Timing bench |
| 5 | Alt untuk 4: dependencies di `"s"` | sama | −727 (m) | −622 (m) | Rendah | Timing bench |
| 6 | Pangkas fitur regex: fancy-regex `default-features = false, features = ["std"]`, regex-automata hanya dengan `unicode-case`, `unicode-perl`, `unicode-word-boundary` | `crates/miniestro/Cargo.toml` | −612 (m) | −595 (m) | Rendah: `\b`, `\w`, `(?i)` pada teks beraksen, lookaround dan backreference tetap jalan; kelas `\p{…}` berhenti dikompilasi dan jatuh ke match literal (`unicode-gencat` mempertahankan `\p{L}` dengan +55 KB). **`unicode-word-boundary` wajib:** tanpanya pola `\b` apa pun panic di fancy-regex | Test select untuk `\b`, `(?i)Ä`, `\w` dengan aksen, lookbehind, backreference, `\p{L}` |
| 7 | Alt untuk 6: buang hanya regex `perf` (pertahankan semua Unicode) | sama | −376 (m) | −358 (m) | Nol-rendah: pola pendek ber-anchor tidak dapat apa-apa dari prefilter | Test select; bench |
| 8 | Alt untuk 6: pangkas Unicode tapi pertahankan `perf` | sama | −273 (m) | −273 (m) | Rendah | Sama seperti 6 |
| 9 | Buang `.eh_frame`/`.eh_frame_hdr` dari binary Linux setelah linking | `bench/build.sh` (`objcopy --remove-section …`) | −360 (m) | — | Rendah-sedang: tanpa backtrace; pastikan panic paksa tetap keluar bersih | Smoke test panic |
| 10 | QuickJS C di `opt-level = "s"` | `[profile.release.package.rquickjs-sys]` | −336 (m) | −241 (m) | Rendah: script tidak panas | `tests/js.rs`; waktu flow berat script |
| 11 | Ganti clap dengan parser tulisan tangan (lexopt atau pico-args) | `main.rs:21-176` (33 opsi, ~10 subcommand) | −240…−280 (g) | −250…−290 (g) | Rendah-sedang: teks help, alias, daftar koma dan opsi global harus dibuat ulang | `tests/cli.rs` plus test snapshot `--help` |
| 12 | Bangun alamat loopback sebagai `SocketAddr` tanpa resolve `"127.0.0.1"` (membuang `getaddrinfo`, NSS dan dlopen dari glibc) | `main.rs:281`, `main.rs:344` | −143 (m) | −6.5 (m) | Nol | Test bahwa binary release Linux tidak punya `getaddrinfo` |
| 13 | Kompilasi QuickJS tanpa unwind table (`-fno-asynchronous-unwind-tables -fno-unwind-tables`) | `CFLAGS_x86_64_unknown_linux_gnu` di `bench/build.sh` | −85 (m) | — | Rendah: panic=abort, tidak ada yang unwind lewat C | `tests/js.rs` |
| 14 | Identical-code folding di Linux (`-C link-arg=-Wl,--icf=all`, rust-lld) | `bench/build.sh` RUSTFLAGS | −71 (m) | sudah aktif | Rendah: tidak ada yang bergantung pada identitas pointer fungsi | Seluruh test suite |
| 15 | clap hanya dengan `std`, `derive`, `help` | `crates/miniestro/Cargo.toml` | −63 (m) | −82 (m) | Rendah-sedang: error usage lebih ringkas | Test CLI |
| 16 | Alt untuk 15: clap tanpa `color` dan `suggestions` | sama | −22 (m) | −42 (m) | Nol-rendah: tanpa "did you mean" | Test CLI |
| 17 | QuickJS hanya dengan intrinsics yang dipakai flow (Date, Eval, RegExp, JSON, Map/Set, Promise) | `js.rs` `Context::full` → `Context::custom` | −68 (m) | −15.5 (m) | Rendah: script yang memakai Proxy, typed array, BigInt atau WeakRef rusak | Test JS untuk yang tersisa; dokumentasikan yang hilang |
| 18 | Printer nilai kecil untuk pesan error flow sebagai ganti emitter YAML | `flow.rs:690` `show()` | −43 (m) | −40 (m) | Rendah: kalimat error berubah | Test pesan error parse flow |
| 19 | Nama perintah di `describe` lewat match, bukan `format!("{other:?}")` | `runner.rs:1076-1079` | −33 (m) | −32 (m) | Nol | Test `describe` untuk tiap perintah |
| 20 | Bagikan flow, bukan clone (`Arc<Flow>` atau indeks) | `main.rs:791,793` | −25…−37 (g) | −25…−33 (g) | Nol | Test sharding yang ada; cek bloat |
| 21 | Struct request bertipe (atau satu writer kecil) sebagai ganti 53 literal request `json!` | `android_device.rs`, `agent.rs` | −10…−20 (g) | −10…−20 (g) | Nol | Test protokol agent dan device |
| 22 | PNG keluar dengan blok deflate stored (tanpa kompresi): membuang miniz_oxide kedua | `png.rs` | −10…−20 (g) | −10…−20 (g) | Rendah: PNG hasil crop lebih besar di disk | Test crop (piksel sama) |
| 23 | Buang dependency `regex` langsung: glob lewat fancy-regex atau matcher ~30-line | `workspace.rs:11,58-79,135`, `Cargo.toml:21` | −18 (m) | −15 (m) | Nol | `tests/workspace.rs` (lulus di survei) |
| 24 | Urutkan path workspace dengan `sort_by_cached_key` (satu instansiasi 13 KB) | `workspace.rs:138` | −5…−10 (g) | −5…−10 (g) | Nol | Test urutan eksekusi |
| 25 | Buang `.note.stapsdt`, `.comment` dan build id | `bench/build.sh` | −7.3 (m) | — | Nol | Test ukuran |
| 26 | Satu writer JSON untuk report (pretty dan compact sama-sama diinstansiasi) | `summary.rs:159,207` | −5…−10 (g) | −5…−10 (g) | Rendah: tata letak file report | Test report |
| 27 | Unstable sort di tempat key-nya unik | `select.rs:123` | −3…−5 (g) | −3…−5 (g) | Nol | Test urutan select |
| 28 | Unstable sort untuk sampel latency | `latency.rs:16` | −3…−5 (g) | −3…−5 (g) | Nol | Test latency |
| 29 | Buang format `{:?}` untuk string di seluruh crate (13 situs; escaper Debug string ikut hilang) | `adb_wire.rs:102,121`, `android.rs:309`, `android_device.rs:397`, `envfile.rs:12`, `js.rs:113`, `main.rs:298,870`, `mcp.rs:154`, `png.rs:23` | −3…−6 (g) | −3…−6 (g) | Nol: pesan mengutip dengan Display | Test pesan error |
| 30 | Minifikasi prelude JS yang tertanam (5.3 KB) | `prelude.js`, saat build | −2…−3 (g) | −2…−3 (g) | Rendah: nomor baris error di prelude berubah | Test JS |
| 31 | Urutkan flow berurutan berdasarkan indeks, bukan `(usize, Flow)` | `workspace.rs:155` | −2…−4 (g) | −2…−4 (g) | Nol | Test urutan eksekusi |
| 32 | Urutkan secret berdasarkan panjang tanpa instansiasi sort `(String, String)` | `runner.rs:165` | −2…−4 (g) | −2…−4 (g) | Nol | Test masking |
| 33 | Kecilkan agent dengan R8 alih-alih d8 biasa | `build.rs:74` | −3…−6 (g) | −3…−6 (g) | Rendah: reflection di agent butuh keep rule | Test agent di device |
| 34 | `--remap-path-prefix` untuk path registry di pesan panic | `bench/build.sh` RUSTFLAGS | −3.8 (m) | ~−3 (g) | Nol | Test ukuran |
| 35 | fancy-regex 0.14 → 0.19 | `Cargo.toml` | −1.5 (m) | −1.5 (m) | Rendah | Test select |
| 36 | Buang crate base64 (satu pemakaian, screenshot MCP) | `mcp.rs:68` | −1.3 (m) | −1.4 (m) | Nol | Test screenshot MCP |
| 37 | Minifikasi CSS report HTML | `summary.rs` | ~−1 (g) | ~−1 (g) | Nol | Test report |
| 38 | Buang fitur `classes` dan `properties` rquickjs (tidak ada kode yang memakainya) | `crates/miniestro/Cargo.toml:25` | 0…−2 (g) | 0…−2 (g) | Nol | Build dan test JS |

### Kombinasi terukur

| Kombinasi | Linux | Windows |
|---|---|---|
| **A**: 6 + 10 + 12 + 16 + 19 | 4,711,296 B (−1145 KB) | 3,249,152 B (−919 KB) |
| A + 13 + 14 | 4,574,528 B (−1279 KB) | — |
| A + 5 (dependencies di "s") | 4,431,296 B (−1418 KB) | 2,979,840 B (−1182 KB) |
| A + 2 (semua di "z") | 4,037,152 B (−1803 KB) | 2,501,120 B (−1650 KB) |
| A + 13 + 14 + 2 | 3,925,728 B (−1912 KB) | — |
| **A di musl** (dengan 13; kecepatan sama, opt-level 3) | **3,474,216 B**, di bawah speedrun | — |

Semua 242 test non-device lulus hanya dengan item 6 saja. Survei tidak menjalankan test pada
kombinasi, dan belum ada yang melewati test device atau benchmark.

Jalur termurah ke binary yang lebih kecil dari speedrun, tanpa menukar kecepatan: kombinasi A
plus musl (item 1). Hasilnya 3.47 MB di Linux, dan 3.25 MB di Windows hanya dari kombinasi A.
Perubahan opt-level (item 2-5) lebih jauh tapi perlu run benchmark untuk menunjukkan biayanya
di kecepatan.

### Penjaga red/green untuk tiap item

Tambahkan test yang hanya jalan di build release (`#[cfg(not(debug_assertions))]`). Test itu
memastikan `metadata(env!("CARGO_BIN_EXE_miniestro")).len()` di bawah budget untuk OS-nya, dan
dijalankan dengan `cargo test --release`. Tiap item menurunkan budget, jadi test gagal dulu
dan lulus setelah perubahannya masuk. Item 12 juga dapat pemeriksaan bahwa binary Linux tidak
mengandung `getaddrinfo`.

## Dicoba, tanpa hasil

- `-C force-unwind-tables=no`: 0 di Linux; std, glibc dan kode C membawa tabelnya sendiri.
- `-Wl,-z,noseparate-code`: 0.
- `/OPT:ICF` di Windows: sudah default.
- png 0.18: +19 KB.
- PNG `Compression::Fast`: 0; kedua jalur encoder tetap ter-link.
- QuickJS di `"z"` sebagai ganti `"s"`: identik.
- `opt-level = "s"` hanya untuk kode miniestro sendiri: −297 KB di Windows tapi +402 KB di Linux.
- Kompres ulang jar agent: sudah deflate (31 KB dex jadi 16.8 KB).
- `d8 --release`: sudah dipakai.

## Ditinggalkan (bukan risiko rendah)

- **Mesin regex QuickJS sendiri (sudah ter-link) sebagai ganti fancy-regex:** sampai −1.3 MB,
  tuas terbesar yang tersisa. Tapi dialeknya beda (tanpa inline flag, possessive quantifier,
  `\A` atau `\z`), jadi selector bisa match berbeda. Risiko sedang.
- **Kompresi UPX:** resident memory lebih besar (tanpa page sharing), start lebih lambat, dan
  false positive antivirus di Windows.
- **`-Z build-std` nightly dengan `panic_immediate_abort`, `-Zfmt-debug=none` dan
  `-Zlocation-detail=none`:** juga akan membuang kode backtrace 166 KB, tapi butuh toolchain
  nightly.
- **glibc dinamis:** −1.1 MB, tapi mengembalikan ~1.1 MB resident memory yang dihemat static
  linking.
- **QuickJS tanpa Map, Set atau Promise:** −24 KB di Windows dan −114 KB di Linux, tapi script
  yang valid rusak.
- **`/FIXED` di Windows:** −22 KB, tapi kehilangan ASLR.
- **`-C target-cpu`:** binary tidak akan jalan di CPU lama.
- **Parser YAML lain:** yang kecil tidak jauh lebih kecil, dan kasus tepi YAML berisiko.

Di luar 38 item di atas, sisa idenya masing-masing menghemat di bawah 1 KB, jadi tidak
didaftarkan.
