//! Recursive getter rewriting for supported standard-library field types.
//!
//! Supported wrappers are planned recursively into an idiomatic borrowed return
//! type and body expression. Stored references are peeled before the peeled type
//! is rewritten, while unsupported types fall back to the default getter.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Type;

// Internal modules for accessor identifiers, planning, and type rewrites.
mod accessor_idents;
mod build_plan;
mod classify_type;
mod getter_plan;
mod type_layer;
mod types;

// Re-export the identifier holder used by the derive entry points.
pub(crate) use accessor_idents::AccessorIdents;

// Helpers for reference detection, planning, and type classification.
use crate::copy_trait::is_ref_type;
use build_plan::{build_layer_plan, build_plan};
use classify_type::classify_type;
use getter_plan::GetterPlan;

/// Builds a specialized getter method for `ty` and the supplied identifiers.
///
/// Reference types are peeled and dereferenced to reach their underlying place
/// before planning, so a stored `&String` or `&PathBuf` still rewrites to
/// `&str` or `&Path`. For non-reference types, the outer wrapper must be one
/// recognized by [`classify_type()`].
///
/// Returns `None` when `ty` is not a reference and its outer type is not a
/// supported wrapper, allowing the caller to emit the default borrowed getter.
pub(crate) fn rewrite_getter(ty: &Type, idents: AccessorIdents<'_>) -> Option<TokenStream> {
    // Extract the generated getter and source field identifiers.
    let AccessorIdents { getter, field } = idents;

    // Build the complete getter from the recursive return type and body plan.
    let plan = if is_ref_type(ty) {
        build_plan(ty, quote!(self.#field))
    } else {
        let layer = classify_type(ty)?;
        build_layer_plan(layer, quote!(self.#field))
    };

    // Destructure the generated return type and body for emission.
    let GetterPlan { return_ty, body } = plan;

    // Emit the specialized getter method with its rewritten signature.
    Some(quote! {
        pub fn #getter(&self) -> #return_ty {
            #body
        }
    })
}

#[cfg(test)]
mod tests {
    use proc_macro2::{Ident, Span, TokenStream};
    use quote::{ToTokens, quote};
    use syn::{Type, parse_str};

    use super::{AccessorIdents, build_plan::build_plan, getter_plan::GetterPlan, rewrite_getter};

    // Build a plan for a parsed field type using a representative field place.
    pub(super) fn plan_for(source: &str) -> GetterPlan {
        // Parse the source type and build a plan from a representative field place.
        let ty: Type = parse_str(source).expect("type should parse");
        build_plan(&ty, quote!(self.field))
    }

    // Render tokens to a compact string for structural comparison.
    pub(super) fn tokens(value: impl ToTokens) -> String {
        // Flatten the token stream into a whitespace-delimited string.
        value.to_token_stream().to_string()
    }

    #[test]
    fn rewrite_getter_emits_specialized_method() {
        // Parse the supported field type and construct accessor identifiers.
        let ty: Type = parse_str("Arc<Option<Vec<String>>>").expect("type should parse");
        let getter = Ident::new("get_items", Span::call_site());
        let field = Ident::new("items", Span::call_site());

        // Build the specialized getter for the composite type.
        let method = rewrite_getter(&ty, AccessorIdents::new(&getter, &field))
            .expect("Arc should produce a specialized getter");

        // Check that the generated signature and body match the plan.
        assert_eq!(
            tokens(method),
            tokens(quote! {
                pub fn get_items(&self) -> Option<&[String]> {
                    (*self.items).as_ref().map(|value| (*value).as_slice())
                }
            })
        );
    }

    #[test]
    fn reference_fields_rewrite_the_peeled_type() {
        // List reference field types with their expected return types and bodies.
        let cases = [
            ("&String", "&str", "(*self.field).as_str()"),
            ("&mut String", "&str", "(*self.field).as_str()"),
            ("&&u8", "&u8", "&(*(*self.field))"),
            ("&PathBuf", "&::std::path::Path", "(*self.field).as_path()"),
            (
                "Option<&String>",
                "Option<&str>",
                "self.field.as_ref().map(|value| (*(*value)).as_str())",
            ),
        ];

        // Verify every reference form rewrites after peeling references.
        for (source, expected_ty, expected_body) in cases {
            // Parse the input type and expected output tokens.
            let ty: Type = parse_str(source).expect("type should parse");
            let expected_ty: Type = parse_str(expected_ty).expect("expected type should parse");
            let expected_body: TokenStream =
                parse_str(expected_body).expect("expected body should parse");

            // Build the actual and expected getter token streams.
            let getter = Ident::new("field", Span::call_site());
            let field = Ident::new("field", Span::call_site());
            let method = rewrite_getter(&ty, AccessorIdents::new(&getter, &field))
                .expect("reference field should produce a getter");
            let expected = tokens(quote! {
                pub fn field(&self) -> #expected_ty {
                    #expected_body
                }
            });

            // Compare compact token strings to ignore formatting.
            assert_eq!(
                tokens(method).replace(' ', ""),
                expected.replace(' ', ""),
                "{source}"
            );
        }
    }

    #[test]
    fn unsupported_wrappers_fall_back_to_default_getter() {
        // Construct accessor identifiers for the unsupported field cases.
        let getter = Ident::new("get_field", Span::call_site());
        let field = Ident::new("field", Span::call_site());

        // Verify unsupported wrappers produce no specialized rewrite.
        for source in ["Mutex<Vec<u8>>", "RefCell<String>", "Vec"] {
            // Parse the type and check that rewriting declines it.
            let ty: Type = parse_str(source).expect("type should parse");
            assert!(
                rewrite_getter(&ty, AccessorIdents::new(&getter, &field)).is_none(),
                "{source}"
            );
        }
    }
}
