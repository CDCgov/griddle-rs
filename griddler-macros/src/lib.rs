use std::collections::HashSet;

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Error, Fields, Ident, ItemStruct, Result, Token, Visibility, parse::Parse, parse_macro_input,
};

mod kw {
    syn::custom_keyword!(product);
}

struct ProductInput {
    structs: Vec<ItemStruct>,
    product_visibility: Visibility,
    product_name: Ident,
}

impl Parse for ProductInput {
    fn parse(input: syn::parse::ParseStream<'_>) -> Result<Self> {
        let mut structs = Vec::new();

        while !starts_product(input) {
            structs.push(input.parse()?);
        }

        let product_visibility = if input.peek(Token![pub]) {
            input.parse()?
        } else {
            Visibility::Inherited
        };
        input.parse::<kw::product>()?;
        let product_name = input.parse()?;
        input.parse::<Token![;]>()?;

        Ok(Self {
            structs,
            product_visibility,
            product_name,
        })
    }
}

/// Declares constituent structs and a named product struct.
///
/// The product uses declaration order and provides a lazy conversion from the
/// corresponding Cartesian product experiment.
///
/// The syntax is:
/// - One or more struct declarations, which can be public or private.
/// - A `product` declaration, which can be public or private.
///
/// ```text
/// struct A { ... }
/// pub product P;
/// ```
///
/// Note that:
/// - The order of the structs determines the factors accepted by `P::from`.
///   For structs `A`, `B`, `C`, declared in that order, pass a product of
///   `Experiment<A>`, `Experiment<B>`, and `Experiment<C>`.
/// - A public product will have all public fields.
/// - You probably want to implement `Clone` for each struct.
#[proc_macro]
pub fn struct_product(input: TokenStream) -> TokenStream {
    match expand(parse_macro_input!(input as ProductInput)) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

fn starts_product(input: syn::parse::ParseStream<'_>) -> bool {
    if input.peek(kw::product) {
        return true;
    }
    if input.peek(Token![pub]) {
        let fork = input.fork();
        return fork.parse::<Token![pub]>().is_ok() && fork.peek(kw::product);
    }
    false
}

fn expand(mut input: ProductInput) -> Result<proc_macro2::TokenStream> {
    if input.structs.len() < 2 {
        return Err(Error::new_spanned(
            &input.product_name,
            "a product requires at least two constituent structs",
        ));
    }

    let mut structs_by_name = HashSet::new();
    let mut fields = Vec::new();

    for item in &mut input.structs {
        if !item.generics.params.is_empty() || item.generics.where_clause.is_some() {
            return Err(Error::new_spanned(
                &item.ident,
                "generic constituent structs are not supported",
            ));
        }

        if !structs_by_name.insert(item.ident.to_string()) {
            return Err(Error::new_spanned(
                &item.ident,
                "duplicate constituent struct name",
            ));
        }

        let named_fields = match &mut item.fields {
            Fields::Named(named) => named,
            _ => {
                return Err(Error::new_spanned(
                    &item.ident,
                    "constituent structs must have named fields",
                ));
            }
        };

        if matches!(item.vis, Visibility::Public(_)) {
            for field in &mut named_fields.named {
                field.vis = syn::parse_quote!(pub);
            }
        }

        for field in &named_fields.named {
            let field_name = field.ident.clone().expect("named fields have identifiers");
            fields.push((item.ident.clone(), field_name, field.ty.clone()));
        }
    }

    let mut field_names = HashSet::new();
    for (_, field_name, _) in &fields {
        if !field_names.insert(field_name.to_string()) {
            return Err(Error::new_spanned(
                field_name,
                format!("duplicate product field `{field_name}`"),
            ));
        }
    }

    let struct_idents: Vec<_> = input
        .structs
        .iter()
        .map(|item| item.ident.clone())
        .collect();
    let struct_bindings: Vec<_> = (0..struct_idents.len())
        .map(|index| format_ident!("__griddle_factor_{index}"))
        .collect();
    let nested_type = left_nested(&struct_idents);
    let nested_pattern = left_nested(&struct_bindings);
    let product_name = &input.product_name;
    let product_visibility = &input.product_visibility;
    let constituent_structs = &input.structs;
    let product_fields = if matches!(product_visibility, Visibility::Public(_)) {
        fields
            .iter()
            .map(|(_, name, ty)| quote! { pub #name: #ty })
            .collect::<Vec<_>>()
    } else {
        fields
            .iter()
            .map(|(_, name, ty)| quote! { #name: #ty })
            .collect::<Vec<_>>()
    };
    let field_moves = fields.iter().map(|(owner, name, _)| {
        let binding_index = input
            .structs
            .iter()
            .position(|item| item.ident == *owner)
            .expect("validated product field owner");
        let binding = &struct_bindings[binding_index];
        quote! { #name: #binding.#name }
    });

    Ok(quote! {
        #(#constituent_structs)*

        #product_visibility struct #product_name {
            #(#product_fields,)*
        }

        impl #product_name {
            #product_visibility fn from(
                experiment: ::griddler::Experiment<#nested_type>,
            ) -> ::griddler::Experiment<Self> {
                experiment.map(|#nested_pattern| Self {
                    #(#field_moves,)*
                })
            }
        }
    })
}

fn left_nested(items: &[Ident]) -> proc_macro2::TokenStream {
    let mut iter = items.iter();
    let first = iter.next().expect("non-empty product");
    let mut result = quote! { #first };

    for item in iter {
        result = quote! { (#result, #item) };
    }

    result
}
