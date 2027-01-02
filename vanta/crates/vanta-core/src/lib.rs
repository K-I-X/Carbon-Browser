//! Everything in VANTA that is not tied to an operating system. The Windows program (`crates/vanta`) calls into this;
//! a macOS or Linux program would call into the same code.
pub mod api;
