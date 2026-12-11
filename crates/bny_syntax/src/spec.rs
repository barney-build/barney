// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Syntax document

use bny_diag::{BnyDiagnosticSink, Span, SpanRole};
use indextree::{Arena, NodeId};
use kdl::{KdlDocument, KdlNode};

use crate::{BnyArgument, BnyProperty, BnyTree, SyntaxError, interner::BnyInterner, tree::BnyNode};

/// A BnySpec is used for parsing a `bny` file into
/// a set of nodes. Largely this is identical to a `kdl` file
/// but with the core tags etc locked in
#[derive(Debug)]
pub struct BnySpec {
    contents: String,
    origin: usize,
}

impl BnySpec {
    /// Returns a new BnySpec.
    /// Note: All KDL errors / processing happens here.
    pub fn new(data: &str) -> Self {
        Self {
            contents: data.to_owned(),
            origin: 0,
        }
    }

    /// Returns the origin field (ie multiple document tracking)
    pub fn origin(&self) -> usize {
        self.origin
    }

    /// Update the origin field (ie multiple document tracking)
    pub fn set_origin(&mut self, origin: usize) {
        self.origin = origin;
    }

    fn process_node(
        arena: &mut Arena<BnyNode>,
        args: &mut Arena<BnyArgument>,
        props: &mut Arena<BnyProperty>,
        node: KdlNode,
        parent_id: Option<NodeId>,
        intern: &mut BnyInterner,
        origin: usize,
    ) -> NodeId {
        let mut args_id: Option<NodeId> = None;
        let mut args_id_first: Option<NodeId> = None;

        let mut props_id: Option<NodeId> = None;
        let mut props_id_first: Option<NodeId> = None;

        for entry in node.entries().iter().filter(|e| !e.is_empty()) {
            match entry.name() {
                // Property
                Some(name) => {
                    let prop = BnyProperty {
                        name: intern.intern(name.value()),
                        value: entry.value().into(),
                        span: Span {
                            origin,
                            start: entry.span().offset(),
                            end: entry.span().offset() + entry.span().len(),
                        },
                        name_span: Span {
                            origin,
                            start: name.span().offset(),
                            end: name.span().offset() + name.span().len(),
                        },
                        value_span: Span {
                            origin,
                            start: entry.span().offset(),
                            end: entry.span().offset() + entry.span().len(),
                        },
                    };
                    props_id = match props_id {
                        Some(id) => Some(id.insert_after_value(prop, props)),
                        None => {
                            let id = props.new_node(prop);
                            props_id_first = Some(id);
                            props_id_first
                        }
                    }
                }

                // Argument
                None => {
                    let arg = BnyArgument {
                        value: entry.value().into(),
                        span: Span {
                            origin,
                            start: entry.span().offset(),
                            end: entry.span().offset() + entry.span().len(),
                        },
                    };
                    args_id = match args_id {
                        Some(id) => Some(id.insert_after_value(arg, args)),
                        None => {
                            let id = args.new_node(arg);
                            args_id_first = Some(id);
                            args_id_first
                        }
                    }
                }
            }
        }
        let node = BnyNode::from_kdl_node(&node, args_id_first, props_id_first, intern, origin);

        // Append into the parent scope if provided or create a new node
        if let Some(pid) = parent_id {
            pid.append_value(node, arena)
        } else {
            arena.new_node(node)
        }
    }

    /// Return all processed nodes and any diagnostics from our
    /// own pass
    /// Mutability is required for string interning
    pub fn process(
        self,
        sink: &mut impl BnyDiagnosticSink<SyntaxError>,
        intern: &mut BnyInterner,
    ) -> BnyTree {
        let mut arena = Arena::new();
        let mut args = Arena::new();
        let mut props = Arena::new();

        let doc = match KdlDocument::parse_v2(&self.contents) {
            Ok(d) => d,
            Err(ke) => {
                for e in ke.diagnostics.into_iter() {
                    let id = sink.push(
                        e.severity.into(),
                        SyntaxError::Kdl {
                            message: e.message,
                            help: e.help,
                        },
                        Span {
                            origin: self.origin,
                            start: e.span.offset(),
                            end: e.span.offset() + e.span.len(),
                        },
                    );
                    sink.push_span(
                        id,
                        Span {
                            origin: self.origin,
                            start: e.span.offset(),
                            end: e.span.offset() + e.span.len(),
                        },
                        SpanRole::Primary,
                    );
                }
                return BnyTree {
                    contents: self.contents,
                    span: Span {
                        origin: self.origin,
                        start: 0,
                        end: 0,
                    },
                    arena,
                    args,
                    props,
                };
            }
        };

        let mut processing = Vec::new();
        let span = doc.span();
        processing.extend(doc.into_iter().rev().map(|n| (n, None)));

        while let Some((mut node, parent)) = processing.pop() {
            let children = node.children_mut().take();
            let node_id = Self::process_node(
                &mut arena,
                &mut args,
                &mut props,
                node,
                parent,
                intern,
                self.origin,
            );

            // steal completely
            if let Some(doc) = children {
                processing.extend(doc.into_iter().rev().map(|c| (c, Some(node_id))));
            }
        }
        BnyTree {
            contents: self.contents,
            span: Span {
                origin: self.origin,
                start: span.offset(),
                end: span.offset() + span.len(),
            },
            arena,
            args,
            props,
        }
    }
}
