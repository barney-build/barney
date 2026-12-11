// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Syntax document

use bny_diag::Span;
use indextree::{Arena, NodeId};
use kdl::KdlNode;

use crate::{BnyArgument, BnyInterner, BnyProperty, ProcessedValue, StringId};

/// Internal node storage within the BnyTree arena
#[derive(Debug)]
pub(super) struct BnyNode {
    pub(super) name: StringId,
    pub(super) tag: Option<StringId>,
    pub(super) args: Option<NodeId>,
    pub(super) props: Option<NodeId>,
    pub(super) span: Span,
    pub(super) id_span: Span,
}

impl<'a> BnyNode {
    // Generate arena node only, not props/entries
    pub(super) fn from_kdl_node(
        raw: &'a KdlNode,
        args: Option<NodeId>,
        props: Option<NodeId>,
        intern: &'a mut BnyInterner,
        origin: usize,
    ) -> Self {
        let name = intern.intern(raw.name().value());
        let tag = raw.ty().map(|i| intern.intern(i.value()));

        Self {
            name,
            tag,
            args,
            props,
            span: Span {
                origin,
                start: raw.span().offset(),
                end: raw.span().offset() + raw.span().len(),
            },
            id_span: Span {
                origin,
                start: raw.name().span().offset(),
                end: raw.name().span().offset() + raw.name().span().len(),
            },
        }
    }
}

/// A BnyTree is our IR format for any `.bny` file, currently fed by KDL
///
/// A Tree structure is generated along with any diagnostics encountered
/// in processing.
#[derive(Debug)]
pub struct BnyTree {
    pub(super) contents: String,
    pub(super) arena: Arena<BnyNode>,
    pub(super) span: Span,

    // all arguments
    pub(super) args: Arena<BnyArgument>,
    pub(super) props: Arena<BnyProperty>,
}

/// Public contextual view of a node
#[derive(Debug, Clone, Copy)]
pub struct BnyNodeRef {
    id: NodeId,
    prop_id: Option<NodeId>,
    arg_id: Option<NodeId>,
}

/// Public view of an argument
#[derive(Debug, Clone, Copy)]
pub struct BnyArgumentRef {
    id: NodeId,
}

#[derive(Debug, Clone, Copy)]
pub struct BnyPropertyRef {
    id: NodeId,
}

impl BnyPropertyRef {
    pub fn name<'a>(&'a self, tree: &'a BnyTree) -> StringId {
        tree.props[self.id].get().name
    }

    pub fn name_span<'a>(&'a self, tree: &'a BnyTree) -> Span {
        tree.props[self.id].get().name_span
    }

    pub fn value<'a>(&self, tree: &'a BnyTree) -> &'a ProcessedValue {
        &tree.props[self.id].get().value
    }

    pub fn value_span(&self, tree: &BnyTree) -> Span {
        tree.props[self.id].get().value_span
    }
}

impl BnyArgumentRef {
    pub fn span(&self, tree: &BnyTree) -> Span {
        tree.args[self.id].get().span()
    }

    pub fn value<'a>(&'a self, tree: &'a BnyTree) -> &'a ProcessedValue {
        tree.args[self.id].get().value()
    }
}

impl BnyNodeRef {
    /// Retrieve name by ref
    pub fn name(&self, tree: &BnyTree) -> StringId {
        tree.arena[self.id].get().name
    }

    /// Retrieve the node tag
    pub fn tag(&self, tree: &BnyTree) -> Option<StringId> {
        tree.arena[self.id].get().tag
    }

    /// Find all properties
    pub fn properties(&self, tree: &BnyTree) -> impl Iterator<Item = BnyPropertyRef> {
        self.prop_id
            .into_iter()
            .flat_map(move |id| id.following_siblings(&tree.props))
            .map(|id| BnyPropertyRef { id })
    }

    /// Get the arguments
    pub fn arguments(&self, tree: &BnyTree) -> impl Iterator<Item = BnyArgumentRef> {
        self.arg_id
            .into_iter()
            .flat_map(move |id| id.following_siblings(&tree.args))
            .map(|id| BnyArgumentRef { id })
    }

    // Yield children of this node
    pub fn children(&self, tree: &BnyTree) -> impl Iterator<Item = BnyNodeRef> {
        self.id.children(&tree.arena).flat_map(move |id| {
            tree.arena.get_data(id).map(move |n| BnyNodeRef {
                id,
                prop_id: n.props,
                arg_id: n.args,
            })
        })
    }

    /// Returns node span
    pub fn span(&self, tree: &BnyTree) -> Span {
        tree.arena[self.id].get().span
    }

    /// Return span for the identifier on the node
    pub fn id_span(&self, tree: &BnyTree) -> Span {
        tree.arena[self.id].get().id_span
    }
}

impl BnyTree {
    pub fn contents(&self) -> &str {
        &self.contents
    }

    /// Complete source span
    pub fn span(&self) -> Span {
        self.span
    }

    /// Iterate the root level nodes
    pub fn nodes(&self) -> impl Iterator<Item = BnyNodeRef> {
        self.arena.roots().flat_map(|id| {
            self.arena.get_data(id).map(|a| BnyNodeRef {
                id,
                prop_id: a.props,
                arg_id: a.args,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use bny_diag::DiagnosticQueue;
    use itertools::Itertools;

    use crate::{BnyInterner, BnySpec};

    #[test]
    fn new_doc_simple() {
        let input = r#"document schema="is it though" {
    child_node prop=2 lol {
        list
    }
}
"#;

        let doc = BnySpec::new(&input);
        let mut diag = DiagnosticQueue::new();
        let mut it = BnyInterner::default();
        let res = doc.process(&mut diag, &mut it);

        let nodes = res.nodes().collect_vec();
        let root = nodes.get(0).expect("no root of document");
        let name = it.resolve(root.name(&res));
        assert_eq!(name, "document");
        let props = root.properties(&res).collect_vec();
        assert_eq!(props.len(), 1);
        let prop = props.get(0).unwrap();
        let prop_name = it.resolve(prop.name(&res));
        assert_eq!(prop_name, "schema");
        let prop_value = prop
            .value(&res)
            .as_string()
            .expect("Should contain a string!");
        assert_eq!(prop_value, "is it though");
    }
}
