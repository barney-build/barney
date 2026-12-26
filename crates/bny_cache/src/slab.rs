// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Generational slab allocator backed by `AddressMask`.
//! Currently the only interesting allocation policy in barney
//! is for bytes, ie document storage, as a backing for a source
//! file when smaller than a typical mmap limit

use bny_bits::{AddressMask, SLOTS};
use thiserror::Error;

pub const PAGE_SIZE: usize = 1024 * 256;
pub const CHUNK_SIZE: usize = 1024;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum Error {
    #[error("allocation failure")]
    Allocation,
    #[error("stale or invalid lease")]
    InvalidLease,
}

/// Lease encapsution
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Lease {
    slab: u8,
    start: u8,
    bits: u16,
    len: usize,
    generation: u32,
}

/// Generational based masking
struct Mask {
    bits: AddressMask,
    gens: [u32; SLOTS],
}

impl Mask {
    /// Default initialised mask
    fn new() -> Self {
        Self {
            bits: AddressMask::default(),
            gens: [0; SLOTS],
        }
    }

    /// Allocate count units in slab with len
    fn alloc(&mut self, slab: u8, count: usize, len: usize) -> Option<Lease> {
        let start = self
            .bits
            .free_regions()
            .find(|r| r.end - r.start >= count)?
            .start;
        let end = start + count;
        let generation = self.gens[start..end]
            .iter()
            .copied()
            .max()
            .unwrap_or(0)
            .wrapping_add(1);
        self.gens[start..end].fill(generation);
        self.bits.set_range(start, end, true);
        Some(Lease {
            slab,
            start: start as u8,
            bits: count as u16,
            len,
            generation,
        })
    }

    /// Returns true if a lease is valid
    fn valid(&self, lease: Lease) -> bool {
        let start = lease.start as usize;
        let end = start + lease.bits as usize;
        lease.bits > 0
            && end <= SLOTS
            && (start..end).all(|i| self.bits.get(i as u8) && self.gens[i] == lease.generation)
    }

    /// Free a lease
    fn free(&mut self, lease: Lease) -> Result<(), Error> {
        if !self.valid(lease) {
            return Err(Error::InvalidLease);
        }
        let start = lease.start as usize;
        let end = start + lease.bits as usize;
        for g in &mut self.gens[start..end] {
            *g = g.wrapping_add(1);
        }
        self.bits.set_range(start, end, false);
        Ok(())
    }
}

/// Single 256kib byte slab
pub struct ByteSlab {
    data: Box<[u8; PAGE_SIZE]>,
    mask: Mask,
}

/// Byte storage oriented allocation (source data etc)
pub struct ByteAllocator {
    slabs: [Option<ByteSlab>; SLOTS],
}

impl Default for ByteAllocator {
    fn default() -> Self {
        Self {
            slabs: [const { None }; SLOTS],
        }
    }
}

impl ByteAllocator {
    /// Allocate a series of bytes
    pub fn allocate(&mut self, len: usize) -> Result<Lease, Error> {
        if len == 0 || len > PAGE_SIZE {
            return Err(Error::Allocation);
        }
        let bits = len.div_ceil(CHUNK_SIZE);

        for (i, slot) in self.slabs.iter_mut().enumerate() {
            if let Some(slab) = slot
                && let Some(lease) = slab.mask.alloc(i as u8, bits, len)
            {
                return Ok(lease);
            }
        }

        let (i, slot) = self
            .slabs
            .iter_mut()
            .enumerate()
            .find(|(_, s)| s.is_none())
            .ok_or(Error::Allocation)?;
        let data = vec![0u8; PAGE_SIZE]
            .into_boxed_slice()
            .try_into()
            .map_err(|_| Error::Allocation)?;
        let slab = slot.insert(ByteSlab {
            data,
            mask: Mask::new(),
        });
        slab.mask.alloc(i as u8, bits, len).ok_or(Error::Allocation)
    }

    /// Immutable data access for a lease
    pub fn get(&self, lease: Lease) -> Option<&[u8]> {
        let slab = self.slabs.get(lease.slab as usize)?.as_ref()?;
        slab.mask.valid(lease).then_some(())?;
        let base = lease.start as usize * CHUNK_SIZE;
        slab.data.get(base..base + lease.len)
    }

    /// Mutable data access for a lease
    pub fn get_mut(&mut self, lease: Lease) -> Option<&mut [u8]> {
        let slab = self.slabs.get_mut(lease.slab as usize)?.as_mut()?;
        slab.mask.valid(lease).then_some(())?;
        let base = lease.start as usize * CHUNK_SIZE;
        slab.data.get_mut(base..base + lease.len)
    }

