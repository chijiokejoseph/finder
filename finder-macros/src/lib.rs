//! Procedural macros for deriving field getters and setters.
//!
//! This crate provides the `Getter` and `Setter` derive macros for structs with
//! named fields.
//!
//! # Examples
//!
//! ```
//! use finder_macros::{Getter, Setter};
//!
//! #[derive(Getter, Setter)]
//! struct User {
//!     name: String,
//! }
//!
//! let mut user = User {
//!     name: String::from("Ada"),
//! };
//! assert_eq!(user.get_name(), "Ada");
//! user.set_name(String::from("Grace"));
//! assert_eq!(user.get_name(), "Grace");
//! ```

mod copy_trait;
mod rewrite;

use proc_macro::TokenStream;
use proc_macro2::{Ident, Span};
use quote::quote;
use syn::{Data::Struct, DeriveInput, Fields::Named, FieldsNamed, parse_macro_input};

use crate::{
    copy_trait::{has_getter_copy, is_copy_input, is_copy_type},
    rewrite::{AccessorIdents, rewrite_option_getter, rewrite_string_getter, rewrite_vec_getter},
};

/// Extracts the named fields from a struct input.
///
/// Returns a spanned `syn::Error` when the input is not a struct or the struct
/// does not have named fields.
fn extract_named_fields(input: &DeriveInput) -> syn::Result<&FieldsNamed> {
    let ident = &input.ident;

    // Getter and Setter only support structs; reject enums and unions.
    let data = match &input.data {
        Struct(val) => val,
        _ => {
            return Err(syn::Error::new_spanned(
                ident,
                "this helper function for a derive macro only targets structs",
            ));
        }
    };

    // Tuple and unit structs have no field identifiers, so require named fields.
    let fields = match &data.fields {
        Named(fields) => fields,
        _ => {
            return Err(syn::Error::new_spanned(
                &data.fields,
                "no named struct field was found",
            ));
        }
    };

    Ok(fields)
}

/// Derives a getter method for each named struct field.
///
/// Each field `field` produces `get_<field>(&self) -> &<field type>`.
///
/// # Examples
///
/// ```
/// use finder_macros::Getter;
///
/// #[derive(Getter)]
/// struct User {
///     name: String,
/// }
///
/// let user = User {
///     name: String::from("Ada"),
/// };
/// assert_eq!(user.get_name(), "Ada");
/// ```
#[proc_macro_derive(Getter, attributes(getter))]
pub fn get_property(stream: TokenStream) -> TokenStream {
    // Parse the derive input, reporting syntax errors at their original spans.
    let input = parse_macro_input!(stream as DeriveInput);
    let ident = &input.ident;

    // Split the input generics for use in the generated implementation.
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    // Check whether the input type itself derives Copy.
    let is_all_copy = is_copy_input(&input);

    // Reject non-struct and non-named-field inputs with a spanned compile error.
    let fields = match extract_named_fields(&input) {
        Ok(fields) => fields,
        Err(e) => return e.to_compile_error().into(),
    };

    // Build one accessor per named field.
    let fn_tokens = fields
        .named
        .iter()
        .map(|f| {
            // Named-field extraction guarantees each field has an identifier.
            let name = f.ident.as_ref().unwrap();
            let ty = &f.ty;
            let name_str = name.to_string();
            let fn_name_str = format!("get_{name_str}");

            // Use the call site's span so callers can name the generated method.
            let fn_name = Ident::new(&fn_name_str, Span::call_site());

            // Check whether the field type matches a known Copy token.
            let is_field_copy = is_copy_type(ty);

            // Check whether the field has an explicit #[getter(copy)] attribute.
            let is_getter_copy = has_getter_copy(&f.attrs);

            // Return Copy-compatible fields by value.
            if is_all_copy || is_field_copy || is_getter_copy {
                return quote! {
                    pub fn #fn_name(&self) -> #ty {
                        return self.#name
                    }
                };
            }

            // Borrow fields that do not qualify for a by-value getter.
            let default_getter = quote! {
                pub fn #fn_name(&self) -> &#ty {
                    &self.#name
                }
            };

            // Prefer a specialized getter when the field is Option, Vec, or String.
            let idents = AccessorIdents::new(&fn_name, name);
            let rewritten = rewrite_option_getter(ty, idents)
                .or_else(|| rewrite_vec_getter(ty, idents))
                .or_else(|| rewrite_string_getter(ty, idents));

            rewritten.unwrap_or(default_getter)
        })
        .collect::<Vec<_>>();

    // Emit the generated implementation block.
    quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            #(#fn_tokens)*
        }
    }
    .into()
}

/// Derives a setter method for each named struct field.
///
/// Each field `field` produces `set_<field>(&mut self, value: <field type>)`.
///
/// # Examples
///
/// ```
/// use finder_macros::Setter;
///
/// #[derive(Setter)]
/// struct User {
///     name: String,
/// }
///
/// let mut user = User {
///     name: String::from("Ada"),
/// };
/// user.set_name(String::from("Grace"));
/// assert_eq!(user.name, "Grace");
/// ```
#[proc_macro_derive(Setter)]
pub fn set_property(stream: TokenStream) -> TokenStream {
    // Parse the derive input, reporting syntax errors at their original spans.
    let input = parse_macro_input!(stream as DeriveInput);
    let ident = &input.ident;

    // Split the input generics for use in the generated implementation.
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    // Reject non-struct and non-named-field inputs with a spanned compile error.
    let fields = match extract_named_fields(&input) {
        Ok(fields) => fields,
        Err(e) => return e.to_compile_error().into(),
    };

    // Build one mutator per named field.
    let fn_tokens = fields
        .named
        .iter()
        .map(|f| {
            // Named-field extraction guarantees each field has an identifier.
            let name = f.ident.as_ref().unwrap();
            let ty = &f.ty;
            let name_str = name.to_string();
            let fn_name_str = format!("set_{name_str}");

            // Use the call site's span so callers can name the generated method.
            let fn_name = Ident::new(&fn_name_str, Span::call_site());

            // Generate the setter method tokens.
            quote! {
                pub fn #fn_name(&mut self, value: #ty) {
                    return self.#name = value
                }
            }
        })
        .collect::<Vec<_>>();

    // Emit the generated implementation block.
    quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            #(#fn_tokens)*
        }
    }
    .into()
}
