mod data;
mod docs;
mod live;
mod texts;

use std::collections::BTreeMap;

use drakeflake_hardware::{Cpu, Facts, PciAddress, PciDevice};
use drakeflake_render::{OptionName, UserName};
use drakeflake_store::{OptionDecl, OptionIndex, Package, PackageIndex};
use serde_json::Value;

use crate::form::{answer_in, holes};
use crate::recipe::{Choices, parse};
use crate::world::in_home;
use crate::{Form, GROUPS, Kind, Recipe, World, recipes};

pub const TLP_SETTINGS: &str = "attribute set of (boolean or signed integer or floating point number or string or list of string)";

/// What the tests need beyond the options that the recipes name.
const OPTIONS: &[(&str, &str)] = &[
    ("hardware.graphics.extraPackages", "list of package"),
    ("programs.steam.extraCompatPackages", "list of package"),
    ("services.tlp.settings", TLP_SETTINGS),
    ("services.tuned.enable", "boolean"),
    (
        "services.home-assistant.extraComponents",
        "list of (one of \"hue\", \"zha\")",
    ),
    ("services.watt.enable", "boolean"),
    ("xdg.portal.enable", "boolean"),
    ("users.users.<name>.extraGroups", "list of string"),
    ("users.users.<name>.home", "string"),
    (
        "users.users.<name>.openssh.authorizedKeys.keys",
        "list of (optionally newline-terminated) single-line string",
    ),
    ("made.free", "open submodule of (JSON value)"),
    ("made.deep", "attribute set of (attribute set of boolean)"),
    (
        "made.either",
        "(attribute set of attribute set of (string or boolean)) or list of attribute set of (string or boolean)",
    ),
    (
        "made.ports",
        "list of 16 bit unsigned integer; between 0 and 65535 (both inclusive)",
    ),
];

/// The options and packages of a made up configuration of `alice`.
pub struct Fixture {
    pub options: OptionIndex,
    pub home: OptionIndex,
    pub packages: PackageIndex,
    pub users: Vec<UserName>,
    pub facts: Option<Facts>,
    pub values: BTreeMap<OptionName, Value>,
    pub secrets: Vec<String>,
    pub kind: Kind,
}

impl Fixture {
    pub fn nixos() -> Self {
        Self::without("")
    }

    /// `name` is an option or a package that the configuration does not have.
    pub fn without(name: &str) -> Self {
        let known = |option: &str| option != name;

        let packages = recipes()
            .iter()
            .flat_map(|recipe| &recipe.packages)
            .map(|package| package.attr.clone())
            // As in the app, whose index has no packages of nested sets.
            .filter(|attr| attr.as_str() != name && !attr.as_str().contains('.'))
            .map(|attr| Package {
                attr,
                ..Package::default()
            });

        Self {
            options: index(named(false).into_iter().filter(|(option, _)| known(option))),
            home: index(
                named(true)
                    .into_iter()
                    .filter(|(option, _)| known(option))
                    .map(|(option, ty)| (in_home(&"alice".into(), &option), ty)),
            ),
            packages: PackageIndex::from_entries(packages.collect()),
            users: vec!["alice".into()],
            facts: None,
            values: BTreeMap::new(),
            secrets: Vec::new(),
            kind: Kind::Nixos,
        }
    }

    pub fn home() -> Self {
        Self {
            options: index(named(true)),
            kind: Kind::Home,
            ..Self::nixos()
        }
    }

    pub fn on(mut self, cpu: Option<Cpu>, batteries: &[&str]) -> Self {
        let empty = tempfile::tempdir().unwrap();
        let mut facts = Facts::read(empty.path());
        facts.machine.cpu = cpu;
        facts.batteries = Some(batteries.iter().map(|&name| name.to_owned()).collect());

        self.facts = Some(facts);
        self
    }

    /// Each chip by its vendor and its bus.
    pub fn with_graphics(mut self, chips: &[(u16, u8)]) -> Self {
        let device = |&(vendor, bus): &(u16, u8)| PciDevice {
            address: PciAddress {
                domain: 0,
                bus,
                device: 0,
                function: 0,
            },
            vendor: Some(vendor),
            device: None,
            class: Some(0x03_0000),
            driver: None,
            module: None,
            modalias: None,
        };

        if let Some(facts) = &mut self.facts {
            facts.pci = Some(chips.iter().map(device).collect());
        }

        self
    }

    pub fn world(&self) -> World<'_> {
        World {
            kind: self.kind,
            options: &self.options,
            home: self
                .users
                .first()
                .filter(|_| self.kind == Kind::Nixos)
                .map(|user| (user, &self.home)),
            packages: &self.packages,
            users: &self.users,
            facts: self.facts.as_ref(),
            values: Some(&self.values),
            secrets: &self.secrets,
            flake: Some("/etc/nixos"),
        }
    }

    pub fn form<'a>(&self, recipe: &'a Recipe, answers: &[(&str, &str)]) -> Form<'a> {
        Form::new(recipe, &self.world(), &choices(answers))
    }
}

pub fn choices(answers: &[(&str, &str)]) -> Choices {
    Choices {
        answers: answers
            .iter()
            .map(|&(question, answer)| (question.to_owned(), answer.to_owned()))
            .collect(),
        ..Choices::default()
    }
}

/// A recipe with the given parts.
pub fn made(parts: &str) -> Recipe {
    let head = "id = \"made\"\ncategory = \"apps\"\ntitle = \"\"\nsummary = \"\"\nkeywords = \"\"\nkinds = [\"nixos\"]\n";
    parse(&format!("{head}{parts}")).unwrap()
}

pub fn shipped(id: &str) -> &'static Recipe {
    crate::recipe(id).unwrap()
}

/// The settings of a form by their name.
pub fn settings(form: &Form<'_>) -> BTreeMap<String, String> {
    form.settings
        .iter()
        .map(|wanted| (wanted.known.option.to_string(), wanted.input.clone()))
        .collect()
}

/// Every option of the recipes for a home, or for a system. The input tells enough of the type.
fn named(home: bool) -> BTreeMap<String, String> {
    let settings = recipes().iter().flat_map(|recipe| &recipe.settings);

    let of_recipes = settings
        .filter(|setting| setting.home == home)
        .flat_map(|setting| {
            let is_switch = matches!(setting.input.as_deref(), Some("true" | "false"));
            let type_name = if is_switch { "boolean" } else { "string" };

            setting.options.iter().map(move |option| {
                let option = holes(option)
                    .filter(|hole| *hole == "user" || answer_in(hole).is_some())
                    .fold(option.clone(), |name, hole| {
                        name.replace(&format!("{{{hole}}}"), "<name>")
                    });

                (option, type_name.to_owned())
            })
        })
        .filter(|(option, _)| !option.contains('{'));

    let others = GROUPS
        .iter()
        .flat_map(|group| &group.options)
        .map(|option| (option.to_string(), "boolean".to_owned()));

    let own = OPTIONS
        .iter()
        .map(|&(option, type_name)| (option.to_owned(), type_name.to_owned()));

    let mut all: BTreeMap<String, String> = of_recipes.collect();

    if !home {
        all.extend(others);
        all.extend(own);
    }

    all
}

fn index(options: impl IntoIterator<Item = (String, String)>) -> OptionIndex {
    OptionIndex::from_entries(
        options
            .into_iter()
            .map(|(name, type_name)| OptionDecl {
                name: OptionName::from(name),
                type_name,
                ..OptionDecl::default()
            })
            .collect(),
    )
}
