//! GoldSrc.rs Hub — unified game launcher, manifest manager, and CAS cache scaffold.

use std::path::Path;
use std::process::ExitCode;

use goldhub_manifest::GamePackageManifest;

/// Computes the canonical BLAKE3 hex digest for content-addressed asset deduplication (CAS).
#[must_use]
pub fn hash_asset_bytes(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// Loads and validates a `goldhub-manifest` TOML game package manifest from disk.
pub fn load_manifest(path: &Path) -> Result<GamePackageManifest, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|err| format!("failed to read {}: {err}", path.display()))?;
    GamePackageManifest::parse_str(&raw)
        .map_err(|err| format!("invalid manifest {}: {err}", path.display()))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("verify") {
        let Some(path) = args.get(1) else {
            eprintln!("Usage: goldsrc-hub verify <manifest.toml>");
            return ExitCode::FAILURE;
        };
        match load_manifest(Path::new(path)) {
            Ok(manifest) => {
                println!("OK: {} ({})", manifest.package.id, manifest.package.name);
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("Error: {err}");
                ExitCode::FAILURE
            }
        }
    } else {
        println!("GoldSrc.rs Hub v{}", env!("CARGO_PKG_VERSION"));
        println!("Unified launcher & manifest manager for GoldSrc.rs games.");
        println!("Usage:\n  goldsrc-hub verify <manifest.toml>");
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cas_blake3_hash_is_deterministic() {
        let h1 = hash_asset_bytes(b"goldsrc-v_ak47.mdl");
        let h2 = hash_asset_bytes(b"goldsrc-v_ak47.mdl");
        let h3 = hash_asset_bytes(b"goldsrc-v_m4a1.mdl");
        assert_eq!(h1, h2);
        assert_ne!(h1, h3);
        assert_eq!(h1.len(), 64);
    }
}
