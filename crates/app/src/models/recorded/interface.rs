use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use syn::punctuated::Punctuated;
use syn::{
    Expr, FnArg, GenericArgument, ImplItem, Item, ItemImpl, Lit, PathArguments, Token, TraitItemFn,
    Type,
};

const JSON: &str = "json";

/// Read from the source, since qtbridge cannot list a meta object and drops the names of arguments.
#[derive(Default)]
pub struct Interface {
    pub name: String,
    pub properties: BTreeMap<String, String>,
    pub slots: BTreeMap<String, Signature>,
    pub signals: BTreeMap<String, Signature>,
}

#[derive(Serialize)]
pub struct Signature {
    takes: Vec<String>,
    returns: String,
}

impl Interface {
    pub fn read(source: &str) -> Self {
        let path = folder().join(format!("{source}.rs"));
        let file = syn::parse_file(&fs::read_to_string(path).unwrap()).unwrap();

        let block = file.items.iter().find_map(|item| {
            let Item::Impl(block) = item else { return None };
            marked(&block.attrs, "qobject").then_some(block)
        });

        Self::of(block.unwrap())
    }

    pub fn json_members(&self) -> BTreeSet<&str> {
        let properties = self.properties.iter();
        let slots = self.slots.iter().map(|(name, slot)| (name, &slot.returns));

        properties
            .chain(slots)
            .filter(|(_, kind)| *kind == JSON)
            .map(|(name, _)| name.as_str())
            .collect()
    }

    fn of(block: &ItemImpl) -> Self {
        let mut interface = Self {
            name: qml_type(&block.self_ty),
            ..Self::default()
        };

        let mut getters = BTreeMap::new();
        let mut functions = BTreeMap::new();

        for item in &block.items {
            if let ImplItem::Macro(property) = item
                && property.mac.path.is_ident("qproperty")
            {
                getters.extend([property_of(&property.mac)]);
            }

            if let ImplItem::Fn(function) = item {
                let kind = if marked(&function.attrs, "qslot") {
                    &mut interface.slots
                } else {
                    &mut functions
                };

                kind.extend([Signature::named(&function.sig)]);
            }

            if let ImplItem::Verbatim(tokens) = item {
                // A signal has no body, which `syn` knows from traits only.
                let signal = syn::parse2::<TraitItemFn>(tokens.clone()).unwrap();
                interface.signals.extend([Signature::named(&signal.sig)]);
            }
        }

        interface.properties = getters
            .into_iter()
            .map(|(name, getter)| (name, functions[&getter].returns.clone()))
            .collect();

        interface
    }
}

impl Signature {
    fn named(signature: &syn::Signature) -> (String, Self) {
        let takes = signature
            .inputs
            .iter()
            .filter_map(|input| match input {
                FnArg::Receiver(_) => None,
                FnArg::Typed(argument) => Some(argument),
            })
            .map(|argument| {
                let syn::Pat::Ident(name) = &*argument.pat else {
                    panic!("an argument without a name")
                };

                format!("{}: {}", name.ident, qml_type(&argument.ty))
            })
            .collect();

        let returns = match &signature.output {
            syn::ReturnType::Default => "void".to_owned(),
            syn::ReturnType::Type(_, kind) => qml_type(kind),
        };

        (signature.ident.to_string(), Self { takes, returns })
    }
}

pub fn sources() -> Vec<String> {
    fs::read_dir(folder())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .filter(|path| fs::read_to_string(path).unwrap().contains("\n#[qobject"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .collect()
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/models")
}

fn marked(attributes: &[syn::Attribute], name: &str) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.path().is_ident(name))
}

/// The name and the getter of `qproperty!("name", Read = getter, …)`.
fn property_of(property: &syn::Macro) -> (String, String) {
    let parts = property
        .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
        .unwrap();

    let mut name = None;
    let mut getter = None;

    for part in &parts {
        if let Expr::Lit(literal) = part
            && let Lit::Str(text) = &literal.lit
        {
            name = Some(text.value());
        }

        if let Expr::Assign(assign) = part
            && let (Expr::Path(key), Expr::Path(value)) = (&*assign.left, &*assign.right)
            && key.path.is_ident("Read")
        {
            getter = value.path.get_ident().map(ToString::to_string);
        }
    }

    (name.unwrap(), getter.unwrap())
}

/// The type as a QML function would name it, and `json` for a `Value`.
fn qml_type(kind: &Type) -> String {
    let Type::Path(path) = kind else {
        panic!("a type that QML does not know")
    };

    let last = path.path.segments.last().unwrap();
    let name = last.ident.to_string();

    match (name.as_str(), &last.arguments) {
        ("String", _) => "string".to_owned(),
        ("i32", _) => "int".to_owned(),
        ("i64" | "f64", _) => "real".to_owned(),
        ("Value", _) => JSON.to_owned(),
        ("Vec", PathArguments::AngleBracketed(items)) => match items.args.first() {
            Some(GenericArgument::Type(item)) => format!("list<{}>", qml_type(item)),
            _ => panic!("a list without a type"),
        },
        _ => name,
    }
}
