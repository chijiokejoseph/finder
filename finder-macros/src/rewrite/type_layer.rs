//! Enumeration of supported outer field-type layers.

use syn::{Token, Type, punctuated::Punctuated};

/// Supported outer wrappers recognized by the recursive getter planner.
///
/// Each variant stores the type information needed by its corresponding planner.
pub(super) enum TypeLayer<'a> {
    /// `Option<T>` returns `Option<T>` for `Copy` inner types and
    /// `Option<InnerView>` otherwise.
    Option(&'a Type),
    /// `Vec<T>` returns `&[T]`, preserving the element type.
    Vec(&'a Type),

    /// `Box<T>`, `Arc<T>`, and `Rc<T>` dereference transparently and rewrite the
    /// inner type.
    SmartPointer(&'a Type),

    /// `String` returns `&str` via `as_str`.
    String,
    /// `PathBuf` returns `&Path` via `as_path`.
    PathBuf,
    /// Tuple types rewrite each element from its tuple position into views.
    Tuple(&'a Punctuated<Type, Token![,]>),
}
