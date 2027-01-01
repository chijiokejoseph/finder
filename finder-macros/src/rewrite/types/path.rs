//! Getter planning for `PathBuf` fields.

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse_quote;

use crate::rewrite::getter_plan::GetterPlan;

/// Builds a `&Path` getter plan for a `PathBuf` field.
///
/// The generated body borrows the field through `PathBuf::as_path`.
pub(in crate::rewrite) fn build_path_plan(value: TokenStream) -> GetterPlan {
    // Borrow a Path view from the PathBuf field.
    GetterPlan {
        return_ty: parse_quote!(&::std::path::Path),
        body: quote!(#value.as_path()),
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::rewrite::tests::{plan_for, tokens};

    #[test]
    fn pathbuf_rewrites_to_path() {
        // List bare and fully qualified PathBuf spellings.
        let cases = ["PathBuf", "std::path::PathBuf"];

        // Verify both spellings produce the same Path rewrite.
        for source in cases {
            // Build the path plan from the parsed field type.
            let plan = plan_for(source);

            // Check the Path return type and as_path body.
            assert_eq!(
                tokens(&plan.return_ty),
                tokens(quote!(&::std::path::Path)),
                "{source}"
            );
            assert_eq!(
                plan.body.to_string(),
                tokens(quote!(self.field.as_path())),
                "{source}"
            );
        }
    }

    #[test]
    fn option_pathbuf_rewrites_to_optional_path() {
        // Build a plan for an optional PathBuf field.
        let plan = plan_for("Option<PathBuf>");

        // Check the optional Path return type and mapped as_path body.
        assert_eq!(
            tokens(&plan.return_ty),
            tokens(quote!(Option<&::std::path::Path>))
        );
        assert_eq!(
            plan.body.to_string(),
            tokens(quote! {
                self.field.as_ref().map(|value| (*value).as_path())
            })
        );
    }
}
