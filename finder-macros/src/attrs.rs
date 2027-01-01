//! Parsing for `#[getter(...)]` helper attributes.
//!
//! Exactly one of `copy`, `preserve`, or `nogetter` may be supplied per field.

use syn::{Attribute, Error};

/// Behavior selected by a field's `#[getter(...)]` helper attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GetterAttr {
    /// Return the field by value; the field type must implement `Copy`.
    Copy,
    /// Borrow the field without rewriting its type to a specialized view.
    Preserve,
    /// Skip getter generation for the field.
    NoGetter,
}

/// Parses the optional `#[getter(...)]` attribute from a field.
///
/// Each field may specify at most one supported flag: `copy`, `preserve`, or
/// `nogetter`. Fields without a `#[getter(...)]` attribute return `Ok(None)`.
///
/// # Errors
///
/// Returns a spanned `syn::Error` when a `#[getter(...)]` attribute is empty,
/// contains an unknown flag, or specifies more than one flag across one or more
/// attributes.
pub(crate) fn read_getter_attr(attrs: &[Attribute]) -> syn::Result<Option<GetterAttr>> {
    // Track the single parsed getter flag across all attributes.
    let mut parsed = None;

    // Inspect each `#[getter(...)]` attribute in source order.
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("getter")) {
        // Detect whether this attribute contributes a flag.
        let mut found_flag = false;

        // Parse one nested flag from the current attribute.
        attr.parse_nested_meta(|meta| {
            // Resolve the flag name to a supported getter behavior.
            let flag = if meta.path.is_ident("copy") {
                GetterAttr::Copy
            } else if meta.path.is_ident("preserve") {
                GetterAttr::Preserve
            } else if meta.path.is_ident("nogetter") {
                GetterAttr::NoGetter
            } else {
                return Err(Error::new_spanned(
                    &meta.path,
                    "unknown getter attribute flag; expected `copy`, `preserve`, or `nogetter`",
                ));
            };

            // Reject any second flag so each field has one clear behavior.
            if parsed.is_some() {
                return Err(Error::new_spanned(
                    &meta.path,
                    "expected a single getter attribute flag",
                ));
            }

            // Record the parsed flag and mark this attribute as non-empty.
            parsed = Some(flag);
            found_flag = true;
            Ok(())
        })?;

        // Reject empty attributes that cannot select a behavior.
        if !found_flag {
            return Err(Error::new_spanned(
                attr,
                "getter attribute requires `copy`, `preserve`, or `nogetter`",
            ));
        }
    }

    // Return the single flag found, if any.
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use syn::{Attribute, Data, DeriveInput, Fields, parse_str};

    use super::{GetterAttr, read_getter_attr};

    // Parse field attributes from a small wrapper struct.
    fn parse_attrs(source: &str) -> Vec<Attribute> {
        // Parse source text into a probe struct with one attributed field.
        let input: DeriveInput = parse_str(&format!("struct Probe {{ {source} value: String }}"))
            .expect("probe struct should parse");

        // Require the probe to be a normal struct.
        let Data::Struct(data) = input.data else {
            panic!("probe input should be a struct");
        };

        // Require named fields so attributes can be attached to the probe.
        let Fields::Named(fields) = data.fields else {
            panic!("probe struct should have named fields");
        };

        // Extract the attributes attached to the sole probe field.
        fields
            .named
            .first()
            .expect("probe struct should have one field")
            .attrs
            .clone()
    }

    #[test]
    fn reads_supported_getter_flags() {
        // List each supported attribute alongside its expected parsed flag.
        let cases = [
            ("#[getter(copy)]", GetterAttr::Copy),
            ("#[getter(preserve)]", GetterAttr::Preserve),
            ("#[getter(nogetter)]", GetterAttr::NoGetter),
        ];

        // Verify every supported attribute parses to the matching flag.
        for (source, expected) in cases {
            // Parse the attribute from the probe field.
            let attrs = parse_attrs(source);

            // Check that the expected flag was recognized.
            assert_eq!(
                read_getter_attr(&attrs).unwrap(),
                Some(expected),
                "{source}"
            );
        }
    }

    #[test]
    fn ignores_fields_without_getter_attribute() {
        // Parse a field carrying an unrelated attribute.
        let attrs = parse_attrs("#[doc = \"field docs\"]");

        // Confirm fields without a getter attribute yield no flag.
        assert_eq!(read_getter_attr(&attrs).unwrap(), None);
    }

    #[test]
    fn rejects_unknown_duplicate_and_combined_flags() {
        // List malformed attributes that should be rejected.
        let cases = [
            "#[getter(unknown)]",
            "#[getter(copy, preserve)]",
            "#[getter(copy, copy)]",
            "#[getter()]",
        ];

        // Verify each malformed attribute produces an error.
        for source in cases {
            let attrs = parse_attrs(source);
            assert!(read_getter_attr(&attrs).is_err(), "{source}");
        }
    }
}
