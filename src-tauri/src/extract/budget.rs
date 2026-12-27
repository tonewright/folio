// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Limits the memory that is used at once.

use crate::lock::lock;
use std::sync::{Condvar, Mutex, PoisonError};

/// An amount that is lent and given back. Whoever asks for more than is left waits.
pub struct Budget {
    whole: usize,
    left: Mutex<usize>,
    returned: Condvar,
}

/// A part of a [`Budget`], given back when it is dropped.
pub struct Lent<'a> {
    budget: &'a Budget,
    amount: usize,
}

impl Budget {
    pub fn new(whole: usize) -> Self {
        Self { whole, left: Mutex::new(whole), returned: Condvar::new() }
    }

    /// Lends `amount`, or all there is if that is less, once so much is left.
    pub fn lend(&self, amount: usize) -> Lent<'_> {
        let amount = amount.min(self.whole);
        let enough = self.returned.wait_while(lock(&self.left), |left| *left < amount);
        *enough.unwrap_or_else(PoisonError::into_inner) -= amount;
        Lent { budget: self, amount }
    }
}

impl Drop for Lent<'_> {
    fn drop(&mut self) {
        *lock(&self.budget.left) += self.amount;
        self.budget.returned.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    #[test]
    fn no_more_is_lent_at_once_than_there_is_and_too_much_waits_for_all() {
        let (budget, used, most) = (Budget::new(10), AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|scope| {
            for asked in [4, 5, 6, 99, 3, 10, 1, 7] {
                let (budget, used, most) = (&budget, &used, &most);
                scope.spawn(move || {
                    let lent = budget.lend(asked);
                    most.fetch_max(used.fetch_add(lent.amount, SeqCst) + lent.amount, SeqCst);
                    used.fetch_sub(lent.amount, SeqCst);
                });
            }
        });
        assert!(most.into_inner() <= 10);
        assert_eq!(*budget.left.lock().unwrap(), 10);
    }
}
