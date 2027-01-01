//! Helpers for classifying field types as `Copy`, references, or peeled types.

use syn::Type;

/// Returns `true` when `ty` is a known primitive `Copy` type.
///
/// Recognizes integer, floating-point, `bool`, and `char` primitive path names.
/// References are intentionally excluded and handled by [`is_ref_type`];
/// struct-level `Copy` detection is not performed.
pub(crate) fn is_copy_type(ty: &Type) -> bool {
    match ty {
        // Match Copy primitives by their final path segment.
        Type::Path(type_path) => {
            // Require at least one path segment before checking its name.
            let Some(segment) = type_path.path.segments.last() else {
                return false;
            };

            // Accept only known non-reference Copy primitives.
            matches!(
                segment.ident.to_string().as_str(),
                "i8" | "i16"
                    | "i32"
                    | "i64"
                    | "i128"
                    | "isize"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "u128"
                    | "usize"
                    | "f32"
                    | "f64"
                    | "bool"
                    | "char"
            )
        }

        // References are handled separately by `is_ref_type`.
        _ => false,
    }
}

/// Returns `true` when `ty` is a shared or mutable reference type.
///
/// Lifetimes, mutability, and nested reference layers do not affect detection.
pub(crate) fn is_ref_type(ty: &Type) -> bool {
    // Match any reference type regardless of mutability or lifetime.
    matches!(ty, Type::Reference(_))
}

/// Removes all leading reference layers from `ty`.
///
/// Returns the first non-reference type reached. If `ty` is not a reference, it
/// is returned unchanged. Mutability and lifetimes on peeled references are
/// discarded along with the reference layers.
pub(crate) fn peel_ref(ty: &Type) -> &Type {
    // Walk outward reference layers until reaching the underlying type.
    let mut peeled = ty;

    // Advance through each nested reference.
    while let Type::Reference(reference) = peeled {
        peeled = &reference.elem;
    }

    // Return the first non-reference type reached.
    peeled
}

#[cfg(test)]
mod tests {
    use quote::ToTokens;
    use syn::{Type, parse_str};

    use super::{is_copy_type, is_ref_type, peel_ref};

    // Parse source text into a type for type-token matching tests.
    fn parse_type(source: &str) -> Type {
        // Parse the type text with a clear panic message on invalid input.
        parse_str(source).expect("type should parse")
    }

    #[test]
    fn copy_type_accepts_non_reference_primitives() {
        // List the non-reference Copy primitive token names.
        let primitives = [
            "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize",
            "f32", "f64", "bool", "char",
        ];

        // Every non-reference Copy primitive token should be treated as Copy.
        for ty in primitives {
            assert!(is_copy_type(&parse_type(ty)), "{ty}");
        }
    }

    #[test]
    fn copy_type_rejects_references_and_other_types() {
        // List non-primitive and reference types that must not classify as Copy.
        let cases = [
            "String",
            "Rating",
            "Option<i32>",
            "&String",
            "&'static str",
            "&mut i32",
        ];

        // References and unsupported tokens should not be treated as Copy.
        for ty in cases {
            assert!(!is_copy_type(&parse_type(ty)), "{ty}");
        }
    }

    #[test]
    fn ref_type_detects_shared_and_mutable_references() {
        // List reference forms with shared, mutable, and nested layers.
        let references = ["&String", "&'static str", "&mut i32", "&&String"];

        // Verify every reference form is recognized.
        for ty in references {
            assert!(is_ref_type(&parse_type(ty)), "{ty}");
        }

        // Verify ordinary value types are not references.
        for ty in ["String", "u8", "Option<String>"] {
            assert!(!is_ref_type(&parse_type(ty)), "{ty}");
        }
    }

    #[test]
    fn peel_ref_removes_all_reference_layers() {
        // List input types alongside their expected peeled results.
        let cases = [
            ("&String", "String"),
            ("&&&str", "str"),
            ("&mut Vec<u8>", "Vec<u8>"),
            ("u8", "u8"),
        ];

        // Verify all leading references are removed from each input.
        for (source, expected) in cases {
            // Parse the input and strip its leading references.
            let ty = parse_type(source);
            let peeled = peel_ref(&ty);

            // Compare token streams to preserve the underlying type path.
            assert_eq!(
                peeled.to_token_stream().to_string(),
                parse_type(expected).to_token_stream().to_string(),
                "{source}"
            );
        }
    }
}
