//! Classification of standard-library field types into rewrite layers.

use syn::{GenericArgument, Path, PathArguments, Token, Type, punctuated::Punctuated};

use super::type_layer::TypeLayer;

/// Matches an unqualified type name or a supported fully qualified path.
///
/// A single-segment path matches `name` directly. A fully qualified path must
/// have exactly three argument-free segments: a supported root from `roots`,
/// the expected `module`, and `name`.
fn matches_type(path: &Path, roots: &[&str], module: &str, name: &str) -> bool {
    // Inspect the path's final segments and their generic arguments.
    let segments = &path.segments;

    // Accept an unqualified type name such as `Option<T>`.
    if segments.len() == 1 {
        return segments[0].ident == name;
    }

    // Accept a fully qualified path such as `core::option::Option<T>`.
    segments.len() == 3
        && segments[0].arguments.is_none()
        && segments[1].arguments.is_none()
        && roots.iter().copied().any(|root| segments[0].ident == root)
        && segments[1].ident == module
        && segments[2].ident == name
}

/// Extracts the sole type argument from a generic argument list.
///
/// Returns `None` when the list does not contain exactly one argument or when
/// that argument is not a [`GenericArgument::Type`].
fn single_type_arg(generic_args: &Punctuated<GenericArgument, Token![,]>) -> Option<&Type> {
    // Restrict the list to exactly one argument that is a type.
    if generic_args.len() != 1 {
        return None;
    }

    // Extract the first argument only when it is a type argument.
    let GenericArgument::Type(inner_ty) = generic_args.first()? else {
        return None;
    };

    // Return the extracted inner type to the wrapper planner.
    Some(inner_ty)
}

/// Classifies `ty` into a supported outer type layer.
///
/// Recognizes non-empty tuples, `String`, `PathBuf`, `Option<T>`, `Vec<T>`,
/// `Box<T>`, `Rc<T>`, and `Arc<T>`. Bare names and qualifying `std`, `core`, or
/// `alloc` paths (depending on the type) are accepted when they follow the
/// supported canonical module layout. Returns `None` for any other type or for
/// wrappers with unsupported generic arguments.
pub(super) fn classify_type(ty: &Type) -> Option<TypeLayer<'_>> {
    // Non-empty tuples rewrite each element into a tuple of borrowed views.
    if let Type::Tuple(tuple) = ty {
        return (!tuple.elems.is_empty()).then_some(TypeLayer::Tuple(&tuple.elems));
    }

    // Only plain path types without a qualified self can be classified.
    let Type::Path(ty_path) = ty else {
        return None;
    };

    // Reject qualified paths such as `<T as Trait>::Assoc`.
    if ty_path.qself.is_some() {
        return None;
    }

    // Inspect the final path segment for wrapper arguments.
    let path = &ty_path.path;
    let last = path.segments.last()?;

    // Match String and PathBuf before requiring generic arguments on the final segment.
    if matches_type(path, &["std", "alloc"], "string", "String") {
        return last.arguments.is_none().then_some(TypeLayer::String);
    }

    // Recognize PathBuf with an optional std path prefix.
    if matches_type(path, &["std"], "path", "PathBuf") {
        return last.arguments.is_none().then_some(TypeLayer::PathBuf);
    }

    // Wrapper types require a single angle-bracketed type argument.
    let PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    let inner = single_type_arg(&args.args)?;

    // Recognize Option and its inner type.
    if matches_type(path, &["std", "core"], "option", "Option") {
        return Some(TypeLayer::Option(inner));
    }

    // Recognize Vec and its element type.
    if matches_type(path, &["std", "alloc"], "vec", "Vec") {
        return Some(TypeLayer::Vec(inner));
    }

    // Box, Rc, and Arc all dereference transparently to their inner value.
    if matches_type(path, &["std", "alloc"], "boxed", "Box")
        || matches_type(path, &["std", "alloc"], "rc", "Rc")
        || matches_type(path, &["std", "alloc"], "sync", "Arc")
    {
        return Some(TypeLayer::SmartPointer(inner));
    }

    // Leave unrecognized path types to the default getter fallback.
    None
}

#[cfg(test)]
mod tests {
    use syn::{Type, parse_str};

    use super::classify_type;

    #[test]
    fn qualified_paths_must_use_supported_roots() {
        // Parse one supported and one unsupported qualified Option path.
        let supported: Type = parse_str("std::option::Option<i32>").expect("type should parse");
        let unsupported: Type =
            parse_str("custom::option::Option<i32>").expect("type should parse");

        // Check that only the supported root classifies successfully.
        assert!(classify_type(&supported).is_some());
        assert!(classify_type(&unsupported).is_none());
    }
}
