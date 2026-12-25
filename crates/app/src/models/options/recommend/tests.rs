mod rules;

use std::collections::BTreeMap;
use std::sync::Arc;

use drakeflake_flake::{Target, UNDOCUMENTED};
use drakeflake_store::{OptionDecl, OptionIndex, ValueSnapshot};

use super::*;
use crate::hub::OptionsMsg;
use crate::hub::test_support::{hub_with, local_target, script_cases};

const LINUX: SystemKind = SystemKind::NixOs;
const MAC: SystemKind = SystemKind::Darwin;
const HOME: SystemKind = SystemKind::Home;

/// The declared options. `None` for one whose value is not known.
type Values = BTreeMap<&'static str, Option<Value>>;

struct System {
    kind: SystemKind,
    values: Values,
    broken_docs: Vec<String>,
}

impl System {
    fn set(mut self, name: &'static str, value: impl Into<Value>) -> Self {
        self.values.insert(name, Some(value.into()));
        self
    }

    fn off<const N: usize>(self, names: [&'static str; N]) -> Self {
        names
            .into_iter()
            .fold(self, |system, name| system.set(name, false))
    }

    fn unknown(mut self, name: &'static str) -> Self {
        self.values.insert(name, None);
        self
    }

    fn without(mut self, name: &str) -> Self {
        self.values.remove(name);
        self
    }

    fn broken(mut self, names: &[&str]) -> Self {
        self.broken_docs = names.iter().map(|name| (*name).to_owned()).collect();
        self
    }

    fn model(&self) -> OptionModel {
        let declared = self.values.keys().map(|name| OptionDecl {
            name: (*name).into(),
            type_name: if [PRIMARY_USER, NH_CLEAN_USER].contains(name) {
                "null or string".to_owned()
            } else {
                "boolean".to_owned()
            },
            ..OptionDecl::default()
        });

        let broken = self.broken_docs.iter().map(|name| OptionDecl {
            name: name.as_str().into(),
            description: UNDOCUMENTED.to_owned(),
            ..OptionDecl::default()
        });

        let snapshot: BTreeMap<_, _> = self
            .values
            .iter()
            .filter_map(|(name, value)| {
                Some((name, json!({ "v": value.as_ref()?, "u": ["/flake/a.nix"] })))
            })
            .collect();

        let mut model = OptionModel {
            hub: hub_with(Some(Target {
                kind: self.kind,
                ..local_target("/flake".as_ref())
            })),
            ..OptionModel::default()
        };

        model.handle(OptionsMsg::Index(Arc::new(OptionIndex::from_entries(
            declared.chain(broken).collect(),
        ))));
        model.handle(OptionsMsg::Snapshot(Arc::new(
            json!(snapshot)
                .to_string()
                .parse::<ValueSnapshot>()
                .unwrap(),
        )));
        model
    }

    fn shown(&self, cpu: &str, touched: &[&str]) -> Vec<Value> {
        let shown = self
            .model()
            .recommendations(cpu.to_owned(), 0, 0, json!(touched));

        shown.as_array().unwrap().clone()
    }

    fn keys(&self, cpu: &str, touched: &[&str]) -> Vec<String> {
        keys(&self.shown(cpu, touched))
    }
}

/// A setting to stage, one to look for, and a page to open.
pub fn every_form() -> Value {
    healthy(MAC)
        .off([COLLECT, NH_CLEAN])
        .set(PRIMARY_USER, "alice")
        .set(NH_CLEAN_USER, Value::Null)
        .broken(&["a.a"])
        .model()
        .recommendations(String::new(), 21, 31, json!([]))
}

/// Those of NixOS, whatever machine asks.
pub fn read_options() -> Value {
    json!(options_read(Place {
        kind: LINUX,
        cpu: "amd",
    }))
}

/// Nothing is recommended for it.
fn healthy(kind: SystemKind) -> System {
    let on = [MANUAL, NH, AUTO_OPTIMISE, OPTIMISE, COLLECT, NH_CLEAN];

    System {
        kind,
        values: on.map(|name| (name, Some(json!(true)))).into(),
        broken_docs: Vec::new(),
    }
}

fn keys(shown: &[Value]) -> Vec<String> {
    shown
        .iter()
        .map(|item| item["key"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn broken_docs_come_with_five_examples() {
    let names = ["a.a", "a.b", "a.c", "a.d", "a.e", "a.f"];
    let docs = healthy(LINUX).broken(&names).shown("", &[]);

    assert_eq!(
        json!(docs),
        json!([{
            "key": "fix-docs",
            "count": 6_i32,
            "search": "a.a",
            "examples": ["a.a", "a.b", "a.c", "a.d", "a.e"],
        }])
    );

    let manual = healthy(LINUX).broken(&["a.a"]).off([MANUAL]);
    let shown = manual.shown("", &[]);
    assert_eq!(keys(&shown), ["fix-docs", "manual"]);
    assert_eq!(shown[1]["count"], json!(1_i32));
    assert_eq!(shown[0]["examples"], json!(["a.a"]));
}

#[test]
fn many_generations_and_old_inputs_open_their_page() {
    let cases = [
        (LINUX, 20_i32, 30_i32, vec![]),
        (
            LINUX,
            21_i32,
            0_i32,
            vec![("generations", 21_i32, "cleanup")],
        ),
        (MAC, 21_i32, 0_i32, vec![("generations", 21_i32, "cleanup")]),
        (
            HOME,
            21_i32,
            0_i32,
            vec![("home-generations", 21_i32, "cleanup")],
        ),
        (LINUX, 0_i32, 31_i32, vec![("inputs", 31_i32, "inputs")]),
    ];

    for (kind, generations, days, expected) in cases {
        let expected: Vec<Value> = expected
            .into_iter()
            .map(|(key, count, section)| json!({ "key": key, "count": count, "section": section }))
            .collect();

        assert_eq!(
            healthy(kind)
                .model()
                .recommendations(String::new(), generations, days, json!([])),
            json!(expected),
            "{kind:?} {generations} {days}"
        );
    }
}

#[test]
fn the_cleaner_of_a_mac_gets_the_primary_user() {
    let mac = || {
        healthy(MAC)
            .off([COLLECT, NH_CLEAN])
            .set(PRIMARY_USER, "alice")
            .set(NH_CLEAN_USER, Value::Null)
    };

    let extra = json!({ "option": NH_CLEAN_USER, "type": "null or string", "input": "alice" });

    let cases = [
        ("known", mac(), &[][..], extra.clone()),
        ("value not known", mac().unknown(NH_CLEAN_USER), &[], extra),
        (
            "already set",
            mac().set(NH_CLEAN_USER, "bob"),
            &[],
            Value::Null,
        ),
        ("staged", mac(), &[NH_CLEAN_USER], Value::Null),
        (
            "no such option",
            mac().without(NH_CLEAN_USER),
            &[],
            Value::Null,
        ),
        (
            "no primary user",
            mac().without(PRIMARY_USER),
            &[],
            Value::Null,
        ),
        (
            "empty primary user",
            mac().set(PRIMARY_USER, ""),
            &[],
            Value::Null,
        ),
        (
            "not a Mac",
            System {
                kind: LINUX,
                ..mac()
            },
            &[],
            Value::Null,
        ),
    ];

    for (name, system, touched, expected) in cases {
        let shown = system.shown("", touched);
        assert_eq!(keys(&shown), ["clean"], "{name}");
        assert_eq!(shown[0]["also"], expected, "{name}");
    }
}

/// Home Manager has `nix.gc` and `programs.nh` of its own, and no option for the manual or the store.
#[test]
fn a_home_is_asked_for_its_own_cleaner() {
    let home = System {
        kind: HOME,
        values: Values::new(),
        broken_docs: Vec::new(),
    };

    assert_eq!(home.off([NH, NH_CLEAN, COLLECT]).keys("", &[]), ["nh"]);
}

#[test]
fn everything_at_once_keeps_its_order() {
    let system = healthy(LINUX)
        .off([
            MANUAL,
            NH,
            AUTO_OPTIMISE,
            FIRMWARE,
            ALL_FIRMWARE,
            AMD_MICROCODE,
        ])
        .broken(&["a.b"]);

    let shown = system
        .model()
        .recommendations("amd".to_owned(), 21, 31, json!([]));

    assert_eq!(
        keys(shown.as_array().unwrap()),
        [
            "fix-docs",
            "manual",
            "nh",
            "optimise",
            "firmware",
            "microcode",
            "generations",
            "inputs"
        ]
    );
}

#[test]
fn only_the_options_of_the_place_are_read() {
    let read = |kind, cpu: &str| {
        let system = System {
            kind,
            ..healthy(LINUX)
        };

        let names = system.model().recommendation_options(cpu.to_owned());
        let mut names: Vec<String> = serde_json::from_value(names).unwrap();
        names.sort_unstable();
        names
    };

    let sorted = |names: &[&str]| {
        let mut names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        names.sort_unstable();
        names
    };

    let everywhere = [NIX, MANUAL, NH, NH_CLEAN, COLLECT];

    assert_eq!(
        read(LINUX, ""),
        sorted(&[&everywhere[..], &[AUTO_OPTIMISE]].concat())
    );
    assert_eq!(
        read(MAC, ""),
        sorted(&[&everywhere[..], &[OPTIMISE, PRIMARY_USER, NH_CLEAN_USER]].concat())
    );
    assert_eq!(
        read(LINUX, "intel"),
        sorted(
            &[
                &everywhere[..],
                &[AUTO_OPTIMISE, FIRMWARE, ALL_FIRMWARE, INTEL_MICROCODE]
            ]
            .concat()
        )
    );
}

#[test]
fn every_recommendation_has_its_texts() {
    let keys: BTreeSet<&str> = RECOMMENDATIONS.iter().map(|it| it.key).collect();

    assert_eq!(
        script_cases(include_str!(
            "../../../../../../src/qml/pages/actions/recommendations.js"
        )),
        keys
    );
}
