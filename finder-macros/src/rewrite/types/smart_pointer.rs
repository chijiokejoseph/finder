use proc_macro2::TokenStream;
use quote::quote;
use syn::Type;

use crate::rewrite::{build_plan::build_plan, getter_plan::GetterPlan};

/// Builds a plan for `Box`, `Rc`, or `Arc` by dereferencing and recursing.
pub(in crate::rewrite) fn build_smart_pointer_plan(
    inner_ty: &Type,
    value: TokenStream,
) -> GetterPlan {
    // Dereference the smart pointer to `&T`, then recurse into the inner plan.
    let inner_value = quote!(&**(#value));
    build_plan(inner_ty, inner_value)
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::rewrite::tests::{plan_for, tokens};

    #[test]
    fn arc_option_vec_rewrites_to_optional_slice() {
        let plan = plan_for("Arc<Option<Vec<String>>>");

        assert_eq!(tokens(&plan.return_ty), tokens(quote!(Option<&[String]>)));
        assert_eq!(
            plan.body.to_string(),
            tokens(quote! {
                (&**(&self.field)).as_ref().map(|value| (value).as_slice())
            })
        );
    }

    #[test]
    fn smart_pointers_share_recursive_rewrite() {
        let cases = ["Box<Vec<u8>>", "Rc<Vec<u8>>", "Arc<Vec<u8>>"];

        for source in cases {
            let plan = plan_for(source);

            assert_eq!(tokens(&plan.return_ty), tokens(quote!(&[u8])), "{source}");
            assert_eq!(
                plan.body.to_string(),
                tokens(quote!((&**(&self.field)).as_slice())),
                "{source}"
            );
        }
    }
}
