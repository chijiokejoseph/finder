use syn::{Token, Type, punctuated::Punctuated};

/// Supported outer wrappers recognized by the recursive getter planner.
pub(super) enum TypeLayer<'a> {
    Option(&'a Type),
    Vec(&'a Type),

    /// `Box<T>`, `Arc<T>`, and `Rc<T>` share transparent deref-borrow behavior.
    SmartPointer(&'a Type),

    String,
    /// `PathBuf` returns `&Path` via `as_path`.
    PathBuf,
    /// Tuple types rewrite each element from its tuple position into views.
    Tuple(&'a Punctuated<Type, Token![,]>),
}
