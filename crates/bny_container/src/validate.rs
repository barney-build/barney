// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container validation APIs

use crate::{
    BlobSchema, ContainerSchema, DirectoryEntry, EntryKind, Error, Header, Identity, PayloadSchema,
    SchemaError, header,
};

/// Validate the set of payloads vs the schema requirements
pub fn payloads<'a, S, I>(payloads: I) -> Result<(), Error>
where
    S: ContainerSchema,
    I: Iterator<Item = &'a Identity> + Clone,
{
    validate_identities(S::ID, S::PAYLOADS, EntryKind::Payload, payloads)
}

/// Validate the set of blobs vs the schema requirements
pub fn blobs<'a, S, I>(blobs: I) -> Result<(), Error>
where
    S: ContainerSchema,
    I: Iterator<Item = &'a Identity> + Clone,
{
    validate_identities(S::ID, S::BLOBS, EntryKind::Blob, blobs)
}

/// Internal helper to help validate blobs vs payloads with identity sets
fn validate_identities<'a, I>(
    schema_id: &'static str,
    schema_def: &'static [Identity],
    kind: EntryKind,
    provided: I,
) -> Result<(), Error>
where
    I: Iterator<Item = &'a Identity> + Clone,
{
    let mut schema_iter = schema_def.iter();
    let mut head = schema_iter.next();

    while let Some(ident) = head {
        let occurences = provided.clone().filter(|i| **i == *ident).count();

        match occurences {
            0 => {
                return Err(Error::Schema(SchemaError::MissingEntry {
                    schema: schema_id,
                    identity: *ident,
                    kind,
                }));
            }
            1 => head = schema_iter.next(),
            many => {
                return Err(Error::Schema(SchemaError::DuplicateEntry {
                    schema: schema_id,
                    identity: *ident,
                    occurrence: many,
                    kind,
                }));
            }
        }
    }

    // Consider trace/reporting all.
    let mut illegals = provided
        .enumerate()
        .filter(|(_, p)| schema_def.iter().find(|s| **s == **p).is_none());

    if let Some((position, identity)) = illegals.next() {
        return Err(Error::Schema(SchemaError::IllegalEntry {
            schema: schema_id,
            position,
            identity: *identity,
            kind,
        }));
    }

    Ok(())
}

/// Validate a header against the container schema
pub fn header<S>(header: &Header) -> Result<(), Error>
where
    S: ContainerSchema,
{
    // Verify reported version
    if header.version() != S::VERSION {
        return Err(Error::Schema(SchemaError::VersionMismatch {
            expected: S::VERSION,
            encountered: header.version(),
        }));
    }

    // verify reported identity
    if header.identity() != S::IDENTITY {
        return Err(Error::Schema(SchemaError::IdentityMismatch {
            expected: S::IDENTITY,
            encountered: header.identity(),
        }));
    }

    Ok(())
}

/// Validate the *envelope* itself.
/// Currently this just verifies the core_length vs written length & header bits
pub fn envelope(header: &Header, file_size: u64) -> Result<(), Error> {
    if *header.magic() != header::MAGIC {
        return Err(Error::InvalidMagic {
            expected: header::MAGIC,
            encountered: *header.magic(),
        });
    }

    if file_size < header.core_length() {
        return Err(Error::InvalidCoreLength {
            expected: header.core_length(),
            encountered: file_size,
        });
    }

    Ok(())
}

/// Verify the extents for payloads + blobs to not overlap
pub fn extents<'a, I>(payloads: I, blobs: I) -> Result<(), Error>
where
    I: Iterator<Item = &'a DirectoryEntry>,
{
    let mut all_data = payloads
        .map(|p| (EntryKind::Payload, p))
        .chain(blobs.map(|b| (EntryKind::Blob, b)))
        .collect::<Vec<_>>();
    all_data.sort_unstable_by_key(|(_, k)| k.offset.get());

    let mut peeker = all_data.into_iter().peekable();

    while let Some((kind, entry)) = peeker.next() {
        let usable_end =
            entry
                .offset()
                .checked_add(entry.length())
                .ok_or(Error::SectionOverflow {
                    identity: entry.identity(),
                    kind,
                })?;
        if let Some((_, next)) = peeker.peek()
            && usable_end > next.offset()
        {
            return Err(Error::SectionOverlap {
                kind,
                offset_first: entry.offset(),
                offset_second: next.offset(),
                length_first: entry.length(),
                identity_first: entry.identity(),
                identity_second: next.identity(),
            });
        }
    }

    Ok(())
}

/// Validates a single directory entry (basically just version right now)
fn directory_entry(
    schema_id: &'static str,
    version: u32,
    kind: EntryKind,
    entry: &DirectoryEntry,
) -> Result<(), Error> {
    if version != entry.version() {
        return Err(Error::Schema(SchemaError::IllegalEntryVersion {
            schema: schema_id,
            kind,
            expected: version,
            encountered: entry.version(),
        }));
    }
    Ok(())
}

/// Validate a single blob directory entry
pub fn blob<S>(entry: &DirectoryEntry) -> Result<(), Error>
where
    S: BlobSchema,
{
    directory_entry(S::ID, S::VERSION, EntryKind::Blob, entry)
}

/// Validate a single payload directory entry
pub fn payload<S>(entry: &DirectoryEntry) -> Result<(), Error>
where
    S: PayloadSchema,
{
    directory_entry(S::ID, S::VERSION, EntryKind::Payload, entry)
}
