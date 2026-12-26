//! Shared imports for the internal modules.
//!
//! The crate is split by domain, but many legacy functions still share common
//! standard-library types while the deeper API boundaries are being tightened.

pub use std::collections::{BTreeMap, BTreeSet, HashMap};
#[cfg(feature = "cli-workflows")]
pub use std::env;
pub use std::ffi::OsStr;
pub use std::fs;
pub use std::path::{Path, PathBuf};
