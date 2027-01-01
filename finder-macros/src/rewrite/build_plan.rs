//! Recursive planning that turns field types into getter return types and bodies.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Type, parse_quote};

use crate::copy_trait::{is_ref_type, peel_ref};

use super::{
    classify_type::classify_type,
    getter_plan::GetterPlan,
    type_layer::TypeLayer,
    types::{
        build_option_plan, build_path_plan, build_smart_pointer_plan, build_string_plan,
        build_tuple_plan, build_vec_plan,
    },
};

/// Returns the number of leading reference layers on `ty`.
///
/// Nested references are counted until the first non-reference type is reached.
fn reference_depth(mut ty: &Type) -> usize {
    // Track the number of outer reference layers seen.
    let mut depth = 0;

    // Peel references one layer at a time, counting each layer.
    while let Type::Reference(reference) = ty {
        depth += 1;
        ty = &reference.elem;
    }

    // Return the total number of leading reference layers.
    depth
}

/// Wraps a place expression in nested dereferences to reach its peeled type.
///
/// Each layer is parenthesized so the resulting expression remains safe to use
/// with method calls or field access.
fn deref_value(value: TokenStream, depth: usize) -> TokenStream {
    // Wrap the value in enough dereference operations to reach the peeled type.
    (0..depth).fold(value, |value, _| quote!((*#value)))
}

/// Recursively builds a getter plan for a place expression of type `ty`.
///
/// Leading references are peeled and dereferenced before planning the inner
/// type. Otherwise the outer type is classified through [`classify_type`] and
/// dispatched to the matching planner; unrecognized types fall back to a plain
/// `&#ty` borrow of `value`.
pub(super) fn build_plan(ty: &Type, value: TokenStream) -> GetterPlan {
    // Peel stored references and rewrite the inner type from its dereferenced place.
    if is_ref_type(ty) {
        // Remove all reference layers and dereference to the peeled place.
        let peeled = peel_ref(ty);
        let value = deref_value(value, reference_depth(ty));
        return build_plan(peeled, value);
    }

    // Classify supported wrappers, or default to borrowing the plain field type.
    match classify_type(ty) {
        Some(layer) => build_layer_plan(layer, value),
        None => GetterPlan {
            return_ty: parse_quote!(&#ty),
            body: quote!(&#value),
        },
    }
}

/// Dispatches a classified [`TypeLayer`] to its specialized planner.
///
/// The value expression is forwarded unchanged so wrapper planners can borrow,
/// dereference, or project from it before recursing.
pub(in crate::rewrite) fn build_layer_plan(layer: TypeLayer<'_>, value: TokenStream) -> GetterPlan {
    // Dispatch each supported layer to its dedicated planner.
    match layer {
        TypeLayer::String => build_string_plan(value),
        TypeLayer::PathBuf => build_path_plan(value),
        TypeLayer::Vec(element_ty) => build_vec_plan(element_ty, value),
        TypeLayer::SmartPointer(inner_ty) => build_smart_pointer_plan(inner_ty, value),
        TypeLayer::Option(inner_ty) => build_option_plan(inner_ty, value),
        TypeLayer::Tuple(elements) => build_tuple_plan(elements, value),
    }
}
