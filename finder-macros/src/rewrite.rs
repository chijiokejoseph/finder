//! Recursive getter rewriting for supported standard-library field types.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Type;

mod accessor_idents;
mod build_plan;
mod classify_type;
mod getter_plan;
mod type_layer;
mod types;

pub(crate) use accessor_idents::AccessorIdents;

use build_plan::build_plan;
use classify_type::classify_type;
use getter_plan::GetterPlan;

/// Emits a specialized getter when the field type has a supported outer wrapper.
pub(crate) fn rewrite_getter(ty: &Type, idents: AccessorIdents<'_>) -> Option<TokenStream> {
    classify_type(ty)?;

    // Build the complete getter from the recursive return type and body plan.
    let AccessorIdents { getter, field } = idents;
    let plan = build_plan(ty, quote!(&self.#field));
    let GetterPlan { return_ty, body } = plan;

    Some(quote! {
        pub fn #getter(&self) -> #return_ty {
            #body
        }
    })
}

#[cfg(test)]
mod tests {
    use proc_macro2::{Ident, Span};
    use quote::{ToTokens, quote};
    use syn::{Type, parse_str};

    use super::{AccessorIdents, build_plan::build_plan, getter_plan::GetterPlan, rewrite_getter};

    // Build a plan for a parsed field type using a representative field reference.
    pub(super) fn plan_for(source: &str) -> GetterPlan {
        let ty: Type = parse_str(source).expect("type should parse");
        build_plan(&ty, quote!(&self.field))
    }

    // Render tokens to a compact string for structural comparison.
    pub(super) fn tokens(value: impl ToTokens) -> String {
        value.to_token_stream().to_string()
    }

    #[test]
    fn rewrite_getter_emits_specialized_method() {
        let ty: Type = parse_str("Arc<Option<Vec<String>>>").expect("type should parse");
        let getter = Ident::new("get_items", Span::call_site());
        let field = Ident::new("items", Span::call_site());
        let method = rewrite_getter(&ty, AccessorIdents::new(&getter, &field))
            .expect("Arc should produce a specialized getter");

        assert_eq!(
            tokens(method),
            tokens(quote! {
                pub fn get_items(&self) -> Option<&[String]> {
                    (&**(&self.items)).as_ref().map(|value| (value).as_slice())
                }
            })
        );
    }

    #[test]
    fn unsupported_wrappers_fall_back_to_default_getter() {
        let getter = Ident::new("get_field", Span::call_site());
        let field = Ident::new("field", Span::call_site());

        for source in ["Mutex<Vec<u8>>", "RefCell<String>", "Vec"] {
            let ty: Type = parse_str(source).expect("type should parse");

            assert!(
                rewrite_getter(&ty, AccessorIdents::new(&getter, &field)).is_none(),
                "{source}"
            );
        }
    }
}
