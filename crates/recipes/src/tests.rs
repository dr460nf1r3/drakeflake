mod data;
mod texts;

use std::collections::BTreeMap;

use drakeflake_hardware::{Cpu, Facts};
use drakeflake_render::{OptionName, UserName};
use drakeflake_store::{OptionDecl, OptionIndex, Package, PackageIndex};

use crate::recipe::{Choices, parse};
use crate::{Form, Kind, Recipe, World};

pub const TLP_SETTINGS: &str = "attribute set of (boolean or signed integer or floating point number or string or list of string)";

/// Everything the recipes of the app look for on NixOS.
const OPTIONS: &[(&str, &str)] = &[
    ("programs.steam.enable", "boolean"),
    ("programs.steam.remotePlay.openFirewall", "boolean"),
    (
        "programs.steam.localNetworkGameTransfers.openFirewall",
        "boolean",
    ),
    ("programs.steam.dedicatedServer.openFirewall", "boolean"),
    ("programs.steam.extraCompatPackages", "list of package"),
    ("services.power-profiles-daemon.enable", "boolean"),
    ("services.tlp.enable", "boolean"),
    ("services.tlp.settings", TLP_SETTINGS),
    ("services.auto-cpufreq.enable", "boolean"),
    ("services.tuned.enable", "boolean"),
    ("services.watt.enable", "boolean"),
    ("hardware.system76.power-daemon.enable", "boolean"),
    ("services.thermald.enable", "boolean"),
    ("services.flatpak.enable", "boolean"),
    ("services.gnome.gnome-software.enable", "boolean"),
    ("xdg.portal.enable", "boolean"),
    ("xdg.portal.extraPortals", "list of package"),
    ("users.users.<name>.extraGroups", "list of string"),
];

/// The options and packages of a made up configuration of `alice`.
pub struct Fixture {
    pub options: OptionIndex,
    pub home: OptionIndex,
    pub packages: PackageIndex,
    pub users: Vec<UserName>,
    pub facts: Option<Facts>,
    pub kind: Kind,
}

impl Fixture {
    pub fn nixos() -> Self {
        Self::without("")
    }

    /// `name` is an option or a package that the configuration does not have.
    pub fn without(name: &str) -> Self {
        let options = OPTIONS.iter().copied().filter(|(known, _)| *known != name);

        let packages = ["flatpak", "steam"]
            .into_iter()
            .filter(|attr| *attr != name)
            .map(|attr| Package {
                attr: attr.into(),
                ..Package::default()
            });

        Self {
            options: index(options),
            home: index([(
                "home-manager.users.alice.xdg.systemDirs.data",
                "list of string",
            )]),
            packages: PackageIndex::from_entries(packages.collect()),
            users: vec!["alice".into()],
            facts: None,
            kind: Kind::Nixos,
        }
    }

    pub fn home() -> Self {
        Self {
            options: index([("xdg.systemDirs.data", "list of string")]),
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

fn index<'a>(options: impl IntoIterator<Item = (&'a str, &'a str)>) -> OptionIndex {
    OptionIndex::from_entries(
        options
            .into_iter()
            .map(|(name, type_name)| OptionDecl {
                name: OptionName::from(name),
                type_name: type_name.to_owned(),
                ..OptionDecl::default()
            })
            .collect(),
    )
}
