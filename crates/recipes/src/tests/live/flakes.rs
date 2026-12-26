use core::fmt::Write as _;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, str};

use drakeflake_flake::{Nix, OptionSource, Skips, SystemKind, Target, eval_options_doc};
use drakeflake_hardware::Facts;
use drakeflake_render::{OptionName, PackageAttr, UserName};
use drakeflake_store::{OptionIndex, Package, PackageIndex};
use serde_json::Value;

use super::cases::Case;
use crate::{Kind, Recipe, World};

/// Where the fixture of a kind has its configuration.
struct Place {
    fixture: &'static str,
    output: &'static str,
    modules: &'static str,
    host: &'static str,
    system: SystemKind,
}

/// A flake of the fixtures with what the recipes need to know of it.
pub struct Base {
    kind: Kind,
    /// The attribute of the configuration.
    installable: String,
    flake: PathBuf,
    options: OptionIndex,
    home: Option<OptionIndex>,
    packages: PackageIndex,
    users: Vec<UserName>,
    values: BTreeMap<OptionName, Value>,
}

impl Base {
    pub fn new(kind: Kind, recipes: &[&Recipe], folder: &Path) -> Self {
        let Place {
            output,
            host,
            system,
            fixture: _,
            modules: _,
        } = place(kind);

        write_flake(recipes, kind, folder);

        let alice = UserName::from("alice");
        let target = Target {
            flake: folder.to_string_lossy().into_owned(),
            host: host.into(),
            kind: system,
        };

        let index = |tree: &OptionSource| {
            let doc =
                eval_options_doc(&Nix::system(), &target, tree, &mut Skips::quiet(Vec::new()))
                    .unwrap();

            doc.parse::<OptionIndex>().unwrap()
        };

        let mut base = Self {
            kind,
            installable: format!("{output}.\"{host}\""),
            flake: folder.to_owned(),
            options: index(&OptionSource::System),
            home: (kind == Kind::Nixos).then(|| index(&OptionSource::HomeManager(alice.clone()))),
            packages: PackageIndex::default(),
            users: vec![alice],
            values: values(recipes),
        };

        base.packages = base.packages_of(recipes);
        base
    }

    pub const fn kind(&self) -> Kind {
        self.kind
    }

    pub fn world<'a>(&'a self, facts: Option<&'a Facts>) -> World<'a> {
        World {
            kind: self.kind,
            options: &self.options,
            home: self.users.first().zip(self.home.as_ref()),
            packages: &self.packages,
            users: &self.users,
            facts,
            values: Some(&self.values),
            secrets: &[],
            flake: Some("/etc/nixos"),
        }
    }

    /// Those of the recipes that the package set of the flake has.
    fn packages_of(&self, recipes: &[&Recipe]) -> PackageIndex {
        let wanted: Vec<PackageAttr> = recipes
            .iter()
            .flat_map(|recipe| &recipe.packages)
            .map(|package| package.attr.clone())
            .collect();

        let lookups: Vec<String> = wanted
            .iter()
            .map(|attr| format!("(s.pkgs ? {attr})"))
            .collect();

        let found = self
            .evaluate("--json", &format!("[ {} ]", lookups.join(" ")))
            .unwrap();

        let found: Vec<bool> = serde_json::from_str(&found).unwrap();

        PackageIndex::from_entries(
            wanted
                .into_iter()
                .zip(found)
                .filter_map(|(attr, is_there)| {
                    is_there.then(|| Package {
                        attr,
                        ..Package::default()
                    })
                })
                .collect(),
        )
    }

    /// `s` is the configuration.
    fn evaluate(&self, output: &str, expression: &str) -> Result<String, String> {
        let text = format!(
            "let s = (builtins.getFlake \"path:{}\").{}; in {expression}",
            self.flake.display(),
            self.installable
        );

        let run = Command::new("nix")
            .args(["--extra-experimental-features", "nix-command flakes"])
            .args(["eval", "--impure", output, "--expr", &text])
            .output()
            .unwrap();

        if run.status.success() {
            Ok(String::from_utf8(run.stdout).unwrap())
        } else {
            Err(String::from_utf8_lossy(&run.stderr).into_owned())
        }
    }
}

