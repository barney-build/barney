// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney container encapsulation

use crate::{ContainerSchema, ContainerView, EntryKind, Error, SchemaError};

/// A container is simply a way to materialise a container *view*
pub struct Container<'a> {
    bytes: &'a [u8],
}

impl<'a> Container<'a> {
    /// Return a new container for the bytes
    pub fn new(bytes: &'a [u8]) -> Container<'a> {
        Container { bytes }
    }

    /// Return a container oriented view of the storage and allow the underlying
    /// schema to validate it
    pub fn view<S: ContainerSchema>(&'a self) -> Result<S::View<'a>, Error> {
        let view = ContainerView::new(self.bytes)?;

        // Ensure header identity matches
        if view.header().identity() != S::IDENTITY {
            return Err(Error::Schema(SchemaError::IdentityMismatch {
                expected: S::IDENTITY,
                encountered: view.header().identity(),
            }));
        }

        // Ensure header version matches
        if view.header().version() != S::VERSION {
            return Err(Error::Schema(SchemaError::VersionMismatch {
                expected: S::VERSION,
                encountered: view.header().version(),
            }));
        }

        // check for illegal payloads
        for (position, identity) in view
            .payload_directory()
            .iter()
            .map(|p| &p.identity)
            .enumerate()
        {
            match S::PAYLOADS.contains(identity) {
                true => continue,
                false => {
                    return Err(Error::Schema(SchemaError::IllegalEntry {
                        schema: S::ID,
                        position,
                        identity: identity.clone(),
                        kind: EntryKind::Payload,
                    }));
                }
            }
        }

        // weed out missing/dupes etc
        for identity in S::PAYLOADS.iter() {
            match view
                .payload_directory()
                .iter()
                .filter(|p| p.identity == *identity)
                .count()
            {
                0 => {
                    return Err(Error::Schema(SchemaError::MissingEntry {
                        schema: S::ID,
                        identity: identity.clone(),
                        kind: EntryKind::Payload,
                    }));
                }
                1 => continue,
                many => {
                    return Err(Error::Schema(SchemaError::DuplicateEntry {
                        schema: S::ID,
                        identity: identity.clone(),
                        occurrence: many,
                        kind: EntryKind::Payload,
                    }));
                }
            }
        }

        S::open(view)
    }
}
