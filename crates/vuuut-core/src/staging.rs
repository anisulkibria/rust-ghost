//! Whether this site is a copy somebody is trying things out on.
//!
//! A hosting platform makes one by copying a whole site, with its members,
//! its payment keys and its connected accounts, and sets
//! `hostSettings.staging`. Such a copy must look and work like the real one
//! and do nothing to the outside world: no email to a member, no charge, no
//! webhook, no post on a social network. The keys stay in the database,
//! because the copy may be put back over the real site later, so everything
//! that would use one asks here first.
//!
//! A flag of the whole process, set once at the start: a process is one site,
//! and the places that send things out are far apart.
use std::sync::OnceLock;

static OF: OnceLock<String> = OnceLock::new();

/// Said once, at the start. `of` is the address of the real site.
pub fn set(of: &str) {
    let _ = OF.set(of.to_string());
}

pub fn from_host(host: &serde_json::Value) {
    if let Some(of) = host["staging"]["of"].as_str() {
        set(of);
    }
}

pub fn on() -> bool {
    OF.get().is_some()
}

/// The address of the site this is a copy of.
pub fn of() -> Option<&'static str> {
    OF.get().map(String::as_str)
}

/// What anybody is told who asks a staging copy to send something.
pub const REFUSED: &str = "This is a staging copy, so nothing is sent from it.";
