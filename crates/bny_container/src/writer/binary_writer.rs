// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container binary writer type

use std::{
    io::{self, Write},
    num::TryFromIntError,
    range::Range,
};

use thiserror::Error;

/// Binary writer specific error mapping
#[derive(Debug, Error)]
pub enum BinaryWriterError {
    #[error("seek error: {0}")]
    Seek(io::Error),

    #[error("writing zeroes: {0}")]
    WriteZeroes(io::Error),

    #[error("writing bytes: {0}")]
    WriteBytes(io::Error),

    #[error("conversion: {0}")]
    IntegerConversion(#[from] TryFromIntError),

    #[error("overflow")]
    Overflow,

    #[error("patch region invalid or out of bounds")]
    InvalidPatchRegion,

    #[error("patch size mismatch: expected {expected} bytes, got {actual}")]
    PatchSizeMismatch { expected: u64, actual: u64 },
}

pub trait BinaryWriter: io::Write {
    /// Return the view-specific logical position
    fn logical_position(&self) -> u64;

    /// Determines if the initial stream position is aligned.
    /// You can verify ongoing alignment issues by checking required_padding
    /// is verifiably 0.
    fn is_aligned(&self) -> bool;

    /// Returns how much padding is required to restore alignment. If this value
    /// is 0 then alignment is currently maintained.
    fn required_padding(&self) -> u64;

    /// Return the absolute (stream) position
    fn absolute_position(&self) -> Result<u64, BinaryWriterError>;

    /// Write bytes at current position
    fn write_bytes(&mut self, bytes: &[u8]) -> Result<Range<u64>, BinaryWriterError>;

    /// Force alignment by zeroing
    fn align_zeroed(&mut self) -> Result<Range<u64>, BinaryWriterError>;

    /// Reserve `many` bytes with zeroing, returning the start+end range
    fn reserve(&mut self, many: usize) -> Result<Range<u64>, BinaryWriterError>;

    /// Patch the already reserved logical region with the new data
    fn patch(&mut self, region: Range<u64>, what: &[u8]) -> Result<(), BinaryWriterError>;
}

pub struct AlignedBinaryWriter<'a, const ALIGN: u64, W> {
    handle: &'a mut W,
    logical_start: u64,
    position: u64,
}

const N_ZEROES: u64 = 64;
static ZEROS: [u8; N_ZEROES as usize] = [0; N_ZEROES as usize];

