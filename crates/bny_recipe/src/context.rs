// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! Context/workspace type for loading

use bny_diag::DiagnosticQueue;
use bny_schema::{
    BnySchema, LinkedSchemaRegistry, RegistryError, SchemaDiagnostic, SchemaError, SchemaRegistry,
};
use bny_syntax::{BnyInterner, BnySpec, BnyTree};
use thiserror::Error;

use crate::source;

pub use bny_schema::{ValidatedDocument, ValidationError};

#[derive(Debug, Error)]
pub enum Error {
    #[error("registry: {0}")]
    Registry(#[from] RegistryError),

    #[error("schema: {0}")]
    Schema(#[from] SchemaError),
}

/// Opaque handle for documents
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Document(pub usize);

#[derive(Debug)]
pub struct BnyContext {
    diagnostics: DiagnosticQueue<SchemaDiagnostic>,
    registry: LinkedSchemaRegistry,
    interner: BnyInterner,
    trees: Vec<BnyTree>,
}

impl BnyContext {
    pub fn new() -> Result<Self, Error> {
        let diagnostics = DiagnosticQueue::new();
        let mut registry = SchemaRegistry::new(source::SCHEMA.id());
        let mut interner = BnyInterner::default();

        // Install recipe schema
        registry.install(BnySchema::compile(&mut interner, &source::SCHEMA)?)?;

        // Link the schemas
        let registry = registry.link(&mut interner)?;

        Ok(Self {
            diagnostics,
            registry,
            interner,
            trees: Vec::new(),
        })
    }

    /// Make sink accessible for error checking etc
    pub fn sink(&self) -> &DiagnosticQueue<SchemaDiagnostic> {
        &self.diagnostics
    }

    /// Make interner accessible for reporting errors
    pub fn interner(&self) -> &BnyInterner {
        &self.interner
    }

    /// Load a document tree into storage
    pub fn document(&mut self, contents: impl AsRef<str>) -> Document {
        let index = self.trees.len();
        let mut spec = BnySpec::new(contents.as_ref());
        spec.set_origin(index);
        let tree = spec.process(
            &mut self.diagnostics.adapt(SchemaDiagnostic::SyntaxError),
            &mut self.interner,
        );
        self.trees.push(tree);
        Document(index)
    }

    /// Attempt validation of loaded document
    pub fn validate<'a>(&'a mut self, document: Document) -> ValidatedDocument<'a> {
        debug_assert!(document.0 < self.trees.len());
        let tree = &self.trees[document.0];
        self.registry
            .validate(tree, &self.interner, &mut self.diagnostics)
    }

    pub fn contents(&self, document: Document) -> &str {
        self.trees[document.0].contents()
    }
}
