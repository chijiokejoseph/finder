use syn::{GenericArgument, Ident, PathArguments, Token, Type, punctuated::Punctuated};

mod container;
mod option;
mod string;

/// Holds the getter method and field identifiers used during getter rewriting.
#[derive(Clone, Copy)]
pub(crate) struct AccessorIdents<'a> {
    getter: &'a Ident,
    field: &'a Ident,
}

impl<'a> AccessorIdents<'a> {
    pub(crate) fn new(getter: &'a Ident, field: &'a Ident) -> Self {
        Self { getter, field }
    }
}

/// Returns the angle-bracketed generic arguments when `ty` is a supported path.
pub(crate) fn generic_type_args<'a>(
    ty: &'a Type,
    type_names: &[&str],
) -> Option<&'a Punctuated<GenericArgument, Token![,]>> {
    // Only plain path types without a qualified self can carry generic arguments.
    let Type::Path(ty_path) = ty else { return None };

    if ty_path.qself.is_some() {
        return None;
    }

    let last_segment = ty_path.path.segments.last()?;

    if !type_names
        .iter()
        .copied()
        .any(|name| last_segment.ident == name)
    {
        return None;
    }

    let PathArguments::AngleBracketed(args) = &last_segment.arguments else {
        return None;
    };

    Some(&args.args)
}

/// Extracts the single type argument from a generic argument list.
fn single_type_arg(generic_args: &Punctuated<GenericArgument, Token![,]>) -> Option<&Type> {
    // Restrict the list to exactly one argument that is a type.
    if generic_args.len() != 1 {
        return None;
    }

    let GenericArgument::Type(inner_ty) = generic_args.first()? else {
        return None;
    };

    Some(inner_ty)
}

pub(crate) use container::rewrite_vec_getter;
pub(crate) use option::rewrite_option_getter;
pub(crate) use string::rewrite_string_getter;
