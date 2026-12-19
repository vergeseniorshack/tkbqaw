// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Enhance records and publication contracts.
pub mod record;
pub use record::*;
#[cfg(feature = "native")]
pub mod parameters;
