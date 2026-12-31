// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Barney identities

use std::fmt::{self, Display};

use zerocopy::{Immutable, IntoBytes, KnownLayout, LittleEndian, TryFromBytes, U32};

pub mod vendors {
    /// Official vendor
    pub const BARNEY: u32 = 1;
}

/// Reserved identifiers
pub mod reserved {
    pub const SENTINEL: u32 = 0x0000_0000;
    pub const WILDCARD: u32 = 0xFFFF_FFFF;
}

/// Placeholder identity to ensure nobody loads broken files.
pub const IDENTITY_BACKPATCHING: Identity = Identity::new(0x0000_0000, 0x0000_0000);

/// Vendor class matching on identities
#[derive(Debug)]
pub enum VendorClass {
    Unspecified,
    SpecAssigned,
    RegisteredExtension,
    Ephemeral,
    Any,
    Illegal,
}

impl Display for VendorClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VendorClass::Unspecified => f.write_str("unspecified"),
            VendorClass::SpecAssigned => f.write_str("spec-assigned"),
            VendorClass::RegisteredExtension => f.write_str("registered-extension"),
            VendorClass::Ephemeral => f.write_str("ephemeral"),
            VendorClass::Any => f.write_str("match-any"),
            VendorClass::Illegal => f.write_str("[illegal]"),
        }
    }
}

impl From<u32> for VendorClass {
    fn from(value: u32) -> Self {
        match value {
            reserved::SENTINEL => Self::Unspecified,
            0x0000_0001..=0x0000_0FFF => Self::SpecAssigned,
            0x0000_1000..=0x7FFF_FFFF => Self::RegisteredExtension,
            0xFF00_0000..=0xFFFF_FFFE => Self::Ephemeral,
            reserved::WILDCARD => Self::Any,
            _ => Self::Illegal,
        }
    }
}

/// Identity for the container to prevent loading anything we don't understand
#[repr(C)]
#[derive(
    Debug,
    Clone,
    //Copy,
    Immutable,
    KnownLayout,
    IntoBytes,
    TryFromBytes,
    PartialEq,
    PartialOrd,
    Ord,
    Eq,
    Hash,
)]
pub struct Identity {
    vendor: U32<LittleEndian>,
    model: U32<LittleEndian>,
}

impl Identity {
    /// Construct new identity
    pub const fn new(vendor: u32, model: u32) -> Self {
        Self {
            vendor: U32::new(vendor),
            model: U32::new(model),
        }
    }

    /// Calculate the vendor class for validation
    pub fn vendor_class(&self) -> VendorClass {
        VendorClass::from(self.vendor.get())
    }

    /// Return the vendor provided Id for this identity
    pub fn vendor(&self) -> u32 {
        self.vendor.get()
    }

    /// Return the vendor specified model for this identity
    pub fn model(&self) -> u32 {
        self.model.get()
    }
}

impl Display for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!(
            "Identity{{vendor: {}, vendor_class: {}, model: {}}}",
            self.vendor(),
            self.vendor_class(),
            self.model()
        ))
    }
}

#[cfg(test)]
mod tests {
    use crate::Identity;

    #[test]
    fn test_sizing() {
        assert_eq!(size_of::<Identity>(), 8);
        assert_eq!(align_of::<Identity>(), 1);
    }
}
