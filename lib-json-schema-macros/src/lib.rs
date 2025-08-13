//////////////////////////////////////////////////////////////////////////////////////////////////
//////////////////////////////////////////////////////////////////////////////////////////////////
// Imports
//////////////////////////////////////////////////////////////////////////////////////////////////

use proc_macro::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{parse_macro_input, Token};

//////////////////////////////////////////////////////////////////////////////////////////////////
//////////////////////////////////////////////////////////////////////////////////////////////////
// Parser
//////////////////////////////////////////////////////////////////////////////////////////////////

enum JsonSchemaDefinition {
    Object {
        #[allow(unused)] braces: syn::token::Brace,
        fields: syn::punctuated::Punctuated<ObjectPropertySchema, Token![,]>,
    },
    Array {
        #[allow(unused)] brackets: syn::token::Bracket,
        #[allow(unused)] token_item_brace_open: Token![<],
        #[allow(unused)] token_item_brace_close: Token![>],
        item: Box<JsonSchemaDefinition>
    },
    FixedArray {
        #[allow(unused)] brackets: syn::token::Bracket,
        items: syn::punctuated::Punctuated<JsonSchemaDefinition, Token![,]>,
    },
    FixedLengthArray {
        #[allow(unused)] brackets: syn::token::Bracket,
        #[allow(unused)] length: syn::LitInt,
        size: usize,
        #[allow(unused)] token_semi_colon: Token![;],
        item: Box<JsonSchemaDefinition>,
    },
    String(#[allow(unused)] syn::Ident),
    Number(#[allow(unused)] syn::Ident),
    Boolean(#[allow(unused)] syn::Ident),
    Null(#[allow(unused)] syn::Ident),
    Union {
        #[allow(unused)] token_union: Token![union],
        #[allow(unused)] braces: syn::token::Brace,
        alternatives: syn::punctuated::Punctuated<JsonSchemaDefinition, Token![,]>,
    },
    Implied {
        #[allow(unused)] implied_token: syn::Ident,
        #[allow(unused)] braces: syn::token::Brace,
        #[allow(unused)] token_kind: syn::Ident,
        payload: Implication
    }
}

enum ObjectPropertySchema {
    Regular{
        name: syn::Ident,
        #[allow(unused)] token_colon: Token![:],
        value: JsonSchemaDefinition},
    Optional{
        name: syn::Ident,
        #[allow(unused)] token_question_mark: Token![?],
        #[allow(unused)] token_colon: Token![:],
        value: JsonSchemaDefinition
    }
}

enum Implication {
    Adjacent{
        path: PathDefinition,
        rules: Option<SchemaRuleSet>
    },
    External {
        rules: Option<SchemaRuleSet>
    },
    Internal {
        path: PathDefinition,
        rules: SchemaRuleSet
    },
    Root {
        path: PathDefinition,
        rules: Option<SchemaRuleSet>
    }
}

struct PathDefinition {
    #[allow(unused)] token_path: syn::Ident,
    #[allow(unused)] token_colon: Token![:],
    parts: syn::punctuated::Punctuated<PathComponent, Token![/]>,
}

enum PathComponent {
    Field(syn::Ident),
    Index(syn::LitInt),
    Wildcard(#[allow(unused)] Token![*]),
}

struct SchemaRuleSet {
    #[allow(unused)] token_rules: syn::Ident,
    #[allow(unused)] token_colon: Token![:],
    rules: syn::punctuated::Punctuated<SchemaRule, Token![,]>,
}

struct SchemaRule {
    value: JsonValue,
    #[allow(unused)] token_eq: Token![=],
    #[allow(unused)] token_gt: Token![>],
    schema: Box<JsonSchemaDefinition>
}

enum JsonValue {
    Null(syn::Ident),
    Integer(syn::LitInt),
    String(syn::LitStr),
    Float(syn::LitFloat),
    Boolean(syn::LitBool),
    Array {
        #[allow(unused)] brackets: syn::token::Bracket,
        items: syn::punctuated::Punctuated<JsonValue, Token![,]>,
    },
    Object {
        #[allow(unused)] braces: syn::token::Brace,
        fields: syn::punctuated::Punctuated<ObjectProperty, Token![,]>,
    }
}

struct ObjectProperty {
    key: syn::Ident,
    #[allow(unused)] token_colon: Token![:],
    value: Box<JsonValue>,
}

impl Parse for JsonSchemaDefinition {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let lookahead = input.lookahead1();
        if lookahead.peek(syn::token::Brace) {
            let content;
            let braces = syn::braced!(content in input);
            let out = JsonSchemaDefinition::Object {
                braces,
                fields: content.parse_terminated(
                    ObjectPropertySchema::parse, Token![,]
                )?
            };
            Ok(out)
        } else if lookahead.peek(syn::token::Bracket) {
            let content;
            let brackets = syn::bracketed!(content in input);
            let lookahead = content.lookahead1();
            if lookahead.peek(Token![<]) {
                let token_item_brace_open = content.parse::<Token![<]>()?;
                let item = content.parse::<JsonSchemaDefinition>()?;
                let token_item_brace_close = content.parse::<Token![>]>()?;
                let out = JsonSchemaDefinition::Array {
                    brackets,
                    token_item_brace_open,
                    token_item_brace_close,
                    item: Box::new(item)
                };
                Ok(out)
            } else if lookahead.peek(syn::LitInt) {
                let length = content.parse::<syn::LitInt>()?;
                let token_semi_colon = content.parse::<Token![;]>()?;
                let item = content.parse::<JsonSchemaDefinition>()?;
                let size = length.base10_parse::<usize>()?;
                let out = JsonSchemaDefinition::FixedLengthArray {
                    brackets,
                    length,
                    token_semi_colon,
                    item: Box::new(item),
                    size
                };
                Ok(out)
            } else {
                let out = JsonSchemaDefinition::FixedArray {
                    brackets,
                    items: content.parse_terminated(
                        JsonSchemaDefinition::parse, Token![,]
                    )?
                };
                Ok(out)
            }
        } else if lookahead.peek(Token![union]) {
            let token_union = input.parse::<Token![union]>()?;
            let content;
            let braces = syn::braced!(content in input);
            let out = JsonSchemaDefinition::Union {
                token_union, braces,
                alternatives: content.parse_terminated(
                    JsonSchemaDefinition::parse, Token![,]
                )?
            };
            Ok(out)
        } else if lookahead.peek(syn::Ident) {
            let ident = input.parse::<syn::Ident>()?;
            if ident == "string" {
                Ok(JsonSchemaDefinition::String(ident))
            } else if ident == "number" {
                Ok(JsonSchemaDefinition::Number(ident))
            } else if ident == "bool" {
                Ok(JsonSchemaDefinition::Boolean(ident))
            } else if ident == "null" {
                Ok(JsonSchemaDefinition::Null(ident))
            } else {
                Err(syn::Error::new(ident.span(), "Unknown JSON schema definition"))
            }
        } else {
            Err(lookahead.error())
        }
    }
}

impl Parse for ObjectPropertySchema {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let lookahead = input.lookahead1();
        if lookahead.peek(syn::Ident) {
            let name = input.parse::<syn::Ident>()?;
            let lookahead = input.lookahead1();
            let out = if lookahead.peek(Token![?]) {
                let token_question_mark = input.parse::<Token![?]>()?;
                let (token_colon, value) = parse_property_value(input)?;
                ObjectPropertySchema::Optional {
                    name, token_question_mark, token_colon, value
                }
            } else {
                let (token_colon, value) = parse_property_value(input)?;
                ObjectPropertySchema::Regular {
                    name, token_colon, value
                }
            };
            Ok(out)
        } else {
            Err(lookahead.error())
        }
    }
}

fn parse_property_value(input: ParseStream) -> syn::Result<(Token![:], JsonSchemaDefinition)> {
    let lookahead = input.lookahead1();
    if lookahead.peek(Token![:]) {
        let colon = input.parse::<Token![:]>()?;
        let value = input.parse::<JsonSchemaDefinition>()?;
        Ok((colon, value))
    } else {
        Err(lookahead.error())
    }
}

//////////////////////////////////////////////////////////////////////////////////////////////////
//////////////////////////////////////////////////////////////////////////////////////////////////
// Generation
//////////////////////////////////////////////////////////////////////////////////////////////////

fn generate_recursive(def: JsonSchemaDefinition) -> proc_macro2::TokenStream {
    match def {
        JsonSchemaDefinition::Object { fields, .. } => {
            let inner = fields.into_iter()
                .map(generate_property_field);
            quote!{
                {
                    let mut mapping = std::collections::HashMap::new();
                    #(#inner)*
                    ::lib_json_schema::schema::JsonSchema::Object(mapping)
                }
            }
        }
        JsonSchemaDefinition::Array { item, ..  } => {
            let inner = generate_recursive(*item);
            quote!{
                ::lib_json_schema::schema::JsonSchema::Array(Box::new(#inner))
            }
        }
        JsonSchemaDefinition::FixedArray { items, .. } => {
            let inner = items.into_iter()
                .map(generate_recursive);
            quote!{
                ::lib_json_schema::schema::JsonSchema::FixedArray(
                    vec![#(#inner),*]
                )
            }
        }
        JsonSchemaDefinition::FixedLengthArray { size, item, .. } => {
            let inner = generate_recursive(*item);
            quote!{
                ::lib_json_schema::schema::JsonSchema::FixedLengthArray{
                    length: #size, item: Box::new(#inner)
                }
            }
        }
        JsonSchemaDefinition::String(_) => quote!{
            ::lib_json_schema::schema::JsonSchema::String
        },
        JsonSchemaDefinition::Number(_) => quote!{
            ::lib_json_schema::schema::JsonSchema::Number
        },
        JsonSchemaDefinition::Boolean(_) => quote!{
            ::lib_json_schema::schema::JsonSchema::Bool
        },
        JsonSchemaDefinition::Null(_) => quote!{
            ::lib_json_schema::schema::JsonSchema::Null
        },
        JsonSchemaDefinition::Union { alternatives, .. } => {
            let inner = alternatives.into_iter().map(generate_recursive);
            quote!{ ::lib_json_schema::schema::JsonSchema::Union(vec![#(#inner),*]) }
        }
    }
}

fn generate_property_field(p: ObjectPropertySchema) -> proc_macro2::TokenStream {
    match p {
        ObjectPropertySchema::Regular { name, value, .. } => {
            let inner = generate_recursive(value);
            quote!{ mapping.insert(String::from(stringify!(#name)), #inner); }
        }
        ObjectPropertySchema::Optional { name, value, .. } => {
            let inner = generate_recursive(value);
            quote! {
                mapping.insert(
                    String::from(stringify!(#name)),
                    ::lib_json_schema::schema::JsonSchema::Optional(Box::new(#inner))
                );
            }
        }
    }
}

//////////////////////////////////////////////////////////////////////////////////////////////////
//////////////////////////////////////////////////////////////////////////////////////////////////
// Macro
//////////////////////////////////////////////////////////////////////////////////////////////////

#[proc_macro]
pub fn json_schema(input: TokenStream) -> TokenStream {
    let def = parse_macro_input!(input as JsonSchemaDefinition);
    let out = generate_recursive(def);
    out.into()
}
