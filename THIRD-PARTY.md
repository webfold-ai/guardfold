# Third-party dependency licences

Both tables were produced on the build box from the committed lockfiles with Cargo's own metadata, and checked
against the lockfile package counts:

- Library crate (root `Cargo.lock`, 159 locked packages = `guardfold` itself + 158 below, all optional features enabled; the default build has no third-party dependencies):
  `cargo metadata --locked --all-features --format-version 1`
- Bench workspace (`benches/jev-as-judge/Cargo.lock`, 30 locked packages = `guardfold` + `jev-as-judge-bench` + 28 below):
  `cargo metadata --locked --all-features --format-version 1 --manifest-path benches/jev-as-judge/Cargo.toml`

The licence column is each crate's `license` field (SPDX). No copyleft-only licences appear: `r-efi` offers
`LGPL-2.1-or-later` only as one alternative inside `MIT OR Apache-2.0 OR LGPL-2.1-or-later`. The one crate with no
`license` field in its manifest, `transcode` (bench workspace), is `webfold-ai/transcode`, whose repository
carries an Apache-2.0 `LICENSE`.

## Design lineage (not a dependency)

RightNow-AI/auto, Apache-2.0, https://github.com/RightNow-AI/auto — `src/guard.rs` implements the design in its
ADR-0007 to ADR-0014 and paper (arXiv:2607.04542). Its licence and attribution are retained in `NOTICE` and
`ATTRIBUTION.md`. No upstream code is a build input.

## Library crate

