# Direct dependencies

Generated for issue `INFOSEC-30776` (information-security request of 2026-12-04: usage description and
manifests for the fork). Transitive dependencies are not listed here - see the CycloneDX SBOM next to this
file.

- Commit: `22d567f`
- Direct runtime dependencies: **258**
- All direct declarations (runtime, dev, build): **293**

- Counts are declarations: one package can be declared by several workspace crates and is counted once per declaration.

## Rust

| Package | Requirement | Kind | Declared in | Workspace |
|---|---|---|---|---|
| `anyhow` | `1.0.70` | runtime | `zellij` | yes |
| `clap` | `4.6` | runtime | `zellij` | yes |
| `dialoguer` | `0.11` | runtime | `zellij` | yes |
| `humantime` | `2.1.0` | runtime | `zellij` | yes |
| `interprocess` | `2.2` | runtime | `zellij` | yes |
| `isahc` | `1.7.2` | runtime | `zellij` | yes |
| `log` | `0.4.17` | runtime | `zellij` | yes |
| `miette` | `7.6` | runtime | `zellij` | yes |
| `names` | `0.14.0` | runtime | `zellij` | yes |
| `suggest` | `0.5.1` | runtime | `zellij` | yes |
| `thiserror` | `2.0.18` | runtime | `zellij` | yes |
| `zellij-client` | `0.46.0` | runtime | `zellij` |  |
| `zellij-server` | `0.46.0` | runtime | `zellij` |  |
| `zellij-terminal` | `0.46.0` | runtime | `zellij` |  |
| `zellij-utils` | `0.46.0` | runtime | `zellij` | yes |
| `insta` | `1.48` | dev | `zellij` |  |
| `rand` | `0.10.2` | dev | `zellij` | yes |
| `regex` | `1.5.5` | dev | `zellij` | yes |
| `ssh2` | `0.9.1` | dev | `zellij` |  |
| `tempfile` | `3.2.0` | dev | `zellij` | yes |
| `embed-resource` | `3` | build | `zellij` |  |
| `rand` | `0.10.2` | runtime | `about` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `about` |  |
| `ansi_term` | `0.12.1` | runtime | `bars` | yes |
| `lazy_static` | `1.4.0` | runtime | `bars` | yes |
| `rand` | `0.10.2` | runtime | `bars` | yes |
| `serde` | `1.0` | runtime | `bars` | yes |
| `serde_json` | `1.0` | runtime | `bars` | yes |
| `thiserror` | `2.0.18` | runtime | `bars` | yes |
| `unicode-width` | `0.2.2` | runtime | `bars` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `bars` |  |
| `zellij-tile-utils` | `path:../../zellij-tile-utils` | runtime | `bars` |  |
| `insta` | `1.48` | dev | `bars` |  |
| `regex` | `1.5.5` | dev | `bars` | yes |
| `kdl` | `4.5.0` | runtime | `configuration` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `configuration` |  |
| `zellij-utils` | `0.46.0` | runtime | `configuration` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `context-menu` |  |
| `zellij-utils` | `0.46.0` | runtime | `context-menu` | yes |
| `serde` | `1.0` | runtime | `fixture-plugin-for-tests` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `fixture-plugin-for-tests` |  |
| `fuzzy-matcher` | `0.3.7` | runtime | `layout-manager` | yes |
| `miette` | `7.6` | runtime | `layout-manager` | yes |
| `strip-ansi-escapes` | `0.2.1` | runtime | `layout-manager` | yes |
| `unicode-width` | `0.2.2` | runtime | `layout-manager` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `layout-manager` |  |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `multiple-select` |  |
| `fuzzy-matcher` | `0.3.7` | runtime | `plugin-manager` | yes |
| `uuid` | `1.4.1` | runtime | `plugin-manager` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `plugin-manager` |  |
| `regex` | `1.5.5` | runtime | `prompt` | yes |
| `serde_json` | `1.0` | runtime | `prompt` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `prompt` |  |
| `zellij-utils` | `0.46.0` | runtime | `prompt` | yes |
| `fuzzy-matcher` | `0.3.7` | runtime | `session-manager` | yes |
| `humantime` | `2.1.0` | runtime | `session-manager` | yes |
| `unicode-width` | `0.2.2` | runtime | `session-manager` | yes |
| `uuid` | `1.4.1` | runtime | `session-manager` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `session-manager` |  |
| `url` | `2.2.2` | runtime | `share` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `share` |  |
| `fuzzy-matcher` | `0.3.7` | runtime | `strider` | yes |
| `unicode-width` | `0.2.2` | runtime | `strider` | yes |
| `zellij-tile` | `path:../../zellij-tile` | runtime | `strider` |  |
| `zellij` | `path:../..` | runtime | `example-distribution` |  |
| `zellij-tile` | `path:../../../zellij-tile` | runtime | `example-distribution-plugin` |  |
| `anyhow` | `1.0.70` | runtime | `xtask` | yes |
| `prost-build` | `0.12.6` | runtime | `xtask` |  |
| `serde_json` | `1.0` | runtime | `xtask` | yes |
| `sha2` | `0.11` | runtime | `xtask` | yes |
| `toml` | `1.1.2` | runtime | `xtask` |  |
| `which` | `8` | runtime | `xtask` |  |
| `xflags` | `0.3.2` | runtime | `xtask` |  |
| `xshell` | `= 0.2.2` | runtime | `xtask` |  |
| `anyhow` | `1.0.70` | runtime | `zellij-client` | yes |
| `async-trait` | `0.1` | runtime | `zellij-client` | yes |
| `axum` | `0.8.4` | runtime | `zellij-client` |  |
| `axum-extra` | `0.12` | runtime | `zellij-client` |  |
| `axum-server` | `0.8` | runtime | `zellij-client` |  |
| `crossterm` | `0.29` | runtime | `zellij-client` | yes |
| `daemonize` | `0.1` | runtime | `zellij-client` | yes |
| `dialoguer` | `0.11` | runtime | `zellij-client` | yes |
| `futures` | `0.3.30` | runtime | `zellij-client` |  |
| `futures-util` | `0.3.2` | runtime | `zellij-client` |  |
| `include_dir` | `0.7.3` | runtime | `zellij-client` | yes |
| `interprocess` | `2.2` | runtime | `zellij-client` | yes |
| `isahc` | `1.7.2` | runtime | `zellij-client` | yes |
| `lazy_static` | `1.4.0` | runtime | `zellij-client` | yes |
| `log` | `0.4.17` | runtime | `zellij-client` | yes |
| `nix` | `0.30` | runtime | `zellij-client` | yes |
| `num_cpus` | `1.16` | runtime | `zellij-client` | yes |
| `regex` | `1.5.5` | runtime | `zellij-client` | yes |
| `rustls` | `0.23.46` | runtime | `zellij-client` |  |
| `rustls-native-certs` | `0.8` | runtime | `zellij-client` |  |
| `rustls-pki-types` | `1` | runtime | `zellij-client` |  |
| `serde` | `1.0` | runtime | `zellij-client` | yes |
| `serde_json` | `1.0` | runtime | `zellij-client` | yes |
| `signal-hook` | `0.3` | runtime | `zellij-client` | yes |
| `time` | `0.3` | runtime | `zellij-client` |  |
| `tokio` | `1.40` | runtime | `zellij-client` | yes |
| `tokio-rustls` | `0.26` | runtime | `zellij-client` |  |
| `tokio-tungstenite` | `0.28` | runtime | `zellij-client` |  |
| `tokio-util` | `0.7.15` | runtime | `zellij-client` | yes |
| `tower-http` | `0.6.4` | runtime | `zellij-client` |  |
| `url` | `2.2.2` | runtime | `zellij-client` | yes |
| `urlencoding` | `2.1` | runtime | `zellij-client` |  |
| `uuid` | `1.4.1` | runtime | `zellij-client` | yes |
| `windows-sys` | `0.59` | runtime | `zellij-client` | yes |
| `zellij-utils` | `0.46.0` | runtime | `zellij-client` | yes |
| `clap` | `4.6` | dev | `zellij-client` | yes |
| `insta` | `1.48` | dev | `zellij-client` |  |
| `rcgen` | `0.14` | dev | `zellij-client` |  |
| `serde_json` | `1.0` | dev | `zellij-client` |  |
| `serial_test` | `3.5` | dev | `zellij-client` |  |
| `tempfile` | `3` | dev | `zellij-client` |  |
| `tokio` | `1.40` | dev | `zellij-client` | yes |
| `anyhow` | `1.0.70` | runtime | `zellij-integration-tests` | yes |
| `async-trait` | `0.1` | runtime | `zellij-integration-tests` | yes |
| `base64` | `0.22` | runtime | `zellij-integration-tests` |  |
| `clap` | `4.6` | runtime | `zellij-integration-tests` | yes |
| `crossbeam` | `0.8` | runtime | `zellij-integration-tests` |  |
| `insta` | `1.48` | runtime | `zellij-integration-tests` |  |
| `interprocess` | `2.2` | runtime | `zellij-integration-tests` | yes |
| `log` | `0.4.17` | runtime | `zellij-integration-tests` | yes |
| `regex` | `1.5.5` | runtime | `zellij-integration-tests` | yes |
| `tokio` | `1.40` | runtime | `zellij-integration-tests` | yes |
| `zellij-client` | `0.46.0` | runtime | `zellij-integration-tests` |  |
| `zellij-server` | `0.46.0` | runtime | `zellij-integration-tests` |  |
| `zellij-utils` | `0.46.0` | runtime | `zellij-integration-tests` | yes |
| `arboard` | `3.6` | dev | `zellij-integration-tests` | yes |
| `flate2` | `1.1.9` | dev | `zellij-integration-tests` |  |
| `futures-util` | `0.3.2` | dev | `zellij-integration-tests` |  |
| `isahc` | `1.7.2` | dev | `zellij-integration-tests` | yes |
| `serde_json` | `1.0` | dev | `zellij-integration-tests` | yes |
| `tempfile` | `3.2.0` | dev | `zellij-integration-tests` | yes |
| `tokio-tungstenite` | `0.28` | dev | `zellij-integration-tests` |  |
| `x11rb` | `0.13` | dev | `zellij-integration-tests` |  |
| `zellij-client` | `0.46.0` | dev | `zellij-integration-tests` |  |
| `zellij-server` | `0.46.0` | dev | `zellij-integration-tests` |  |
| `zellij-terminal` | `0.46.0` | dev | `zellij-integration-tests` |  |
| `ansi_term` | `0.12.1` | runtime | `zellij-server` | yes |
| `anyhow` | `1.0.70` | runtime | `zellij-server` | yes |
| `arrayvec` | `0.7.2` | runtime | `zellij-server` |  |
| `async-trait` | `0.1.50` | runtime | `zellij-server` |  |
| `base64` | `0.22` | runtime | `zellij-server` |  |
| `byteorder` | `1.4.3` | runtime | `zellij-server` |  |
| `bytes` | `1.11.1` | runtime | `zellij-server` |  |
| `chrono` | `0.4.19` | runtime | `zellij-server` | yes |
| `close_fds` | `0.3.2` | runtime | `zellij-server` |  |
| `crossbeam` | `0.8` | runtime | `zellij-server` |  |
| `daemonize` | `0.1` | runtime | `zellij-server` | yes |
| `flate2` | `1.1.9` | runtime | `zellij-server` |  |
| `highway` | `=1.2.0` | runtime | `zellij-server` |  |
| `interprocess` | `2.2` | runtime | `zellij-server` | yes |
| `isahc` | `1.7.2` | runtime | `zellij-server` | yes |
| `kasuari` | `0.4.12` | runtime | `zellij-server` |  |
| `kdl` | `4.5.0` | runtime | `zellij-server` | yes |
| `lazy_static` | `1.4.0` | runtime | `zellij-server` | yes |
| `libc` | `0.2` | runtime | `zellij-server` | yes |
| `log` | `0.4.17` | runtime | `zellij-server` | yes |
| `memchr` | `2.7` | runtime | `zellij-server` |  |
| `nix` | `0.30` | runtime | `zellij-server` | yes |
| `notify-debouncer-full` | `0.5` | runtime | `zellij-server` | yes |
| `num_cpus` | `1.16` | runtime | `zellij-server` | yes |
| `once_cell` | `1.19` | runtime | `zellij-server` |  |
| `png` | `0.17.16` | runtime | `zellij-server` |  |
| `prost` | `0.12.6` | runtime | `zellij-server` | yes |
| `regex` | `1.5.5` | runtime | `zellij-server` | yes |
| `serde` | `1.0` | runtime | `zellij-server` | yes |
| `serde_json` | `1.0` | runtime | `zellij-server` | yes |
| `signal-hook` | `0.3` | runtime | `zellij-server` | yes |
| `sixel-image` | `0.2.1` | runtime | `zellij-server` |  |
| `sixel-tokenizer` | `0.1.0` | runtime | `zellij-server` |  |
| `sysinfo` | `0.39.5` | runtime | `zellij-server` |  |
| `tempfile` | `3.2.0` | runtime | `zellij-server` | yes |
| `tokio` | `1.40` | runtime | `zellij-server` | yes |
| `unicode-segmentation` | `1.13.3` | runtime | `zellij-server` | yes |
| `unicode-width` | `0.2.2` | runtime | `zellij-server` | yes |
| `url` | `2.2.2` | runtime | `zellij-server` | yes |
| `uuid` | `1.4.1` | runtime | `zellij-server` | yes |
| `wasmi` | `1.1.0` | runtime | `zellij-server` |  |
| `wasmi_wasi` | `1.1.0` | runtime | `zellij-server` |  |
| `windows-sys` | `0.59` | runtime | `zellij-server` | yes |
| `zellij-utils` | `0.46.0` | runtime | `zellij-server` | yes |
| `insta` | `1.48` | dev | `zellij-server` |  |
| `tempfile` | `3.2.0` | dev | `zellij-server` |  |
| `wasmi` | `1.1.0` | dev | `zellij-server` |  |
| `anyhow` | `1.0.70` | runtime | `zellij-terminal` | yes |
| `arboard` | `3.6` | runtime | `zellij-terminal` | yes |
| `base64` | `0.22` | runtime | `zellij-terminal` |  |
| `block2` | `0.6` | runtime | `zellij-terminal` |  |
| `chrono` | `0.4.19` | runtime | `zellij-terminal` | yes |
| `clap` | `4.6` | runtime | `zellij-terminal` | yes |
| `dunce` | `1.0` | runtime | `zellij-terminal` |  |
| `fontdb` | `0.23` | runtime | `zellij-terminal` |  |
| `futures-util` | `0.3.2` | runtime | `zellij-terminal` |  |
| `glow` | `0.17` | runtime | `zellij-terminal` | yes |
| `glutin` | `0.32` | runtime | `zellij-terminal` | yes |
| `glutin-winit` | `0.5` | runtime | `zellij-terminal` | yes |
| `humantime` | `2.1.0` | runtime | `zellij-terminal` | yes |
| `interprocess` | `2.2` | runtime | `zellij-terminal` | yes |
| `kdl` | `4.5.0` | runtime | `zellij-terminal` | yes |
| `libc` | `0.2` | runtime | `zellij-terminal` | yes |
| `libloading` | `0.8` | runtime | `zellij-terminal` | yes |
| `log` | `0.4.17` | runtime | `zellij-terminal` | yes |
| `memmap2` | `0.9.11` | runtime | `zellij-terminal` |  |
| `miette` | `7.6` | runtime | `zellij-terminal` | yes |
| `objc2` | `0.6` | runtime | `zellij-terminal` |  |
| `objc2-app-kit` | `0.3` | runtime | `zellij-terminal` |  |
| `objc2-foundation` | `0.3` | runtime | `zellij-terminal` |  |
| `objc2-user-notifications` | `0.3` | runtime | `zellij-terminal` |  |
| `png` | `0.17` | runtime | `zellij-terminal` | yes |
| `serde` | `1.0` | runtime | `zellij-terminal` | yes |
| `serde_json` | `1.0` | runtime | `zellij-terminal` | yes |
| `signal-hook` | `0.3` | runtime | `zellij-terminal` | yes |
| `sixel-tokenizer` | `0.1.0` | runtime | `zellij-terminal` |  |
| `swash` | `0.2` | runtime | `zellij-terminal` | yes |
| `tokio` | `1.40` | runtime | `zellij-terminal` | yes |
| `tokio-tungstenite` | `0.28` | runtime | `zellij-terminal` |  |
| `unicode-width` | `0.2.2` | runtime | `zellij-terminal` | yes |
| `url` | `2.2.2` | runtime | `zellij-terminal` | yes |
| `wayland-client` | `0.31` | runtime | `zellij-terminal` |  |
| `wayland-protocols` | `0.32` | runtime | `zellij-terminal` |  |
| `windows` | `0.62` | runtime | `zellij-terminal` |  |
| `windows-sys` | `0.59` | runtime | `zellij-terminal` | yes |
| `winit` | `0.30` | runtime | `zellij-terminal` | yes |
| `zellij-client` | `0.46.0` | runtime | `zellij-terminal` |  |
| `zellij-utils` | `0.46.0` | runtime | `zellij-terminal` | yes |
| `alacritty_terminal` | `0.26` | dev | `zellij-terminal` | yes |
| `khronos-egl` | `6.0` | dev | `zellij-terminal` | yes |
| `tempfile` | `3.2.0` | dev | `zellij-terminal` | yes |
| `zellij-server` | `0.46.0` | dev | `zellij-terminal` | yes |
| `ansi_term` | `0.12.1` | runtime | `zellij-tile-utils` | yes |
| `prost` | `0.12.6` | runtime | `zellij-tile` | yes |
| `serde` | `1.0` | runtime | `zellij-tile` | yes |
| `serde_json` | `1.0` | runtime | `zellij-tile` | yes |
| `strum` | `0.28.0` | runtime | `zellij-tile` | yes |
| `strum_macros` | `0.28.0` | runtime | `zellij-tile` | yes |
| `unicode-width` | `0.2.2` | runtime | `zellij-tile` | yes |
| `zellij-utils` | `0.46.0` | runtime | `zellij-tile` | yes |
| `anyhow` | `1.0.70` | runtime | `zellij-utils` | yes |
| `backtrace` | `0.3.55` | runtime | `zellij-utils` |  |
| `base64` | `0.22` | runtime | `zellij-utils` |  |
| `bitflags` | `2.5.0` | runtime | `zellij-utils` |  |
| `clap` | `4.6` | runtime | `zellij-utils` | yes |
| `clap_complete` | `4.6` | runtime | `zellij-utils` |  |
| `colored` | `3.1` | runtime | `zellij-utils` |  |
| `colorsys` | `0.6.5` | runtime | `zellij-utils` |  |
| `crossbeam` | `0.8.1` | runtime | `zellij-utils` |  |
| `crossterm` | `0.29` | runtime | `zellij-utils` | yes |
| `curl-sys` | `0.4` | runtime | `zellij-utils` |  |
| `directories` | `6.0` | runtime | `zellij-utils` |  |
| `dunce` | `1.0` | runtime | `zellij-utils` |  |
| `humantime` | `2.1.0` | runtime | `zellij-utils` | yes |
| `include_dir` | `0.7.3` | runtime | `zellij-utils` |  |
| `interprocess` | `2.2` | runtime | `zellij-utils` | yes |
| `isahc` | `1.7.2` | runtime | `zellij-utils` | yes |
| `kdl` | `4.5.0` | runtime | `zellij-utils` |  |
| `lazy_static` | `1.4.0` | runtime | `zellij-utils` | yes |
| `libc` | `0.2` | runtime | `zellij-utils` | yes |
| `log` | `0.4.17` | runtime | `zellij-utils` | yes |
| `log4rs` | `1.4.0` | runtime | `zellij-utils` |  |
| `miette` | `7.6` | runtime | `zellij-utils` | yes |
| `names` | `0.14.0` | runtime | `zellij-utils` | yes |
| `nix` | `0.30` | runtime | `zellij-utils` | yes |
| `notify` | `8.2` | runtime | `zellij-utils` | yes |
| `openssl-sys` | `0.9.93` | runtime | `zellij-utils` |  |
| `percent-encoding` | `2.1.0` | runtime | `zellij-utils` |  |
| `prost` | `0.12.6` | runtime | `zellij-utils` | yes |
| `regex` | `1.5.5` | runtime | `zellij-utils` | yes |
| `rusqlite` | `0.41` | runtime | `zellij-utils` |  |
| `serde` | `1.0` | runtime | `zellij-utils` | yes |
| `serde_json` | `1.0` | runtime | `zellij-utils` | yes |
| `sha2` | `0.11` | runtime | `zellij-utils` | yes |
| `shellexpand` | `3.0.0` | runtime | `zellij-utils` |  |
| `strip-ansi-escapes` | `0.2.1` | runtime | `zellij-utils` | yes |
| `strum` | `0.28.0` | runtime | `zellij-utils` | yes |
| `strum_macros` | `0.28.0` | runtime | `zellij-utils` | yes |
| `suggest` | `0.5.1` | runtime | `zellij-utils` | yes |
| `tempfile` | `3.2.0` | runtime | `zellij-utils` | yes |
| `thiserror` | `2.0.18` | runtime | `zellij-utils` | yes |
| `tokio` | `1.40` | runtime | `zellij-utils` | yes |
| `tokio-stream` | `0.1` | runtime | `zellij-utils` |  |
| `tokio-util` | `0.7` | runtime | `zellij-utils` |  |
| `unicode-segmentation` | `1.13.3` | runtime | `zellij-utils` | yes |
| `unicode-width` | `0.2.2` | runtime | `zellij-utils` | yes |
| `url` | `2.2.2` | runtime | `zellij-utils` | yes |
| `uuid` | `1.4.1` | runtime | `zellij-utils` | yes |
| `winapi` | `0.3.9` | runtime | `zellij-utils` |  |
| `windows` | `0.62` | runtime | `zellij-utils` |  |
| `windows-sys` | `0.59` | runtime | `zellij-utils` | yes |
| `expect-test` | `1.4.1` | dev | `zellij-utils` |  |
| `insta` | `1.48` | dev | `zellij-utils` |  |

## npm

_none_
