// SPDX-FileCopyrightText: 2026 Ikey Doherty
// SPDX-License-Identifier: MPL-2.0

//! i18n via fluent-rs
//! TODO: Expose the errors via helpers to emit diagnostic style via console etc

use std::{borrow::Cow, vec};

use fluent::FluentAttribute;
use fluent_bundle::{FluentArgs, FluentBundle, FluentError, FluentMessage, FluentResource};
use fluent_syntax::ast::Pattern;
use thiserror::Error;
use unic_langid::LanguageIdentifier;

pub use fluent::FluentValue as Value;
pub use fluent::fluent_args as args;
pub use fluent_bundle::FluentArgs as Args;
pub use unic_langid::langid;

#[derive(Debug, Error)]
pub enum Error {
    #[error("fluent resource parsing")]
    ParsingErrors,

    #[error("fluent resource loading")]
    BundleErrors,
}

/// Localisation resources are lightweight fluent bundle wrappers
pub struct LocalisationResource {
    bundle: FluentBundle<FluentResource>,
}

/// Lookup location for localisations
/// Note: This is currently a builtin `include_str` style ftl for now
pub enum Location {
    Builtin {
        id: LanguageIdentifier,
        data: &'static str,
    },
}

/// Allows overloading of the fmt function
pub trait AsTranslatable<'p> {
    fn as_pattern(&self) -> Option<&'p Pattern<&'p str>>;
}

impl<'p> AsTranslatable<'p> for FluentMessage<'p> {
    fn as_pattern(&self) -> Option<&'p Pattern<&'p str>> {
        self.value()
    }
}

impl<'p> AsTranslatable<'p> for FluentAttribute<'p> {
    fn as_pattern(&self) -> Option<&'p Pattern<&'p str>> {
        Some(self.value())
    }
}

impl LocalisationResource {
    /// New localisation resource for the given location
    pub fn new(location: Location) -> Result<Self, Error> {
        // allow dynamic load in future
        let (lang, source) = match location {
            Location::Builtin { id, data } => (id, data.to_string()),
        };

        let resource = FluentResource::try_new(source).map_err(|_| Error::ParsingErrors)?;
        let mut bundle = FluentBundle::new(vec![lang]);
        bundle.set_use_isolating(false);
        bundle
            .add_resource(resource)
            .map_err(|_| Error::BundleErrors)?;

        Ok(Self { bundle })
    }

    /// expose fluent functions
    pub fn add_function<F>(&mut self, name: &str, func: F) -> Result<(), Error>
    where
        F: for<'a> Fn(&[Value<'a>], &Args) -> Value<'a> + Sync + Send + 'static,
    {
        self.bundle
            .add_function(name, func)
            .map_err(|_| Error::ParsingErrors)?;
        Ok(())
    }

    /// Retrieve a message
    pub fn msg<'a>(&'a self, key: &'a str) -> Option<FluentMessage<'a>> {
        self.bundle.get_message(key)
    }

    /// Retrieve a message attribute
    pub fn attr<'a>(
        &'a self,
        msg: Option<FluentMessage<'a>>,
        attr: &'a str,
    ) -> Option<FluentAttribute<'a>> {
        msg.and_then(|m| m.get_attribute(attr))
    }

    /// format a message or attribute for rendering
    pub fn fmt<'a, T>(&'a self, msg: Option<T>, args: Option<&'a FluentArgs<'a>>) -> Cow<'a, str>
    where
        T: AsTranslatable<'a>,
    {
        let mut errors: Vec<FluentError> = vec![];
        msg.and_then(|m| m.as_pattern())
            .map(|p| self.bundle.format_pattern(p, args, &mut errors))
            .unwrap_or_else(|| Cow::Owned("bny_i18n: check logs".to_owned()))
    }

    /// Convenience: Format using `$name.$attr` syntax
    pub fn fmt_id<'a>(&'a self, id: &'a str, args: Option<&'a FluentArgs<'a>>) -> Cow<'a, str> {
        match id.split_once('.') {
            Some((msg, attr)) => self.fmt(self.attr(self.msg(msg), attr), args),
            None => self.fmt(self.msg(id), args),
        }
    }
}
