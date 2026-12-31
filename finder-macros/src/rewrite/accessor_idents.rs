use syn::Ident;

/// Holds the getter method and field identifiers used during getter rewriting.
#[derive(Clone, Copy)]
pub(crate) struct AccessorIdents<'a> {
    pub(super) getter: &'a Ident,
    pub(super) field: &'a Ident,
}

impl<'a> AccessorIdents<'a> {
    pub(crate) fn new(getter: &'a Ident, field: &'a Ident) -> Self {
        Self { getter, field }
    }
}
