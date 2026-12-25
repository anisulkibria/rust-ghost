//! Work that must not be cut off.
//!
//! On a hosting platform a site nobody is visiting is stopped to free memory.
//! Most of the time that costs nothing, but a newsletter going out to ten
//! thousand people is minutes of work with no visitor in sight. Whatever does
//! such work holds a [`Working`] while it runs, and the platform asks
//! [`now`] before it stops anything.
use std::collections::BTreeMap;
use std::sync::Mutex;

static WORK: Mutex<BTreeMap<&'static str, usize>> = Mutex::new(BTreeMap::new());

fn work() -> std::sync::MutexGuard<'static, BTreeMap<&'static str, usize>> {
    WORK.lock().unwrap_or_else(|p| p.into_inner())
}

/// Held for as long as the work lasts. Dropping it, however the work ends, is
/// what says it is over.
#[must_use]
pub struct Working(&'static str);

/// Say that something is under way, in words a person would use: `"sending a
/// newsletter"`.
pub fn working(what: &'static str) -> Working {
    *work().entry(what).or_default() += 1;
    Working(what)
}

impl Drop for Working {
    fn drop(&mut self) {
        let mut work = work();
        if let Some(n) = work.get_mut(self.0) {
            *n -= 1;
            if *n == 0 {
                work.remove(self.0);
            }
        }
    }
}

/// Everything under way.
pub fn now() -> Vec<&'static str> {
    work().keys().copied().collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn work_is_listed_until_the_last_of_it_ends() {
        let a = super::working("testing");
        let b = super::working("testing");
        assert!(super::now().contains(&"testing"));
        drop(a);
        assert!(super::now().contains(&"testing"), "one is still going");
        drop(b);
        assert!(!super::now().contains(&"testing"));
    }
}
