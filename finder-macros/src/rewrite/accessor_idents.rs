//! Identifier pair used to generate getter method names and field accesses.

use syn::Ident;

/// Identifiers used while rewriting one generated getter.
///
/// Borrowed identifiers avoid cloning `syn::Ident` values while constructing
/// quote output.
#[derive(Clone, Copy)]
pub(crate) struct AccessorIdents<'a> {
    /// Method name for the generated getter.
    pub(super) getter: &'a Ident,
    /// Field name accessed by the generated getter.
    pub(super) field: &'a Ident,
}

impl<'a> AccessorIdents<'a> {
    /// Pairs a generated getter method name with its source field name.
    pub(crate) fn new(getter: &'a Ident, field: &'a Ident) -> Self {
        // Pair the generated method name with the field it accesses.
        Self { getter, field }
    }
}
