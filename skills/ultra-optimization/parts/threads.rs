//! threads.rs: spread independent work over all cores, with the results in order. Standard library only, no `unsafe`.
//! From ultra-optimization (MIT). The answer does not depend on the number of threads, as long as each piece depends only
//! on its number and on data that nobody changes.
//!
//! ```ignore
//! mod threads;
//! let rows: Vec<Row> = threads::map(count, |i| work(i));              // results in the order of i
//! threads::fill(&mut picture, width, |y, row| draw(y, row));          // each piece writes its own part of one buffer
//! let parts = threads::map(texts.len(), |i| read(texts[i]));          // where texts = threads::lines(&bytes, 64)
//! ```
//! Give each piece at least 0.1 ms of work: hand out blocks of items, not single items. For sums of floats, use a fixed
//! block size and add the blocks in order. A panic in a piece ends the program as it would without threads.

use std::num::NonZero;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, NonZero::get)
}

/// `work(0)`, `work(1)`, ... on all cores. Whoever is free takes the next one
pub fn map<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let hands = cores().min(count);
    if hands <= 1 {
        return (0..count).map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let hand = || {
        let mut mine = vec![];
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= count {
                return mine;
            }
            mine.push((i, work(i)));
        }
    };
    let mut all = std::thread::scope(|scope| {
        let others: Vec<_> = (1..hands).map(|_| scope.spawn(hand)).collect();
        let mut all = hand();
        for other in others {
            all.extend(other.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)));
        }
        all
    });
    all.sort_unstable_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, result)| result).collect()
}

/// Cuts `out` into pieces of `size` items (the last one may be shorter), and lets `work(number of the piece, piece)` fill
/// them on all cores
pub fn fill<T: Send>(out: &mut [T], size: usize, work: impl Fn(usize, &mut [T]) + Sync) {
    let size = size.max(1);
    let hands = cores().min(out.len().div_ceil(size));
    if hands <= 1 {
        return out.chunks_mut(size).enumerate().for_each(|(i, piece)| work(i, piece));
    }
    let pieces = Mutex::new(out.chunks_mut(size).enumerate());
    let hand = || {
        loop {
            // The lock is open again before the work starts
            let next = pieces.lock().map_or(None, |mut pieces| pieces.next());
            let Some((i, piece)) = next else { return };
            work(i, piece);
        }
    };
    std::thread::scope(|scope| {
        (1..hands).for_each(|_| drop(scope.spawn(hand)));
        hand();
    });
}

/// Cuts text into about `count` pieces that end after a line break. Joined together, they are the text again
pub fn lines(text: &[u8], count: usize) -> Vec<&[u8]> {
    let size = text.len().div_ceil(count.max(1)).max(1);
    let (mut rest, mut all) = (text, vec![]);
    while !rest.is_empty() {
        let from = size.min(rest.len()) - 1;
        let end = rest[from..].iter().position(|&b| b == b'\n').map_or(rest.len(), |at| from + at + 1);
        let (piece, more) = rest.split_at(end);
        all.push(piece);
        rest = more;
    }
    all
}
