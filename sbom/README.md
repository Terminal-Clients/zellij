# SBOM

Software bill of materials for the fork `Terminal-Clients/zellij`, generated for `INFOSEC-30776`
(information-security request of 2026-12-04: describe where the software is used and provide manifests that a
scanner can read).

Commit: `22d567f`.

| File | Contents |
|---|---|
| `sbom/cyclonedx-zellij-22d567f.json` | 1295 components |

`direct-dependencies.md` lists the direct declarations (runtime, dev, build) from `Cargo.toml` / `package.json`
at the same commit - the security report was about **direct** dependencies, and an SBOM alone mixes them with
transitive ones.

## Reproduce

```sh
syft dir:. -o cyclonedx-json@1.6=sbom/cyclonedx-zellij-22d567f.json \
  --source-name zellij --source-version 22d567f \
  --exclude './.git/**' --exclude './target/**' --exclude './node_modules/**' --exclude './sbom/**'
```

Versions: syft 1.57.2, CycloneDX 1.6 JSON. Every file validates against
`bom-1.6.schema.json` with 0 errors (python-jsonschema 4.26.0).

## Why a scanner may fail on this repository

The repository has two Rust lockfiles: `Cargo.lock` (format version 4) and
`example/distribution/Cargo.lock`, plus `zellij-utils/src/vendored/termwiz`, a vendored crate tree. A scanner that
expects exactly one lockfile, or that tries to resolve the vendored sources, can fail on the repository.

Recommendation for the information-security scanner: scan the CycloneDX file (or `direct-dependencies.md` for the
direct set) instead of walking the repository for lockfiles.

## Current findings (OSV database, 2026-12-07)

`osv-scanner` 2.7.1 parses the lockfiles of this repository without errors and reports **29** advisories in the
following packages:

| Package | Version | Advisories | Manifest |
|---|---|---|---|
| `cookie` | `0.18.1` | 2 | `zellij/Cargo.lock` |
| `cookie` | `0.18.1` | 2 | `zellij/example/distribution/Cargo.lock` |
| `ansi_term` | `0.12.1` | 1 | `zellij/Cargo.lock` |
| `ansi_term` | `0.12.1` | 1 | `zellij/example/distribution/Cargo.lock` |
| `anyhow` | `1.0.95` | 1 | `zellij/example/distribution/Cargo.lock` |
| `cap-primitives` | `3.4.4` | 1 | `zellij/example/distribution/Cargo.lock` |
| `chrono` | `0.4.39` | 1 | `zellij/Cargo.lock` |
| `chrono` | `0.4.39` | 1 | `zellij/example/distribution/Cargo.lock` |
| `crossbeam-epoch` | `0.9.8` | 1 | `zellij/example/distribution/Cargo.lock` |
| `derivative` | `2.2.0` | 1 | `zellij/example/distribution/Cargo.lock` |
| `h2` | `0.4.15` | 1 | `zellij/example/distribution/Cargo.lock` |
| `humantime` | `2.1.0` | 1 | `zellij/Cargo.lock` |
| `humantime` | `2.1.0` | 1 | `zellij/example/distribution/Cargo.lock` |
| `instant` | `0.1.12` | 1 | `zellij/Cargo.lock` |
| `instant` | `0.1.12` | 1 | `zellij/example/distribution/Cargo.lock` |
| `libsqlite3-sys` | `0.27.0` | 1 | `zellij/example/distribution/Cargo.lock` |
| `libz-sys` | `1.1.8` | 1 | `zellij/Cargo.lock` |
| `libz-sys` | `1.1.8` | 1 | `zellij/example/distribution/Cargo.lock` |
| `pin-utils` | `0.1.0` | 1 | `zellij/Cargo.lock` |
| `pin-utils` | `0.1.0` | 1 | `zellij/example/distribution/Cargo.lock` |
| `rustix` | `1.1.2` | 1 | `zellij/example/distribution/Cargo.lock` |
| `rustls-pemfile` | `2.2.0` | 1 | `zellij/example/distribution/Cargo.lock` |
| `tokio` | `1.44.2` | 1 | `zellij/example/distribution/Cargo.lock` |
| `ttf-parser` | `0.25.1` | 1 | `zellij/Cargo.lock` |
| `ttf-parser` | `0.25.1` | 1 | `zellij/example/distribution/Cargo.lock` |
| `url` | `2.5.4` | 1 | `zellij/Cargo.lock` |
| `url` | `2.5.4` | 1 | `zellij/example/distribution/Cargo.lock` |

Dev-only and test-fixture manifests are marked by their path; they are not part of the shipped artifact.
