//! Pure domain logic for WinSetly. No I/O, no platform calls: everything in
//! this crate is deterministic and unit-tested, so the WinPE agent and the
//! server share exactly the same rules.

pub mod apps;
pub mod disk;
pub mod diskpart;
pub mod error;
pub mod hostname;
pub mod partition;
pub mod plan;
pub mod profile;
pub mod state;
pub mod theme;
pub mod unattend;

pub use error::{Error, Result};
