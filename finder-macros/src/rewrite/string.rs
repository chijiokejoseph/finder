use proc_macro2::TokenStream;
use quote::quote;
use syn::{Path, Type};

use crate::rewrite::AccessorIdents;

/// Rewrites a `String` getter to return a string slice.
pub(crate) fn rewrite_string_getter(ty: &Type, idents: AccessorIdents<'_>) -> Option<TokenStream> {
    // Accept only String paths without a qualified self type.
    let Type::Path(ty_path) = ty else {
        return None;
    };

    if ty_path.qself.is_some() || !is_string_path(&ty_path.path) {
        return None;
    }

    // Borrow the struct field as a string slice.
    let AccessorIdents { getter, field } = idents;

    // Generate the getter returning a borrowed str.
    Some(quote! {
        pub fn #getter(&self) -> &str {
            self.#field.as_str()
        }
    })
}

/// Returns true for bare `String`, `std::string::String`, or `alloc::string::String`.
fn is_string_path(path: &Path) -> bool {
    // Match qualified standard library paths or the unqualified String path.
    match path.segments.len() {
        1 => path.is_ident("String"),

        3 => {
            (path.segments[0].ident == "std" || path.segments[0].ident == "alloc")
                && path.segments[1].ident == "string"
                && path.segments[2].ident == "String"
        }

        _ => false,
    }
}
