//! P53 runtime session planning and evidence collection.
//!
//! This does not silently launch or click through HOI4. It records the exact
//! game/mod/log evidence needed for a runtime smoke and lets a later desktop
//! runner provide interactive automation.

use crate::*;

pub fn default_hoi4_launcher_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Documents")
        .join("Paradox Interactive")
        .join("Hearts of Iron IV")
        .join("mod")
}

pub fn default_hoi4_logs_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Documents")
        .join("Paradox Interactive")
        .join("Hearts of Iron IV")
        .join("logs")
}
