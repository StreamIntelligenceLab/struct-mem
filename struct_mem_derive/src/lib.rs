use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

// Helper function to extract field accessors
fn get_field_accessors(data: &Data) -> (Vec<proc_macro2::TokenStream>, Vec<String>) {
    match data {
        Data::Struct(ref s) => match s.fields {
            Fields::Named(ref fields) => {
                let accessors: Vec<_> = fields.named.iter().map(|f| {
                    let ident = f.ident.as_ref().unwrap();
                    quote! { &self.#ident }
                }).collect();
                let names: Vec<_> = fields.named.iter().map(|f| {
                    f.ident.as_ref().unwrap().to_string()
                }).collect();
                (accessors, names)
            }
            Fields::Unnamed(ref fields) => {
                let accessors: Vec<_> = (0..fields.unnamed.len())
                    .map(|i| {
                        let idx = syn::Index::from(i);
                        quote! { &self.#idx }
                    })
                    .collect();
                let names: Vec<_> = (0..fields.unnamed.len())
                    .map(|i| i.to_string())
                    .collect();
                (accessors, names)
            }
            Fields::Unit => (vec![], vec![]),
        },
        _ => (vec![], vec![]),
    }
}

// Helper function to get field types for where clause
fn get_field_types(data: &Data) -> Vec<syn::Type> {
    match data {
        Data::Struct(ref s) => {
            s.fields.iter().map(|f| f.ty.clone()).collect()
        }
        _ => vec![],
    }
}

#[proc_macro_derive(StructMem)]
pub fn derive_struct_mem(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let generics = input.generics;
    let (impl_g, ty_g, where_c) = generics.split_for_impl();

    let expanded = quote! {
        impl #impl_g struct_mem::StructMem for #name #ty_g #where_c {
            const STACK_SIZE: usize = ::std::mem::size_of::<Self>();
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(DeepMem)]
pub fn derive_deep_mem(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let mut generics = input.generics;
    
    // Add DeepMem bounds for all field types
    let field_types = get_field_types(&input.data);
    if !field_types.is_empty() {
        let where_clause = generics.make_where_clause();
        for ty in field_types {
            where_clause.predicates.push(
                syn::parse_quote!(#ty: struct_mem::DeepMem)
            );
        }
    }

    let (accessors, _) = get_field_accessors(&input.data);
    let heap_sum = if accessors.is_empty() {
        quote! { 0 }
    } else {
        quote! {
            0 #( + struct_mem::DeepMem::heap_bytes(#accessors) )*
        }
    };

    let (impl_g, ty_g, where_c) = generics.split_for_impl();

    let expanded = quote! {
        impl #impl_g struct_mem::DeepMem for #name #ty_g #where_c {
            fn heap_bytes(&self) -> usize {
                #heap_sum
            }
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(MemTree)]
pub fn derive_mem_tree(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let mut generics = input.generics;
    
    // Add DeepMem bounds for all field types
    let field_types = get_field_types(&input.data);
    if !field_types.is_empty() {
        let where_clause = generics.make_where_clause();
        for ty in field_types {
            where_clause.predicates.push(
                syn::parse_quote!(#ty: struct_mem::DeepMem)
            );
        }
    }

    let (accessors, names) = get_field_accessors(&input.data);
    let field_lines = if accessors.is_empty() {
        quote! {}
    } else {
        quote! {
            #(
                {
                    let field_ref = #accessors;
                    let f_stack = ::std::mem::size_of_val(field_ref);
                    let f_heap = struct_mem::DeepMem::heap_bytes(field_ref);
                    let f_total = f_stack + f_heap;
                    println!("    ....{} -> {} bytes (stack: {}, heap: {})", 
                             #names, f_total, f_stack, f_heap);
                }
            )*
        }
    };

    let (impl_g, ty_g, where_c) = generics.split_for_impl();

    let expanded = quote! {
        impl #impl_g struct_mem::MemTree for #name #ty_g #where_c {
            fn print_mem_tree(&self) {
                let stack = ::std::mem::size_of_val(self);
                let heap = struct_mem::DeepMem::heap_bytes(self);
                let total = stack + heap;

                println!("{} -> {} bytes (stack: {}, heap: {})", 
                         ::std::any::type_name::<Self>(), total, stack, heap);

                #field_lines
            }
        }
    };

    TokenStream::from(expanded)
}
