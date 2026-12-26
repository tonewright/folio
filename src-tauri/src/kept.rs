// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A cache of the last value made.

use anyhow::Result;
use std::sync::{Arc, Mutex, PoisonError};

/// Keeps the last value made, by its key.
pub struct Kept<K, V>(Mutex<Option<Slot<K, V>>>);

/// A value that is made once. Whoever asks for it meanwhile waits for it.
struct Slot<K, V> {
    key: K,
    value: Arc<Mutex<Option<Arc<V>>>>,
}

impl<K, V> Default for Kept<K, V> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<K: PartialEq + Clone, V> Kept<K, V> {
    /// Returns the value of `key`, calling `make` if it is not the one kept. A failure is not kept.
    pub fn get(&self, key: &K, make: impl FnOnce() -> Result<V>) -> Result<Arc<V>> {
        let value = {
            let mut slot = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            match &*slot {
                Some(held) if held.key == *key => held.value.clone(),
                _ => slot.insert(Slot { key: key.clone(), value: Arc::default() }).value.clone(),
            }
        };
        let mut value = value.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(value) = &*value {
            return Ok(value.clone());
        }
        Ok(value.insert(Arc::new(make()?)).clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_made_once_until_another_key_is_asked_for_and_a_failure_is_tried_again() {
        let kept = Kept::default();
        let get = |key, make: Result<i32>| kept.get(&key, || make).map(|value| *value).ok();
        assert_eq!(get("a", Err(anyhow::anyhow!("busy"))), None);
        assert_eq!([get("a", Ok(1)), get("a", Ok(2)), get("b", Ok(3)), get("a", Ok(4))], [1, 1, 3, 4].map(Some));
    }
}