impl<'a, const ALIGN: u64, W> AlignedBinaryWriter<'a, ALIGN, W>
where
    W: io::Seek + io::Write,
{
    pub fn new(handle: &'a mut W) -> Result<AlignedBinaryWriter<'a, ALIGN, W>, BinaryWriterError> {
        assert!(ALIGN > 0 && ALIGN.is_power_of_two());
        let logical_start = handle.stream_position().map_err(BinaryWriterError::Seek)?;
        Ok(Self {
            handle,
            logical_start,
            position: 0,
        })
    }

    /// Compute range for logical position + len
    fn compute_range(&self, len: usize) -> Result<Range<u64>, BinaryWriterError> {
        let start = self.logical_position();
        let len = len.try_into()?;
        let end = start.checked_add(len).ok_or(BinaryWriterError::Overflow)?;
        let size = Range { start, end };

        Ok(size)
    }

    /// Write the required number of zeroes to fix alignment
    pub fn write_zeroes(&mut self, mut many: u64) -> Result<Range<u64>, BinaryWriterError> {
        let rng = self.compute_range(many.try_into()?)?;
        while many > 0 {
            let n_zeroes = many.min(N_ZEROES);
            self.write_all(&ZEROS[..n_zeroes as usize])
                .map_err(BinaryWriterError::WriteZeroes)?;
            many -= n_zeroes;
        }
        Ok(rng)
    }
}

impl<'a, const ALIGN: u64, W> BinaryWriter for AlignedBinaryWriter<'a, ALIGN, W>
where
    W: io::Seek + io::Write,
{
    /// Compute padding required from current position
    #[inline]
    fn required_padding(&self) -> u64 {
        let missing = self.logical_position() & (ALIGN - 1);
        if missing == 0 { 0 } else { ALIGN - missing }
    }

    #[inline]
    fn logical_position(&self) -> u64 {
        self.position
    }

    #[inline]
    fn absolute_position(&self) -> Result<u64, BinaryWriterError> {
        self.logical_start
            .checked_add(self.position)
            .ok_or(BinaryWriterError::Overflow)
    }

    /// Write bytes, no alignment
    fn write_bytes(&mut self, bytes: &[u8]) -> Result<Range<u64>, BinaryWriterError> {
        let rng = self.compute_range(bytes.len())?;
        self.write_all(bytes)
            .map_err(BinaryWriterError::WriteBytes)?;
        Ok(rng)
    }

    /// Write leading zeroes up until the alignment barrier
    #[inline]
    fn align_zeroed(&mut self) -> Result<Range<u64>, BinaryWriterError> {
        self.write_zeroes(self.required_padding())
    }

    /// Reserve by writing zeroes at current position, returning the range for it
    #[inline]
    fn reserve(&mut self, many: usize) -> Result<Range<u64>, BinaryWriterError> {
        let size = self.write_zeroes(many.try_into()?)?;
        Ok(size)
    }

    /// Patch the original region
    fn patch(&mut self, region: Range<u64>, what: &[u8]) -> Result<(), BinaryWriterError> {
        if region.end < region.start || region.end > self.position {
            return Err(BinaryWriterError::InvalidPatchRegion);
        }

        let expected = region.end - region.start;
        let actual: u64 = what.len().try_into()?;
        if actual != expected {
            return Err(BinaryWriterError::PatchSizeMismatch { expected, actual });
        }

        let target = self
            .logical_start
            .checked_add(region.start)
            .ok_or(BinaryWriterError::Overflow)?;

        self.handle
            .seek(io::SeekFrom::Start(target))
            .map_err(BinaryWriterError::Seek)?;
        self.handle
            .write_all(what)
            .map_err(BinaryWriterError::WriteBytes)?;
        self.handle
            .seek(io::SeekFrom::Start(self.absolute_position()?))
            .map_err(BinaryWriterError::Seek)?;
        Ok(())
    }

    /// Returns true only if initial alignment is perfect
    #[inline]
    fn is_aligned(&self) -> bool {
        self.logical_start & (ALIGN - 1) == 0
    }
}

impl<'a, const ALIGN: u64, W> io::Write for AlignedBinaryWriter<'a, ALIGN, W>
where
    W: io::Seek + io::Write,
{
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let written = self.handle.write(buf)?;
        let many = written
            .try_into()
            .map_err(|_| io::Error::from(io::ErrorKind::FileTooLarge))?;
        self.position = self
            .position
            .checked_add(many)
            .ok_or(io::ErrorKind::FileTooLarge)?;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.handle.flush()
    }
}

pub type AlignedContainerWriter<'a, W> = AlignedBinaryWriter<'a, 8, W>;
pub type AlignedPayloadWriter<'a, W> = AlignedBinaryWriter<'a, 64, W>;
pub type AlignedBlobWriter<'a, W> = AlignedBinaryWriter<'a, 4096, W>;

#[cfg(test)]
mod tests {
    use std::io;

    use crate::writer::binary_writer::{AlignedContainerWriter, BinaryWriter};

    #[test]
    fn test_64() {
        let mut output = io::Cursor::new(Vec::<u8>::new());
        let mut writer =
            AlignedContainerWriter::new(&mut output).expect("couldnt instantiate writer");
        let blob = const { [0u8; 4] };
        writer.write_bytes(&blob).expect("couldnt write blob");
        let blob2 = const { [1u8; 4] };
        writer.align_zeroed().expect("couldnt zero align");
        writer.write_bytes(&blob2).expect("couldnt write bytes");

        let inner = output.into_inner();
        assert_eq!(inner.as_slice(), &[0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1]);
    }
}
