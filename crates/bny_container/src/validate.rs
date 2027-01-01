// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container validation APIs

use crate::{ContainerSchema, EntryKind, Error, Header, Identity, SchemaError, header};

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
