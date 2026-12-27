// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! How properties and what they refer to are named.

use std::borrow::Cow;
use urtext_unreal::{Header, Property, Reference};

/// Returns the name of a property, with its place if it is one of a fixed number of the same name.
pub fn name<'p>(property: &'p Property) -> Cow<'p, str> {
    match property.index {
        0 => Cow::Borrowed(&property.name),
        index => Cow::Owned(format!("{}[{index}]", property.name)),
    }
}

/// Returns the path of an object of another package, or the name of one of the package's own.
pub fn referred(header: &Header, object: &Reference) -> String {
    match object {
        Reference::Imported { package, name, .. } => format!("{package}.{name}"),
        Reference::Exported(at) => {
            header.exports().get(*at).map(|export| header.spelled(export.name).into_owned()).unwrap_or_default()
        }
        #[allow(unreachable_patterns)]
        other => format!("{other:?}"),
    }
}
