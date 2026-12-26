//! near.rs: find which of many points can be close to each other, without comparing all pairs. Standard library only, no
//! `unsafe`. From ultra-optimization (MIT). It only narrows down the candidates; your own test decides, so the answer stays
//! the same to the last bit.
//!
//! ```ignore
//! mod near;
//! let side = reach.max(0) + 1;   // must be larger than the reach; add 1 for whole numbers, or a little for floats
//! let near = near::Near::new(points.len(), |i| (points[i].0.div_euclid(side), points[i].1.div_euclid(side)));
//! // copy the coordinates in near.order, so that points of one cell lie next to each other in memory
//! let xs: Vec<i64> = near.order.iter().map(|&i| points[i as usize].0).collect();   // the same for ys
//! for cell in 0..near.cells() {                    // cells are independent: a good job for threads
//!     for a in near.own(cell) {                    // a, b: places in xs and ys; near.order[a] is the point's number
//!         for range in near.around(cell) {         // at most three ranges, the cell itself included
//!             for b in range { /* if a != b and your own test on xs, ys */ }
//!         }
//!     }
//! }
//! ```
//! For floats: `|i| ((x[i] / side).floor() as i64, (y[i] / side).floor() as i64)`. If a coordinate or the reach is so
//! large that your test overflows or loses digits, keep the old way for that input.

use std::ops::Range;

pub struct Near {
    /// The numbers of the points, sorted by cell, and in the old order within a cell
    pub order: Vec<u32>,
    keys: Vec<(i64, i64)>,
    starts: Vec<usize>,
}

impl Near {
    /// `cell(i)` is the column and row of point `i`. At most 2^32 - 1 points
    pub fn new(count: usize, cell: impl Fn(usize) -> (i64, i64)) -> Near {
        let count = u32::try_from(count).expect("too many points for near.rs");
        let mut all: Vec<((i64, i64), u32)> = (0..count).map(|i| (cell(i as usize), i)).collect();
        all.sort_unstable();
        let (mut keys, mut starts) = (vec![], vec![]);
        for (at, (key, _)) in all.iter().enumerate() {
            if keys.last() != Some(key) {
                keys.push(*key);
                starts.push(at);
            }
        }
        starts.push(all.len());
        Near { order: all.into_iter().map(|(_, i)| i).collect(), keys, starts }
    }
    /// How many cells hold at least one point
    pub fn cells(&self) -> usize {
        self.keys.len()
    }
    /// The places of the points in this cell
    pub fn own(&self, cell: usize) -> Range<usize> {
        self.starts[cell]..self.starts[cell + 1]
    }
    /// The places of every point in this cell and in the eight around it. A range can be empty
    pub fn around(&self, cell: usize) -> [Range<usize>; 3] {
        let (column, row) = self.keys[cell];
        [-1, 0, 1].map(|step| {
            // At the very edge of the numbers there is no next column
            let Some(column) = column.checked_add(step) else { return 0..0 };
            let from = self.keys.partition_point(|key| *key < (column, row.saturating_sub(1)));
            let more = self.keys[from..].iter().take(3).take_while(|key| **key <= (column, row.saturating_add(1))).count();
            self.starts[from]..self.starts[from + more]
        })
    }
}