    /// Free a given lease
    pub fn free(&mut self, lease: Lease) -> Result<(), Error> {
        let slab = self
            .slabs
            .get_mut(lease.slab as usize)
            .and_then(Option::as_mut)
            .ok_or(Error::InvalidLease)?;
        slab.mask.free(lease)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use bny_bits::SLOTS;

    use crate::slab::{ByteAllocator, CHUNK_SIZE, Error, PAGE_SIZE};

    #[test]
    fn basic() {
        let mut storage = ByteAllocator::default();
        let kib2 = storage.allocate(2 * 1024).unwrap();
        let data = storage.get(kib2).unwrap();
        assert_eq!(data.len(), 2 * 1024);
    }

    #[test]
    fn allocate_write_read_multiple_live_leases() {
        let mut alloc = ByteAllocator::default();

        let small = alloc.allocate(13).unwrap();
        let multi = alloc.allocate(2 * CHUNK_SIZE + 17).unwrap();

        let small_buf = alloc.get_mut(small).unwrap();
        assert_eq!(small_buf.len(), 13);
        small_buf.copy_from_slice(b"hello, world!");

        let multi_buf = alloc.get_mut(multi).unwrap();
        assert_eq!(multi_buf.len(), 2 * CHUNK_SIZE + 17);
        multi_buf.fill(0x5A);

        // Both leases stay valid and isolated at the same time.
        assert_eq!(alloc.get(small), Some(&b"hello, world!"[..]));
        assert!(alloc.get(multi).unwrap().iter().all(|&b| b == 0x5A));
    }

    #[test]
    fn stale_lease_and_double_free_rejected_after_reuse() {
        let mut alloc = ByteAllocator::default();

        let first = alloc.allocate(2 * CHUNK_SIZE).unwrap();
        alloc.get_mut(first).unwrap().fill(0xAA);

        alloc.free(first).unwrap();
        assert_eq!(alloc.free(first), Err(Error::InvalidLease));
        assert!(alloc.get(first).is_none());
        assert!(alloc.get_mut(first).is_none());

        // Next allocation reuses the same starting bit with a new generation.
        let reused = alloc.allocate(2 * CHUNK_SIZE).unwrap();
        assert_eq!(reused.slab, first.slab);
        assert_eq!(reused.start, first.start);
        assert_ne!(reused.generation, first.generation);

        alloc.get_mut(reused).unwrap().fill(0xBB);
        assert!(alloc.get(first).is_none());
        assert_eq!(alloc.free(first), Err(Error::InvalidLease));
        assert!(alloc.get(reused).unwrap().iter().all(|&b| b == 0xBB));
    }

    #[test]
    fn coalesces_adjacent_frees_and_handles_full_page() {
        let mut alloc = ByteAllocator::default();

        // Zero and over-page requests fail cleanly.
        assert_eq!(alloc.allocate(0), Err(Error::Allocation));
        assert_eq!(alloc.allocate(PAGE_SIZE + 1), Err(Error::Allocation));

        // Split slab 0 across three adjacent spans, free all three, then claim all 256 KiB.
        let a = alloc.allocate(64 * CHUNK_SIZE).unwrap();
        let b = alloc.allocate(64 * CHUNK_SIZE).unwrap();
        let c = alloc.allocate(128 * CHUNK_SIZE).unwrap();
        assert_eq!((a.slab, b.slab, c.slab), (0, 0, 0));

        // Slab 0 is full, so the next request spills onto slab 1.
        let spill = alloc.allocate(CHUNK_SIZE).unwrap();
        assert_eq!(spill.slab, 1);

        // Free out of order so adjacent runs coalesce back to 0..256 on slab 0.
        alloc.free(b).unwrap();
        alloc.free(a).unwrap();
        alloc.free(c).unwrap();

        let whole = alloc.allocate(PAGE_SIZE).unwrap();
        assert_eq!(whole.slab, 0);
        assert_eq!(whole.start, 0);
        assert_eq!(whole.bits, SLOTS as u16);
        assert_eq!(alloc.get(whole).unwrap().len(), PAGE_SIZE);

        // Previous sub-leases stay dead even though `whole` covers their bits.
        assert!(alloc.get(a).is_none());
        assert!(alloc.get(b).is_none());
        assert!(alloc.get(c).is_none());
    }
}