const fn place(kind: Kind) -> Place {
    match kind {
        Kind::Nixos => Place {
            fixture: "hmflake",
            output: "nixosConfigurations",
            modules: "nixosModules",
            host: "hmhost",
            system: SystemKind::NixOs,
        },
        Kind::Darwin => Place {
            fixture: "darwinflake",
            output: "darwinConfigurations",
            modules: "darwinModules",
            host: "darwinhost",
            system: SystemKind::Darwin,
        },
        Kind::Home => Place {
            fixture: "homeflake",
            output: "homeConfigurations",
            modules: "homeModules",
            host: "alice@alpha",
            system: SystemKind::Home,
        },
    }
}

/// A flake around the fixture, with the modules that the recipes ask the user to add.
fn write_flake(recipes: &[&Recipe], kind: Kind, folder: &Path) {
    let Place {
        fixture,
        output,
        modules: of_flake,
        host,
        system: _,
    } = place(kind);

    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(fixture);

    fs::create_dir_all(folder).unwrap();

    let copied = Command::new("cp")
        .arg("-r")
        .arg(source)
        .arg(folder.join("base"))
        .status()
        .unwrap();

    assert!(copied.success());

    let (mut inputs, mut modules) = (String::new(), String::new());

    for input in recipes.iter().flat_map(|recipe| &recipe.inputs) {
        writeln!(inputs, "inputs.{}.url = \"{}\";", input.id, input.flake).unwrap();
        writeln!(modules, "inputs.{}.{}.{}", input.id, of_flake, input.module).unwrap();
    }

    // It holds what the self-test edits, and one of the values is an option of a recipe.
    let flake = format!(
        "{{\ninputs.base.url = \"path:./base\";\n{inputs}outputs = inputs: {{\n{output}.\"{host}\" = inputs.base.{output}.\"{host}\".extendModules {{ modules = [ {modules} {{ disabledModules = [ \"${{inputs.base}}/values.nix\" ]; }} ]; }};\n}};\n}}\n"
    );

    fs::write(folder.join("flake.nix"), flake).unwrap();
}

/// What a recipe looks up. Every option that a setting depends on is on.
fn values(recipes: &[&Recipe]) -> BTreeMap<OptionName, Value> {
    let on = recipes
        .iter()
        .flat_map(|recipe| &recipe.settings)
        .filter_map(|setting| setting.on.as_deref())
        .map(|option| (option.into(), true.into()));

    [
        ("home.username".into(), "alice".into()),
        ("home.homeDirectory".into(), "/home/alice".into()),
    ]
    .into_iter()
    .chain(on)
    .collect()
}

/// Evaluates the whole configuration with the case, and so all its assertions.
pub fn drv_path(base: &Base, case: &Case, file: &Path) -> Result<(), String> {
    let root = match base.kind {
        Kind::Nixos | Kind::Darwin => "system.build.toplevel",
        Kind::Home => "home.activationPackage",
    };

    let unfree: Vec<String> = case
        .unfree
        .iter()
        .map(|attr| format!("lib.getName s.pkgs.{attr}"))
        .collect();

    let expression = format!(
        "let lib = s.pkgs.lib; names = map (name: lib.removeSuffix \"-unwrapped\" name) [ {} ]; in (s.extendModules {{ modules = [ {} {{ nixpkgs.config.allowUnfreePredicate = package: builtins.elem (lib.removeSuffix \"-unwrapped\" (lib.getName package)) names; }} {{ {} }} ]; }}).config.{root}.drvPath",
        unfree
            .iter()
            .map(|name| format!("({name})"))
            .collect::<Vec<_>>()
            .join(" "),
        file.display(),
        case.lines.join(" ")
    );

    base.evaluate("--raw", &expression).map(drop)
}
