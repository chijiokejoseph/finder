use syn::{GenericArgument, Path, PathArguments, Token, Type, punctuated::Punctuated};

use super::type_layer::TypeLayer;

/// Matches a bare standard type name or a fully qualified `std`/`core`/`alloc` path.
fn matches_type(path: &Path, roots: &[&str], module: &str, name: &str) -> bool {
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
fn single_type_arg(generic_args: &Punctuated<GenericArgument, Token![,]>) -> Option<&Type> {
    // Restrict the list to exactly one argument that is a type.
    if generic_args.len() != 1 {
        return None;
    }

    let GenericArgument::Type(inner_ty) = generic_args.first()? else {
        return None;
    };

    Some(inner_ty)
}

/// Parses a supported wrapper type into its layer and inner type or tuple elements.
pub(super) fn classify_type(ty: &Type) -> Option<TypeLayer<'_>> {
    // Non-empty tuples rewrite each element into a tuple of borrowed views.
    if let Type::Tuple(tuple) = ty {
        return (!tuple.elems.is_empty()).then_some(TypeLayer::Tuple(&tuple.elems));
    }

    // Only plain path types without a qualified self can be classified.
    let Type::Path(ty_path) = ty else {
        return None;
    };

    if ty_path.qself.is_some() {
        return None;
    }

    let path = &ty_path.path;
    let last = path.segments.last()?;

    // Match String before requiring generic arguments on the final segment.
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

    if matches_type(path, &["std", "core"], "option", "Option") {
        return Some(TypeLayer::Option(inner));
    }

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

    None
}

#[cfg(test)]
mod tests {
    use syn::{Type, parse_str};

    use super::classify_type;

    #[test]
    fn qualified_paths_must_use_supported_roots() {
        let supported: Type = parse_str("std::option::Option<i32>").expect("type should parse");
        let unsupported: Type =
            parse_str("custom::option::Option<i32>").expect("type should parse");

        assert!(classify_type(&supported).is_some());
        assert!(classify_type(&unsupported).is_none());
    }
}
