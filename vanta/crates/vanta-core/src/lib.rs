//! Everything in VANTA that is not tied to an operating system. The Windows program (`crates/vanta`) calls into this;
//! a macOS or Linux program would call into the same code.
pub mod address;
pub mod api;
pub mod calc;
pub mod fuzzy;
pub mod keys;
pub mod route;
pub mod settings;
pub mod store;
pub mod tabs;
pub mod text;
pub mod tools;

#[cfg(test)]
mod seen;

/// 64 random bits as 13 letters and digits.
pub fn new_id() -> api::Id {
    use std::hash::{BuildHasher, Hasher, RandomState};
    // The standard library keys each `RandomState` from the system's randomness. An id only has to be unique, not secret.
    let mut n = RandomState::new().build_hasher().finish();
    let mut id = String::with_capacity(13);
    for _ in 0..13 {
        id.push(char::from(b"0123456789abcdefghjkmnpqrstvwxyz"[(n & 31) as usize]));
        n >>= 5;
    }
    id
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids_dont_repeat() {
        let ids: std::collections::HashSet<_> = (0..10_000).map(|_| super::new_id()).collect();
        assert_eq!(ids.len(), 10_000);
        assert!(ids.iter().all(|id| id.len() == 13));
    }
}
