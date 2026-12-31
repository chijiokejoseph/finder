use proc_macro2::TokenStream;
use syn::{Type, parse_quote};

use super::{
    classify_type::classify_type,
    getter_plan::GetterPlan,
    type_layer::TypeLayer,
    types::{
        build_option_plan, build_smart_pointer_plan, build_string_plan, build_tuple_plan,
        build_vec_plan,
    },
};

/// Recursively builds the return type and body, carrying a `&CurrentType` expression.
pub(super) fn build_plan(ty: &Type, value: TokenStream) -> GetterPlan {
    let Some(layer) = classify_type(ty) else {
        return GetterPlan {
            return_ty: parse_quote!(&#ty),
            body: value,
        };
    };

    // Dispatch each supported layer to its dedicated planner.
    match layer {
        TypeLayer::String => build_string_plan(value),
        TypeLayer::Vec(element_ty) => build_vec_plan(element_ty, value),
        TypeLayer::SmartPointer(inner_ty) => build_smart_pointer_plan(inner_ty, value),
        TypeLayer::Option(inner_ty) => build_option_plan(inner_ty, value),
        TypeLayer::Tuple(elements) => build_tuple_plan(elements, value),
    }
}
