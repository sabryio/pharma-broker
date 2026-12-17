//! The migration fingerprint, computed once per build.
//!
//! Editing a baseline migration is how this project changes a table while it is in development, and
//! on a database that already exists that edit is invisible: the version list is unchanged, `migrate`
//! reports success, and the old schema stays. A number that changes whenever the migration sources
//! change is what lets a database say whether it was built from the tree in front of it.
//!
//! The hash is written into the binary as an environment variable, so a container can check it too -
//! the image carries no migration files, only the fingerprint of the ones it was built from.

use std::fs;
use std::path::Path;

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");

    let mut names: Vec<String> = Vec::new();

    if let Ok(entries) = fs::read_dir(Path::new("database/migrations")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();

            if name.ends_with(".rs") {
                names.push(name);
            }
        }
    }

    names.sort();

    // FNV-1a over the names and the bytes: no dependencies, and a collision here would have to be
    // constructed rather than stumbled into.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;

    for name in &names {
        for byte in name.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }

        if let Ok(source) = fs::read(Path::new("database/migrations").join(name)) {
            for byte in source {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
    }

    println!("cargo::rustc-env=MIGRATION_FINGERPRINT={hash:016x}");
    println!("cargo::rustc-env=MIGRATION_COUNT={}", names.len());
}
