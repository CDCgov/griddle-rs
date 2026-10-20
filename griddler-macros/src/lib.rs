use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Attribute, Error, Field, Fields, Ident, ItemStruct, Path, Result, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
    punctuated::Punctuated,
};

mod kw {
    syn::custom_keyword!(derives);
}

struct FactorArgs {
    name: Ident,
    derives: Vec<Path>,
}

impl Parse for FactorArgs {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let name = input.parse()?;
        let mut derives = Vec::new();
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            input.parse::<kw::derives>()?;
            let content;
            syn::parenthesized!(content in input);
            derives = Punctuated::<Path, Token![,]>::parse_terminated(&content)?
                .into_iter()
                .collect();
        }
        if !input.is_empty() {
            return Err(
                input.error("expected `#[factor(Name)]` or `#[factor(Name, derives(...))]`")
            );
        }
        Ok(Self { name, derives })
    }
}

struct Group {
    name: Ident,
    fields: Vec<Field>,
    derives: Vec<Path>,
}

/// Defines a flat product and the constituent structs from which it can be built.
///
/// A `#[factor(Name)]` attribute starts a constituent group. Following fields belong
/// to that group until another `#[factor(...)]` attribute is encountered.
#[proc_macro_attribute]
pub fn product(_args: TokenStream, input: TokenStream) -> TokenStream {
    match expand_product(parse_macro_input!(input as ItemStruct)) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

fn expand_product(mut item: ItemStruct) -> Result<proc_macro2::TokenStream> {
    let product_name = item.ident.clone();
    let product_visibility = item.vis.clone();
    let named_fields = match &mut item.fields {
        Fields::Named(fields) => fields,
        _ => {
            return Err(Error::new_spanned(
                product_name,
                "#[product] requires named fields",
            ));
        }
    };
    if !item.generics.params.is_empty() || item.generics.where_clause.is_some() {
        return Err(Error::new_spanned(
            item.generics,
            "generic product structs are not supported",
        ));
    }

    let mut groups = Vec::<Group>::new();
    let mut current_group = None;
    let mut product_fields = Vec::new();
    for mut field in named_fields.named.clone() {
        let marker = take_factor_attribute(&mut field.attrs)?;
        if let Some(args) = marker {
            if groups.iter().any(|group| group.name == args.name) {
                return Err(Error::new_spanned(
                    args.name,
                    "a constituent name may be introduced only once",
                ));
            }
            groups.push(Group {
                name: args.name,
                fields: Vec::new(),
                derives: args.derives,
            });
            current_group = Some(groups.len() - 1);
        }
        let group_index = current_group.ok_or_else(|| {
            Error::new_spanned(
                &field,
                "the first product field must have a `#[factor(Constituent)]` attribute",
            )
        })?;
        let field_name = field.ident.clone().expect("named fields were validated");
        groups[group_index].fields.push(field.clone());
        product_fields.push((field, group_index, field_name));
    }
    if groups.is_empty() {
        return Err(Error::new_spanned(
            product_name,
            "a product must contain at least one constituent",
        ));
    }

    let product_attrs = &item.attrs;
    let rendered_product_fields = product_fields.iter().map(|(field, _, _)| {
        let attrs = &field.attrs;
        let vis = &field.vis;
        let name = field.ident.as_ref().expect("named fields were validated");
        let ty = &field.ty;
        quote! { #(#attrs)* #vis #name: #ty }
    });
    let constituent_structs = groups.iter().map(|group| {
        let name = &group.name;
        let derives = derives_for(group);
        let fields = group.fields.iter().map(|field| {
            let attrs = &field.attrs;
            let field_name = field.ident.as_ref().expect("named fields were validated");
            let ty = &field.ty;
            quote! { #(#attrs)* #product_visibility #field_name: #ty }
        });
        quote! {
            #derives
            #product_visibility struct #name { #(#fields,)* }
        }
    });
    let constructors = groups.iter().filter_map(|group| {
        if group.fields.len() <= 1 {
            return None;
        }
        let name = &group.name;
        let args = group.fields.iter().map(|field| {
            let field_name = field.ident.as_ref().expect("named fields were validated");
            let ty = &field.ty;
            quote! { #field_name: #ty }
        });
        let fields = group.fields.iter().map(|field| {
            let field_name = field.ident.as_ref().expect("named fields were validated");
            quote! { #field_name }
        });
        Some(quote! {
            impl #name {
                pub fn new(#(#args),*) -> Self { Self { #(#fields),* } }
            }
        })
    });
    let scalar_conversions = groups.iter().map(|group| {
        let name = &group.name;
        if group.fields.len() == 1 {
            let field = &group.fields[0];
            let field_name = field.ident.as_ref().expect("named fields were validated");
            let ty = &field.ty;
            quote! {
                impl ::griddler::Factor for #name {
                    type Input = #ty;
                    fn from_input(value: #ty) -> Self { Self { #field_name: value } }
                }
                impl ::core::convert::From<#ty> for #name {
                    fn from(value: #ty) -> Self { Self { #field_name: value } }
                }
            }
        } else {
            quote! {}
        }
    });

    let product_conversion = product_conversion(&groups, &product_fields, &product_name);
    let names: Vec<_> = groups.iter().map(|group| group.name.clone()).collect();
    let multiplication = multiplication_impls(&names);

    Ok(quote! {
        #(#constituent_structs)*
        #(#product_attrs)*
        #[derive(Clone)]
        #product_visibility struct #product_name { #(#rendered_product_fields,)* }
        #product_conversion
        #(#constructors)*
        #(#scalar_conversions)*
        #multiplication
    })
}

fn take_factor_attribute(attrs: &mut Vec<Attribute>) -> Result<Option<FactorArgs>> {
    let Some(position) = attrs
        .iter()
        .position(|attribute| attribute.path().is_ident("factor"))
    else {
        return Ok(None);
    };
    let attribute = attrs.remove(position);
    Ok(Some(attribute.parse_args()?))
}

fn derives_for(group: &Group) -> proc_macro2::TokenStream {
    let mut derives = vec![quote! { Clone }];
    for derive in &group.derives {
        if derive
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Clone")
        {
            continue;
        }
        derives.push(quote! { #derive });
    }
    quote! { #[derive(#(#derives),*)] }
}

fn product_conversion(
    groups: &[Group],
    product_fields: &[(Field, usize, Ident)],
    product_name: &Ident,
) -> proc_macro2::TokenStream {
    let bindings: Vec<_> = groups
        .iter()
        .enumerate()
        .map(|(index, _)| format_ident!("__griddle_factor_{index}"))
        .collect();
    let (product_type, product_pattern) = product_type_and_pattern(groups, &bindings);
    let fields = product_fields.iter().map(|(_, group_index, field_name)| {
        let binding = &bindings[*group_index];
        quote! { #field_name: #binding.#field_name }
    });
    quote! {
        impl ::core::convert::From<#product_type> for #product_name {
            fn from(#product_pattern: #product_type) -> Self {
                Self { #(#fields,)* }
            }
        }
    }
}

fn product_type_and_pattern(
    groups: &[Group],
    bindings: &[Ident],
) -> (proc_macro2::TokenStream, proc_macro2::TokenStream) {
    if groups.len() == 1 {
        let group = &groups[0].name;
        let binding = &bindings[0];
        (quote! { #group }, quote! { #binding })
    } else {
        let names = groups.iter().map(|group| &group.name);
        (
            quote! { ::griddler::Product<(#(#names),*)> },
            quote! { ::griddler::Product((#(#bindings),*)) },
        )
    }
}

fn multiplication_impls(names: &[Ident]) -> proc_macro2::TokenStream {
    let count = names.len();
    let mut implementations = Vec::new();
    for lhs_mask in 1usize..(1usize << count) {
        for rhs_mask in 1usize..(1usize << count) {
            if lhs_mask & rhs_mask != 0 {
                continue;
            }
            let lhs = subset_indices(lhs_mask, count);
            let rhs = subset_indices(rhs_mask, count);
            // Implementations with two library-owned Product wrappers would
            // violate the orphan rules when this macro is used downstream.
            // Chaining a product with one constituent covers the public API.
            if lhs.len() > 1 && rhs.len() > 1 {
                continue;
            }
            let union = subset_indices(lhs_mask | rhs_mask, count);
            let lhs_bindings: Vec<_> = lhs
                .iter()
                .map(|i| format_ident!("__griddle_lhs_{i}"))
                .collect();
            let rhs_bindings: Vec<_> = rhs
                .iter()
                .map(|i| format_ident!("__griddle_rhs_{i}"))
                .collect();
            let (lhs_type, lhs_pattern) = subset_type_and_pattern(names, &lhs, &lhs_bindings);
            let (rhs_type, rhs_pattern) = subset_type_and_pattern(names, &rhs, &rhs_bindings);
            let output_type = subset_product_type(names, &union);
            let output_values = union.iter().map(|index| {
                if let Some(position) = lhs.iter().position(|value| value == index) {
                    let binding = &lhs_bindings[position];
                    quote! { #binding }
                } else {
                    let position = rhs.iter().position(|value| value == index).unwrap();
                    let binding = &rhs_bindings[position];
                    quote! { #binding }
                }
            });
            implementations.push(quote! {
                impl ::griddler::ProductCombine<#rhs_type> for #lhs_type {
                    type Output = #output_type;
                    fn combine(
                        #lhs_pattern: #lhs_type,
                        #rhs_pattern: #rhs_type,
                    ) -> Self::Output {
                        ::griddler::Product((#(#output_values),*))
                    }
                }
            });
        }
    }
    quote! { #(#implementations)* }
}

fn subset_indices(mask: usize, count: usize) -> Vec<usize> {
    (0..count)
        .filter(|index| mask & (1usize << index) != 0)
        .collect()
}

fn subset_type_and_pattern(
    names: &[Ident],
    indices: &[usize],
    bindings: &[Ident],
) -> (proc_macro2::TokenStream, proc_macro2::TokenStream) {
    if indices.len() == 1 {
        let name = &names[indices[0]];
        let binding = &bindings[0];
        (quote! { #name }, quote! { #binding })
    } else {
        let type_names = indices.iter().map(|index| &names[*index]);
        (
            quote! { ::griddler::Product<(#(#type_names),*)> },
            quote! { ::griddler::Product((#(#bindings),*)) },
        )
    }
}

fn subset_product_type(names: &[Ident], indices: &[usize]) -> proc_macro2::TokenStream {
    if indices.len() == 1 {
        let name = &names[indices[0]];
        quote! { #name }
    } else {
        let type_names = indices.iter().map(|index| &names[*index]);
        quote! { ::griddler::Product<(#(#type_names),*)> }
    }
}
