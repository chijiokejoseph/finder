//! Getter plan data shared by the recursive type planners.

use proc_macro2::TokenStream;
use syn::Type;

/// Return type and body expression for one generated getter.
///
/// Plans are combined recursively: a wrapper planner builds a new return type
/// and body using the plan returned by its inner type.
pub(super) struct GetterPlan {
    /// Return type emitted for the generated getter.
    pub(super) return_ty: Type,
    /// Body expression emitted for the generated getter.
    pub(super) body: TokenStream,
}
