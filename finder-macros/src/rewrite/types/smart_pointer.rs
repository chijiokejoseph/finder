//! Getter planning for `Box<T>`, `Rc<T>`, and `Arc<T>` fields.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Type;

use crate::rewrite::{build_plan::build_plan, getter_plan::GetterPlan};

/// Builds a getter plan for a `Box<T>`, `Rc<T>`, or `Arc<T>` field.
///
/// The pointer is dereferenced to its inner place before recursively planning
/// `inner_ty`, so transparent smart pointers do not appear in the return type.
pub(in crate::rewrite) fn build_smart_pointer_plan(
    inner_ty: &Type,
    value: TokenStream,
) -> GetterPlan {
    // Dereference the smart pointer to its inner place, then recurse.
    let inner_value = quote!((*#value));
    build_plan(inner_ty, inner_value)
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::rewrite::tests::{plan_for, tokens};

    #[test]
    fn arc_option_vec_rewrites_to_optional_slice() {
        // Build a deeply nested plan through Arc, Option, and Vec.
        let plan = plan_for("Arc<Option<Vec<String>>>");

        // Check the optional slice return type and mapped body.
        assert_eq!(tokens(&plan.return_ty), tokens(quote!(Option<&[String]>)));
        assert_eq!(
            plan.body.to_string(),
            tokens(quote! {
                (*self.field).as_ref().map(|value| (*value).as_slice())
            })
        );
    }

    #[test]
    fn smart_pointers_share_recursive_rewrite() {
        // List all supported smart-pointer wrapper spellings.
        let cases = ["Box<Vec<u8>>", "Rc<Vec<u8>>", "Arc<Vec<u8>>"];

        // Verify each smart pointer shares the recursive slice rewrite.
        for source in cases {
            // Build the plan for the current smart-pointer type.
            let plan = plan_for(source);

            // Check the slice return type and body for the current source.
            assert_eq!(tokens(&plan.return_ty), tokens(quote!(&[u8])), "{source}");
            assert_eq!(
                plan.body.to_string(),
                tokens(quote!((*self.field).as_slice())),
                "{source}"
            );
        }
    }
}
