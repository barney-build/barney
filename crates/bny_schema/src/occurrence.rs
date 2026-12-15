// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

use std::fmt::Debug;

#[derive(Debug, Default, Clone, Copy)]
pub struct Occurrence(OccurrenceKind);

#[derive(Debug, Clone, Copy, Default)]
pub enum OccurrenceKind {
    #[default]
    Unbounded,
    Exactly(u16),
    Minimum(u16),
    Between(u16, u16),
    Maximum(u16),
}

impl Occurrence {
    pub const fn unbounded() -> Self {
        Self(OccurrenceKind::Unbounded)
    }

    pub const fn exactly(n: u16) -> Self {
        Self(OccurrenceKind::Exactly(n))
    }

    pub const fn minimum(n: u16) -> Self {
        Self(OccurrenceKind::Minimum(n))
    }

    pub const fn between(mn: u16, mx: u16) -> Self {
        assert!(mn < mx, "minimum must be below maximum");
        Self(OccurrenceKind::Between(mn, mx))
    }

    pub const fn maximum(n: u16) -> Self {
        Self(OccurrenceKind::Maximum(n))
    }

    /// Return a validator iterator for the incoming iterator
    pub fn validator<N, K>(&self, nodes: N) -> impl Iterator<Item = OccurrenceRange<K>>
    where
        N: IntoIterator<IntoIter: ExactSizeIterator, Item = K>,
    {
        let nodes = nodes.into_iter();
        let n_nodes = nodes.len();
        OccurrenceValidator {
            nodes,
            kind: self.0,
            index: 0,
            total: n_nodes,
            had_missing: false,
        }
    }

    /// Returns the kind of occurrence
    pub fn kind(&self) -> OccurrenceKind {
        self.0
    }
}

// Encapsulate an incoming iterator to handle occurrence range mapping and
// mark each visit with a range check
pub struct OccurrenceValidator<N, K>
where
    N: ExactSizeIterator<Item = K>,
{
    // incoming iterator of node mapped to optional parent node
    nodes: N,

    // kind of occurrence
    kind: OccurrenceKind,

    // enumeration index
    index: usize,

    total: usize,

    had_missing: bool,
}

#[derive(Debug, PartialEq)]
pub enum OccurrenceRange<K> {
    Inside(K),
    Below(K),
    Above(K),
    Missing,
}

impl<N, K> Iterator for OccurrenceValidator<N, K>
where
    N: ExactSizeIterator<Item = K>,
{
    type Item = OccurrenceRange<K>;

    fn next(&mut self) -> Option<Self::Item> {
        // indicate missing range of nodes
        if self.total == 0 && !self.had_missing {
            self.had_missing = true;
            match self.kind {
                OccurrenceKind::Minimum(n) => {
                    if n > 0 {
                        return Some(OccurrenceRange::Missing);
                    }
                }
                OccurrenceKind::Exactly(n) => {
                    if n > 0 {
                        return Some(OccurrenceRange::Missing);
                    }
                }
                OccurrenceKind::Between(n, _) if n > 0 => {
                    return Some(OccurrenceRange::Missing);
                }
                _ => {}
            }
        }
        let nodes = self.nodes.next()?;

        let result = match self.kind {
            OccurrenceKind::Unbounded => OccurrenceRange::Inside(nodes),
            OccurrenceKind::Exactly(req) => match self.total {
                i if i == req as usize => OccurrenceRange::Inside(nodes),
                i if i < req as usize => OccurrenceRange::Below(nodes),
                _ => {
                    if self.index < req as usize {
                        OccurrenceRange::Inside(nodes)
                    } else {
                        OccurrenceRange::Above(nodes)
                    }
                }
            },
            OccurrenceKind::Minimum(min) => match self.total {
                i if i >= min as usize => OccurrenceRange::Inside(nodes),
                _ => OccurrenceRange::Below(nodes),
            },
            OccurrenceKind::Between(min, max) => match self.total {
                i if (min as usize..=max as usize).contains(&i) => OccurrenceRange::Inside(nodes),
                i if i < min as usize => OccurrenceRange::Below(nodes),
                _ => {
                    if self.index < max as usize {
                        OccurrenceRange::Inside(nodes)
                    } else {
                        OccurrenceRange::Above(nodes)
                    }
                }
            },
            OccurrenceKind::Maximum(max) => match self.total {
                i if i < max as usize => OccurrenceRange::Inside(nodes),
                _ => {
                    if self.index < max as usize {
                        OccurrenceRange::Inside(nodes)
                    } else {
                        OccurrenceRange::Above(nodes)
                    }
                }
            },
        };
        self.index += 1;
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Occurrence,
        occurrence::OccurrenceRange::{Above, Below, Inside},
    };

    #[test]
    fn test_range() {
        let rng1 = Occurrence::unbounded()
            .validator(&[1, 2, 3])
            .collect::<Vec<_>>();

        assert_eq!(rng1, &[Inside(&1), Inside(&2), Inside(&3)]);

        let rng2 = Occurrence::minimum(2)
            .validator(&[2, 3, 4])
            .collect::<Vec<_>>();
        assert_eq!(rng2, &[Inside(&2), Inside(&3), Inside(&4)]);

        let rng3 = Occurrence::exactly(2)
            .validator(&[1, 2, 3])
            .collect::<Vec<_>>();
        assert_eq!(rng3, &[Inside(&1), Inside(&2), Above(&3)]);

        let rng4 = Occurrence::minimum(5)
            .validator(&[1, 2, 3, 4])
            .collect::<Vec<_>>();
        assert_eq!(rng4, &[Below(&1), Below(&2), Below(&3), Below(&4)]);
    }
}
