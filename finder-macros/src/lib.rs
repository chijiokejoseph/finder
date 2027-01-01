//! Derive macros for generating field getters and setters.
//!
//! This crate provides the `Getter` and `Setter` derive macros for structs with
//! named fields. Both derives skip public fields and preserve the struct's
//! generic parameters and `where` clause in the generated implementation.
//!
//! # Generated accessors
//!
//! For each eligible private field `field`:
//!
//! - `#[derive(Getter)]` generates `fn field(&self)`. Primitive `Copy` fields
//!   and fields marked `#[getter(copy)]` are returned by value. Other fields
//!   are borrowed, with specialized returned views for common standard-library
//!   types.
//! - `#[derive(Setter)]` generates `fn set_field(&mut self, value: FieldType)`.
//!
//! `Getter` recognizes `String` (`&str`), `PathBuf` (`&Path`), `Vec<T>`
//! (`&[T]`), `Option<T>`, `Box<T>`, `Rc<T>`, `Arc<T>`, tuples, and references.
//! Reference fields are peeled before rewriting so their underlying type can
//! still use a specialized view. Use `#[getter(preserve)]` to opt out of
//! rewriting or `#[getter(nogetter)]` to skip a field entirely.
//!
//! # Compile-time errors
//!
//! Both derives emit a compile error when applied to an enum, union, tuple
//! struct, or unit struct, or when a `#[getter(...)]` attribute is malformed.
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
//! assert_eq!(user.name(), "Ada");
//! user.set_name(String::from("Grace"));
//! assert_eq!(user.name(), "Grace");
//! ```

// Internal modules for attribute parsing, type checks, and getter rewriting.
mod attrs;
mod copy_trait;
mod rewrite;

// External crates used by the proc-macro entry points.
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Error, Fields, FieldsNamed, Visibility, parse_macro_input};

// Internal helpers shared by getter and setter expansion.
use crate::{
    attrs::{GetterAttr, read_getter_attr},
    copy_trait::is_copy_type,
    rewrite::{AccessorIdents, rewrite_getter},
};

/// Extracts the named fields from a struct derive input.
///
/// Only structs with named fields are accepted; tuple structs, unit structs,
/// enums, and unions are rejected so generated accessors always have stable
/// method names.
///
/// # Errors
///
/// Returns a spanned `syn::Error` when `input` is not a struct or its fields are
/// not named.
fn extract_named_fields(input: &DeriveInput) -> syn::Result<&FieldsNamed> {
    // Ensure the derive target is a struct before inspecting its fields.
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(
            &input.ident,
            "only structs are supported",
        ));
    };

    // Require named fields so generated accessors have method names.
    let Fields::Named(fields) = &data.fields else {
        return Err(Error::new_spanned(
            &data.fields,
            "structs must have named fields",
        ));
    };

    // Return the named field list to the caller.
    Ok(fields)
}

/// Adds a field diagnostic to an accumulating error.
///
/// The first error is stored directly, and later errors are combined into it so
/// one derive expansion can report every recoverable field problem at once.
fn push_error(errors: &mut Option<Error>, err: Error) {
    // Combine with earlier diagnostics or store the first error.
    match errors {
        Some(errors) => errors.combine(err),
        None => *errors = Some(err),
    }
}

/// Derives a getter method for each non-public named struct field.
///
/// For each eligible field `field`, the derive generates a `field(&self)`
/// method. Public fields are skipped so the struct can expose its own API for
/// them.
///
/// Primitive `Copy` fields, along with fields marked with `#[getter(copy)]`,
/// are returned by value. All other fields are borrowed; supported container
/// types are rewritten to idiomatic borrowed views such as `&str` for `String`
/// and `&[T]` for `Vec<T>`. Stored reference fields are peeled before
/// rewriting, so `&String` still produces `&str`.
///
/// # Attributes
///
/// A field may carry at most one of the following flags:
///
/// - `#[getter(nogetter)]` skips the field so a custom getter can be defined.
/// - `#[getter(copy)]` returns the field by value; the field type must be `Copy`.
/// - `#[getter(preserve)]` returns `&FieldType` without rewriting the view type.
///
/// Unknown, empty, duplicate, or combined flags are rejected with a compile
/// error.
///
/// # Compile-time errors
///
/// The derive rejects enums, unions, tuple structs, unit structs, and malformed
/// `#[getter(...)]` attributes.
///
/// # Examples
///
/// ```
/// use finder_macros::Getter;
///
/// #[derive(Getter)]
/// struct User {
///     name: String,
///     #[getter(nogetter)]
///     email: String,
/// }
///
/// impl User {
///     fn email(&self) -> &str {
///         self.email.as_str()
///     }
/// }
///
/// let user = User {
///     name: String::from("Ada"),
///     email: String::from("ada@example.com"),
/// };
/// assert_eq!(user.name(), "Ada");
/// assert_eq!(user.email(), "ada@example.com");
/// ```
#[proc_macro_derive(Getter, attributes(getter))]
pub fn get_property(stream: TokenStream) -> TokenStream {
    // Parse the derive input, reporting syntax errors at their original spans.
    let input = parse_macro_input!(stream as DeriveInput);

    // Expand the getter impl or emit compile errors for invalid input.
    expand_getter(&input)
        .unwrap_or_else(|err| err.to_compile_error())
        .into()
}