| crate | version | licence | source |
|---|---|---|---|
| apeiron | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/apeiron |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | crates.io |
| base64 | 0.22.1 | MIT OR Apache-2.0 | crates.io |
| base64 | 0.23.1 | MIT OR Apache-2.0 | crates.io |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | crates.io |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | crates.io |
| bytes | 1.12.1 | MIT | crates.io |
| cc | 1.11.2 | MIT OR Apache-2.0 | crates.io |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crates.io |
| core-foundation | 0.10.1 | MIT OR Apache-2.0 | crates.io |
| core-foundation | 0.9.4 | MIT OR Apache-2.0 | crates.io |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | crates.io |
| core_detect | 1.0.0 | MIT/Apache-2.0 | crates.io |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | crates.io |
| encoding_rs | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | crates.io |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | crates.io |
| errno | 0.3.15 | MIT OR Apache-2.0 | crates.io |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | crates.io |
| find-msvc-tools | 0.1.15 | MIT OR Apache-2.0 | crates.io |
| fnv | 1.0.7 | Apache-2.0 / MIT | crates.io |
| foreign-types | 0.3.2 | MIT/Apache-2.0 | crates.io |
| foreign-types-shared | 0.1.1 | MIT/Apache-2.0 | crates.io |
| form_urlencoded | 1.2.2 | MIT OR Apache-2.0 | crates.io |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | crates.io |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | crates.io |
| h2 | 0.4.20 | MIT | crates.io |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 | crates.io |
| http | 1.5.0 | MIT OR Apache-2.0 | crates.io |
| http-body | 1.1.0 | MIT | crates.io |
| http-body-util | 0.1.5 | MIT | crates.io |
| httparse | 1.10.1 | MIT OR Apache-2.0 | crates.io |
| hyper | 1.12.0 | MIT | crates.io |
| hyper-rustls | 0.27.10 | Apache-2.0 OR ISC OR MIT | crates.io |
| hyper-tls | 0.6.0 | MIT/Apache-2.0 | crates.io |
| hyper-util | 0.1.21 | MIT | crates.io |
| icu_collections | 2.4.0 | Unicode-3.0 | crates.io |
| icu_locale_core | 2.4.0 | Unicode-3.0 | crates.io |
| icu_normalizer | 2.4.0 | Unicode-3.0 | crates.io |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | crates.io |
| icu_properties | 2.4.0 | Unicode-3.0 | crates.io |
| icu_properties_data | 2.4.0 | Unicode-3.0 | crates.io |
| icu_provider | 2.4.0 | Unicode-3.0 | crates.io |
| idna | 1.1.0 | MIT OR Apache-2.0 | crates.io |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | crates.io |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | crates.io |
| ipnet | 2.12.2 | MIT OR Apache-2.0 | crates.io |
| itoa | 1.0.19 | MIT OR Apache-2.0 | crates.io |
| js-sys | 0.3.107 | MIT OR Apache-2.0 | crates.io |
| libc | 0.2.191 | MIT OR Apache-2.0 | crates.io |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | crates.io |
| litemap | 0.8.3 | Unicode-3.0 | crates.io |
| log | 0.4.35 | MIT OR Apache-2.0 | crates.io |
| memchr | 2.8.3 | Unlicense OR MIT | crates.io |
| mime | 0.3.18 | MIT OR Apache-2.0 | crates.io |
| mio | 1.2.5 | MIT | crates.io |
| multiversion_no_op | 1.0.0 | Apache-2.0 OR MIT | crates.io |
| native-tls | 0.2.18 | MIT OR Apache-2.0 | crates.io |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | crates.io |
| openssl | 0.10.82 | Apache-2.0 | crates.io |
| openssl-macros | 0.1.1 | MIT/Apache-2.0 | crates.io |
| openssl-probe | 0.2.2 | MIT OR Apache-2.0 | crates.io |
| openssl-sys | 0.9.118 | MIT | crates.io |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | crates.io |
| pin-project-lite | 0.2.17 | Apache-2.0 OR MIT | crates.io |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| potential_utf | 0.1.6 | Unicode-3.0 | crates.io |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | crates.io |
| quote | 1.0.47 | MIT OR Apache-2.0 | crates.io |
| r-efi | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | crates.io |
| reqwest | 0.12.28 | MIT OR Apache-2.0 | crates.io |
| ring | 0.17.14 | Apache-2.0 AND ISC | crates.io |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | crates.io |
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT | crates.io |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | crates.io |
| rustls-webpki | 0.103.17 | ISC | crates.io |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | crates.io |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | crates.io |
| schannel | 0.1.30 | MIT | crates.io |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | crates.io |
| security-framework | 3.7.0 | MIT OR Apache-2.0 | crates.io |
| security-framework-sys | 2.17.0 | MIT OR Apache-2.0 | crates.io |
| serde | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | crates.io |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 | crates.io |
| shlex | 2.0.1 | MIT OR Apache-2.0 | crates.io |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | crates.io |
| slab | 0.4.12 | MIT | crates.io |
| smallvec | 1.16.5 | MIT OR Apache-2.0 | crates.io |
| socket2 | 0.6.5 | MIT OR Apache-2.0 | crates.io |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | crates.io |
| subtle | 2.6.1 | BSD-3-Clause | crates.io |
| syn | 2.0.119 | MIT OR Apache-2.0 | crates.io |
| syn | 3.0.10 | MIT OR Apache-2.0 | crates.io |
| sync_wrapper | 1.0.2 | Apache-2.0 | crates.io |
| synstructure | 0.14.0 | MIT | crates.io |
| system-configuration | 0.7.0 | MIT OR Apache-2.0 | crates.io |
| system-configuration-sys | 0.6.0 | MIT OR Apache-2.0 | crates.io |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | crates.io |
| tinystr | 0.8.5 | Unicode-3.0 | crates.io |
| tokio | 1.54.1 | MIT | crates.io |
| tokio-native-tls | 0.3.1 | MIT | crates.io |
| tokio-rustls | 0.26.6 | MIT OR Apache-2.0 | crates.io |
| tokio-util | 0.7.20 | MIT | crates.io |
| tower | 0.5.3 | MIT | crates.io |
| tower-http | 0.6.11 | MIT | crates.io |
| tower-layer | 0.3.3 | MIT | crates.io |
| tower-service | 0.3.3 | MIT | crates.io |
| tracing | 0.1.44 | MIT | crates.io |
| tracing-core | 0.1.36 | MIT | crates.io |
| try-lock | 0.2.5 | MIT | crates.io |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | crates.io |
| untrusted | 0.9.0 | ISC | crates.io |
| url | 2.5.8 | MIT OR Apache-2.0 | crates.io |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | crates.io |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | crates.io |
| vcpkg | 0.2.15 | MIT/Apache-2.0 | crates.io |
| want | 0.3.2 | MIT | crates.io |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | crates.io |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 | crates.io |
| wasm-bindgen-futures | 0.4.80 | MIT OR Apache-2.0 | crates.io |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 | crates.io |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 | crates.io |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 | crates.io |
| web-sys | 0.3.107 | MIT OR Apache-2.0 | crates.io |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | crates.io |
| windows-registry | 0.6.1 | MIT OR Apache-2.0 | crates.io |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | crates.io |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | crates.io |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | crates.io |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | crates.io |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| wirefold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/wirefold |
| writeable | 0.6.4 | Unicode-3.0 | crates.io |
| yoke | 0.8.4 | Unicode-3.0 | crates.io |
| yoke-derive | 0.8.4 | Unicode-3.0 | crates.io |
| zerofrom | 0.1.8 | Unicode-3.0 | crates.io |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | crates.io |
| zeroize | 1.9.1 | Apache-2.0 OR MIT | crates.io |
| zerotrie | 0.2.5 | Unicode-3.0 | crates.io |
| zerovec | 0.11.9 | Unicode-3.0 | crates.io |
| zerovec-derive | 0.11.7 | Unicode-3.0 | crates.io |
| zmij | 1.0.23 | MIT | crates.io |

## Bench workspace (`benches/jev-as-judge/`)

| crate | version | licence | source |
|---|---|---|---|
| apeiron | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/apeiron |
| apeiron | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/apeiron |
| cast-cli-macro | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/modelfold |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 | crates.io |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 | crates.io |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | crates.io |
| either | 1.19.0 | MIT OR Apache-2.0 | crates.io |
| itoa | 1.0.19 | MIT OR Apache-2.0 | crates.io |
| libc | 0.2.191 | MIT OR Apache-2.0 | crates.io |
| memchr | 2.8.3 | Unlicense OR MIT | crates.io |
| modelfold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/modelfold |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | crates.io |
| quote | 1.0.47 | MIT OR Apache-2.0 | crates.io |
| rayon | 1.12.0 | MIT OR Apache-2.0 | crates.io |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | crates.io |
| serde | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | crates.io |
| syn | 2.0.119 | MIT OR Apache-2.0 | crates.io |
| syn | 3.0.10 | MIT OR Apache-2.0 | crates.io |
| tokenizer | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/tokenizer |
| transcode | 0.2.0 | none in manifest (repository LICENSE: Apache-2.0) | git https://github.com/webfold-ai/transcode |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | crates.io |
| wirefold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/wirefold |
| wirefold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/wirefold |
| wirefold_derive | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/wirefold |
| zmij | 1.0.23 | MIT | crates.io |
