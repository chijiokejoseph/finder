use syn::Type;

/// Supported outer wrappers recognized by the recursive getter planner.
pub(super) enum TypeLayer<'a> {
    Option(&'a Type),
    Vec(&'a Type),
    String,
}