/// Builds the getter implementation block for a parsed derive input.
///
/// Walks each private named field, accumulates recoverable attribute errors,
/// and returns the generated `impl` block with the input generics preserved.
///
/// # Errors
///
/// Returns a combined `syn::Error` when the input is not a struct with named
/// fields, when a field lacks an identifier, or when any field has a malformed
/// `#[getter(...)]` attribute. Unsupported field types do not error; they fall
/// back to a plain borrowed getter.
fn expand_getter(input: &DeriveInput) -> syn::Result<TokenStream2> {
    // Extract the struct identity, generics, and named fields for generation.
    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let fields = extract_named_fields(input)?;

    // Accumulate generated methods and any recoverable field errors.
    let mut fn_tokens = Vec::new();
    let mut errors = None;

    // Generate a getter for each eligible field.
    for f in &fields.named {
        // Only non-public fields receive generated getters.
        if !matches!(f.vis, Visibility::Inherited) {
            continue;
        }

        // Parse the optional getter attribute, recording errors per field.
        let getter_attr = match read_getter_attr(&f.attrs) {
            Ok(attr) => attr,
            Err(err) => {
                push_error(&mut errors, err);
                continue;
            }
        };

        // Skip fields that explicitly opt out of getter generation.
        if matches!(getter_attr, Some(GetterAttr::NoGetter)) {
            continue;
        }

        // Require and borrow the field identifier and type for code generation.
        let Some(field) = f.ident.as_ref() else {
            push_error(&mut errors, Error::new_spanned(f, "expected a named field"));
            continue;
        };
        let ty = &f.ty;
        let fn_name = field;

        // Return Copy-compatible fields by value.
        if is_copy_type(ty) || matches!(getter_attr, Some(GetterAttr::Copy)) {
            fn_tokens.push(quote! {
                pub fn #fn_name(&self) -> #ty {
                    self.#field
                }
            });
            continue;
        }

        // Borrow fields that do not qualify for a by-value getter.
        let default_getter = quote! {
            pub fn #fn_name(&self) -> &#ty {
                &self.#field
            }
        };

        // Honor explicit requests to preserve the borrowed field type.
        if matches!(getter_attr, Some(GetterAttr::Preserve)) {
            fn_tokens.push(default_getter);
            continue;
        }

        // Prefer a specialized getter when the field type is supported.
        let idents = AccessorIdents::new(fn_name, field);
        let rewritten = rewrite_getter(ty, idents);
        fn_tokens.push(rewritten.unwrap_or(default_getter));
    }

    // Return all field diagnostics together before emitting code.
    if let Some(errors) = errors {
        return Err(errors);
    }

    // Wrap generated methods in an impl block preserving input generics.
    Ok(quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            #(#fn_tokens)*
        }
    })
}

/// Derives a setter method for each non-public named struct field.
///
/// For each eligible field `field`, the derive generates
/// `set_field(&mut self, value: FieldType)`, replacing the field with the
/// supplied owned value. Public fields are skipped. Generated implementations
/// preserve the struct's generic parameters and `where` clause.
///
/// # Compile-time errors
///
/// The derive rejects enums, unions, tuple structs, unit structs, and unnamed
/// fields.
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

    // Expand the setter impl or emit compile errors for invalid input.
    expand_setter(&input)
        .unwrap_or_else(|err| err.to_compile_error())
        .into()
}

