// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Works on several things at a time.

use std::iter;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::thread;

/// Returns what `make` returns for each of `items`, in their order. It works on several at a time.
pub fn each<T: Sync, R: Send>(items: &[T], make: impl Fn(&T) -> R + Sync) -> Vec<R> {
    each_with(items, || (), |(), item| make(item))
}

/// Does as [`each`] does. Each thread hands `make` a value of its own that `held` returns, and keeps it from one item to the
/// next.
pub fn each_with<T: Sync, R: Send, H>(
    items: &[T],
    held: impl Fn() -> H + Sync,
    make: impl Fn(&mut H, &T) -> R + Sync,
) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut held = held();
        let taken = iter::from_fn(|| Some(next.fetch_add(1, Relaxed)).filter(|&at| at < items.len()));
        taken.map(|at| (at, make(&mut held, &items[at]))).collect::<Vec<_>>()
    };
    let mut made: Vec<_> = thread::scope(|scope| {
        let hands = thread::available_parallelism().map_or(1, usize::from).min(items.len());
        let hands: Vec<_> = (0..hands).map(|_| scope.spawn(work)).collect();
        hands.into_iter().flat_map(|hand| hand.join().unwrap_or_else(|panic| resume_unwind(panic))).collect()
    });
    made.sort_by_key(|(at, _)| *at);
    made.into_iter().map(|(_, made)| made).collect()
}
