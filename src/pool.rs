use rand::distr::weighted::Error as WeightError;
use rand::distr::weighted::WeightedIndex;
use rand::prelude::*;
use roaring::RoaringBitmap;
use std::fmt::Debug;
use std::ops::Range;
use std::ops::RangeBounds;

#[derive(Debug)]
pub struct RoaringList {
    pub mask: RoaringBitmap,
    pub segments: Vec<Range<u32>>,
    pub weights: WeightedIndex<u32>,
}

impl RoaringList {
    pub fn new(total: u32, cuts: &[u32], weights: Vec<u32>) -> Result<Self, WeightError> {
        let mut mask = RoaringBitmap::new();
        mask.insert_range(0..total);

        let mut segments = Vec::new();
        let mut prev = 0;
        for &cut in cuts {
            segments.push(prev..cut);
            prev = cut;
        }
        segments.push(prev..total);

        Ok(Self {
            mask,
            segments,
            weights: WeightedIndex::new(weights)?,
        })
    }

    pub fn punch<T: RangeBounds<u32>>(&mut self, range: T) -> () {
        self.mask.remove_range(range);

        for (i, seg) in self.segments.iter().enumerate() {
            if self.mask.range_cardinality(seg.clone()) == 0 {
                let _ = self.weights.update_weights(&[(i, &0)]);
            }
        }
    }

    pub fn randomize(&self) -> Option<u32> {
        let rng = &mut rand::rng();
        let seg = &self.segments[self.weights.sample(rng)];

        let avail: u32 = self.mask.range_cardinality(seg.clone()).try_into().ok()?;
        if avail == 0 {
            return None;
        }

        let before: u32 = if seg.start == 0 {
            0
        } else {
            self.mask.rank(seg.start - 1).try_into().ok()?
        };

        let chosen = self.mask.select(before + rng.random_range(0..avail))?;

        Some(chosen + 1)
    }
}
