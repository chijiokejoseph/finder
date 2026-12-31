use proc_macro2::TokenStream;
use syn::Type;

/// The return type and body expression for one generated getter.
pub(super) struct GetterPlan {
    pub(super) return_ty: Type,
    pub(super) body: TokenStream,
}