/// Builds the setter implementation block for a parsed derive input.
///
/// Walks each private named field and returns the generated `impl` block with
/// the input generics preserved.
///
/// # Errors
///
/// Returns a `syn::Error` when the input is not a struct with named fields or
/// when a field lacks an identifier.
fn expand_setter(input: &DeriveInput) -> syn::Result<TokenStream2> {
    // Extract the struct identity, generics, and named fields for generation.
    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let fields = extract_named_fields(input)?;
    let mut fn_tokens = Vec::new();

    // Generate a setter for each eligible field.
    for f in &fields.named {
        // Only non-public fields receive generated setters.
        if !matches!(f.vis, Visibility::Inherited) {
            continue;
        }

        // Require a field identifier and derive its setter method name.
        let Some(field) = f.ident.as_ref() else {
            return Err(Error::new_spanned(f, "expected a named field"));
        };
        let ty = &f.ty;
        let fn_name = format_ident!("set_{field}");

        // Emit a setter that replaces the field with the provided value.
        fn_tokens.push(quote! {
            pub fn #fn_name(&mut self, value: #ty) {
                self.#field = value;
            }
        });
    }

    // Wrap generated methods in an impl block preserving input generics.
    Ok(quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            #(#fn_tokens)*
        }
    })
}

#[cfg(test)]
mod tests {
    use quote::{ToTokens, quote};
    use syn::{DeriveInput, parse_quote};

    use super::{expand_getter, expand_setter};

    // Render tokens to a compact string for structural comparison.
    fn tokens(value: impl ToTokens) -> String {
        // Flatten the token stream into a whitespace-delimited string.
        value.to_token_stream().to_string()
    }

    #[test]
    fn getter_uses_field_names_and_skips_public_and_nogetter_fields() {
        // Parse a struct containing eligible, public, and opted-out fields.
        let input: DeriveInput = parse_quote! {
            struct User {
                name: String,
                age: u8,
                pub visible: String,
                #[getter(nogetter)]
                custom: String,
            }
        };

        // Expand the getter derive into its generated impl tokens.
        let output = expand_getter(&input).expect("getter expansion should succeed");

        // Verify only eligible fields receive rewritten getters.
        assert_eq!(
            tokens(output),
            tokens(quote! {
                impl User {
                    pub fn name(&self) -> &str {
                        (&self.name).as_str()
                    }
                    pub fn age(&self) -> u8 {
                        self.age
                    }
                }
            })
        );
    }

    #[test]
    fn getter_supports_copy_and_preserve_overrides() {
        // Parse a struct with explicit copy and preserve getter overrides.
        let input: DeriveInput = parse_quote! {
            struct Item {
                #[getter(copy)]
                id: Id,
                #[getter(preserve)]
                name: String,
            }
        };

        // Expand the getter derive into its generated impl tokens.
        let output = expand_getter(&input).expect("getter expansion should succeed");

        // Verify each override controls its field's getter behavior.
        assert_eq!(
            tokens(output),
            tokens(quote! {
                impl Item {
                    pub fn id(&self) -> Id {
                        self.id
                    }
                    pub fn name(&self) -> &String {
                        &self.name
                    }
                }
            })
        );
    }

    #[test]
    fn getter_rejects_malformed_attributes() {
        // Parse a struct containing an unknown getter attribute flag.
        let input: DeriveInput = parse_quote! {
            struct Broken {
                #[getter(unknown)]
                value: String,
            }
        };

        // Expand the getter derive and capture the attribute error.
        let err = expand_getter(&input).expect_err("invalid attribute should fail");

        // Verify the diagnostic identifies the unknown flag.
        assert!(err.to_string().contains("unknown getter attribute"));
    }

    #[test]
    fn setter_uses_set_prefix_and_skips_public_fields() {
        // Parse a struct containing one private and one public field.
        let input: DeriveInput = parse_quote! {
            struct User {
                name: String,
                pub visible: u32,
            }
        };

        // Expand the setter derive into its generated impl tokens.
        let output = expand_setter(&input).expect("setter expansion should succeed");

        // Verify only the private field receives a generated setter.
        assert_eq!(
            tokens(output),
            tokens(quote! {
                impl User {
                    pub fn set_name(&mut self, value: String) {
                        self.name = value;
                    }
                }
            })
        );
    }

    #[test]
    fn derives_reject_non_struct_inputs() {
        // Parse an enum input that neither derive should support.
        let input: DeriveInput = parse_quote! {
            enum Choice {
                First,
            }
        };

        // Expand both derives and capture their respective errors.
        let getter_err = expand_getter(&input).expect_err("enum getter should fail");
        let setter_err = expand_setter(&input).expect_err("enum setter should fail");

        // Verify the getter error explains the struct requirement.
        assert!(
            getter_err
                .to_string()
                .contains("only structs are supported")
        );

        // Verify the setter error explains the struct requirement.
        assert!(
            setter_err
                .to_string()
                .contains("only structs are supported")
        );
    }
}
