# GoldSrc.rs — Hub

Unified game launcher, mod/manifest manager, and content-addressed (CAS) asset cache for the **GoldSrc.rs** ecosystem.

> Looking for the Counter-Strike 1.6 game client & authoritative server? They now live in [**`goldsrc-rs/goldsrc-cstrike`**](https://github.com/goldsrc-rs/goldsrc-cstrike).

## Workspace Crates

| Crate | Responsibility |
| :--- | :--- |
| `crates/goldhub-manifest` | Declarative game/mod manifest schemas (TOML/KDL) and validation. |
| `crates/goldsrc-hub` | Unified launcher binary, manifest verification, and BLAKE3 CAS asset hashing. |

## Architecture Role

- **Engine**: [`goldsrc-engine`](https://github.com/goldsrc-rs/goldsrc-engine) — clean-room Rust engine (`pm_shared`, BSP30/MDL/WAD, VFS, netcode).
- **Hub (this repo)**: [`goldsrc-hub`](https://github.com/goldsrc-rs/goldsrc-hub) — unified launcher, game/mod profiles, manifest registry, and content-addressed asset deduplication across servers.
- **Games**: [`goldsrc-cstrike`](https://github.com/goldsrc-rs/goldsrc-cstrike) (and future mods) — per-game client + server binaries built on `goldsrc-engine`.

## Quick Verification

```bash
cargo test --workspace
cargo run -p goldsrc-hub -- --help
```

## License

Dual-licensed under **MIT** OR **Apache-2.0**.
