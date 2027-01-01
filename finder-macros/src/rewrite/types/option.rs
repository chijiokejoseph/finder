//! Getter planning for `Option<T>` fields.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Type, parse_quote};

use crate::{
    copy_trait::is_copy_type,
    rewrite::{build_plan::build_plan, getter_plan::GetterPlan},
};

/// Builds a getter plan for an `Option<T>` field.
///
/// `Copy` inner types are returned by value as `Option<T>` via `Option::copied`.
/// Other inner types are borrowed with `Option::as_ref` and mapped through their
/// own recursive plan, producing `Option<InnerView>`.
pub(in crate::rewrite) fn build_option_plan(inner_ty: &Type, value: TokenStream) -> GetterPlan {
    // Copy inner values are returned directly instead of borrowed.
    if is_copy_type(inner_ty) {
        return GetterPlan {
            return_ty: parse_quote!(Option<#inner_ty>),
            body: quote!(#value.as_ref().copied()),
        };
    }

    // Map the inner plan over the borrowed Option value.
    let inner_plan = build_plan(inner_ty, quote!((*value)));
    let inner_return_ty = inner_plan.return_ty;
    let inner_body = inner_plan.body;

    // Wrap the mapped inner return type and body in Option.
    GetterPlan {
        return_ty: parse_quote!(Option<#inner_return_ty>),
        body: quote!(#value.as_ref().map(|value| #inner_body)),
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::rewrite::tests::{plan_for, tokens};

    #[test]
    fn option_copy_inner_is_returned_by_value() {
        // Build a plan for an Option holding a Copy primitive.
        let plan = plan_for("Option<i32>");

        // Check the by-value return type and copied body.
        assert_eq!(tokens(&plan.return_ty), tokens(quote!(Option<i32>)));
        assert_eq!(
            plan.body.to_string(),
            tokens(quote!(self.field.as_ref().copied()))
        );
    }

    #[test]
    fn option_non_copy_inner_uses_mapped_plan() {
        // Build a plan for an Option holding a non-Copy owned string.
        let plan = plan_for("Option<String>");

        // Check the mapped return type and rewritten body.
        assert_eq!(tokens(&plan.return_ty), tokens(quote!(Option<&str>)));
        assert_eq!(
            plan.body.to_string(),
            tokens(quote! {
                self.field.as_ref().map(|value| (*value).as_str())
            })
        );
    }
}
