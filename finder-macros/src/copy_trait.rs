//! Helpers for detecting `Copy` inputs and field types.

use syn::punctuated::Punctuated;
use syn::{Attribute, Data, DeriveInput, Path, Token, Type};

/// Returns `true` when `input` is a struct or enum deriving `Copy`.
pub(crate) fn is_copy_input(input: &DeriveInput) -> bool {
    // Only structs and enums are accepted copy-bearing inputs.
    let supported_data = matches!(input.data, Data::Struct(_) | Data::Enum(_));

    // Derive attributes live on the input item rather than its data.
    supported_data && has_copy_derive(&input.attrs)
}

/// Returns `true` when `ty` matches a known `Copy` type token.
pub(crate) fn is_copy_type(ty: &Type) -> bool {
    match ty {
        // Match numeric primitives by their final path segment.
        Type::Path(type_path) => {
            let Some(segment) = type_path.path.segments.last() else {
                return false;
            };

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
            )
        }

        // Shared references are Copy; mutable references are not.
        Type::Reference(reference) => reference.mutability.is_none(),

        // Reject all other types.
        _ => false,
    }
}

/// Scans `#[derive(...)]` attributes for a `Copy` path.
fn has_copy_derive(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        // Ignore attributes other than derive.
        if !attr.path().is_ident("derive") {
            return false;
        }

        // Parse the derive list and test each path for Copy.
        attr.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)
            .is_ok_and(|derives| derives.iter().any(is_copy_path))
    })
}

/// Returns `true` when a `#[getter(...)]` attribute contains `copy`.
pub(crate) fn has_getter_copy(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        // Ignore attributes other than getter.
        if !attr.path().is_ident("getter") {
            return false;
        }

        // Parse the getter argument list and check for the `copy` path.
        match attr.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated) {
            Ok(paths) => paths.iter().any(|p| p.is_ident("copy")),
            Err(_) => false,
        }
    })
}

/// Returns `true` for `Copy`, `std::marker::Copy`, or `core::marker::Copy`.
fn is_copy_path(path: &Path) -> bool {
    match path.segments.len() {
        // Accept a bare `Copy` path.
        1 => path.is_ident("Copy"),

        // Accept `std::marker::Copy` and `core::marker::Copy`.
        3 => {
            (path.segments[0].ident == "std" || path.segments[0].ident == "core")
                && path.segments[1].ident == "marker"
                && path.segments[2].ident == "Copy"
        }

        // Reject all other path shapes.
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_str;

    // Parse source text into a derive input for attribute-matching tests.
    fn parse_input(source: &str) -> DeriveInput {
        parse_str(source).expect("derive input should parse")
    }

    // Parse source text into a type for type-token matching tests.
    fn parse_type(source: &str) -> Type {
        parse_str(source).expect("type should parse")
    }

    #[test]
    fn copy_input_detects_struct_and_enum_derives() {
        let cases = [
            "#[derive(Copy, Clone)] struct Rating { value: i32 }",
            "#[derive(Debug, Copy)] enum Rating { Low, High }",
            "#[derive(std::marker::Copy)] struct Qualified;",
            "#[derive(core::marker::Copy)] struct CoreQualified;",
        ];

        // Every struct or enum definition deriving Copy should match.
        for source in cases {
            assert!(is_copy_input(&parse_input(source)), "{source}");
        }
    }

    #[test]
    fn copy_input_rejects_other_inputs() {
        let cases = [
            "#[derive(Clone)] struct Plain { value: String }",
            "#[derive(Clone)] enum Plain { Value }",
            "#[derive(Copy)] union Raw { value: u32 }",
            "#[derive(other::marker::Copy)] struct OtherQualified;",
            "#[derive(std::marker::Clone)] struct WrongTrait;",
            "#[repr(C)] struct Repr;",
            "struct WithoutDerive;",
        ];

        // Missing Copy derives and non-struct/enum inputs should not match.
        for source in cases {
            assert!(!is_copy_input(&parse_input(source)), "{source}");
        }
    }

    #[test]
    fn copy_type_accepts_numeric_primitives_and_shared_refs() {
        let numeric = [
            "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize",
            "f32", "f64",
        ];

        // Every numeric primitive token should be treated as Copy.
        for ty in numeric {
            assert!(is_copy_type(&parse_type(ty)), "{ty}");
        }

        // Shared references should be treated as Copy.
        for ty in ["&String", "&'static str"] {
            assert!(is_copy_type(&parse_type(ty)), "{ty}");
        }
    }

    #[test]
    fn copy_type_rejects_unknown_and_non_copy_types() {
        let cases = [
            "String",
            "Rating",
            "Option<i32>",
            "bool",
            "&mut i32",
            "&mut String",
        ];

        // Unsupported tokens and mutable references should not match.
        for ty in cases {
            assert!(!is_copy_type(&parse_type(ty)), "{ty}");
        }
    }
}
