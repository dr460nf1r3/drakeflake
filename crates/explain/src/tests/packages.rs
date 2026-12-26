use super::*;

#[test]
fn an_unfree_package_names_its_licence() {
    for name in ["unfree.cppnix", "unfree.lix"] {
        let Cause::Refused { package, refusal } = cause_of(name) else {
            panic!("{name}");
        };

        assert!(package.starts_with("vscode-"));
        assert_eq!(refusal, Refusal::Unfree("unfree".to_owned()));
    }
}

#[test]
fn an_insecure_package_lists_its_issues() {
    for name in ["insecure.cppnix", "insecure.lix"] {
        let Cause::Refused {
            package,
            refusal: Refusal::Insecure(issues),
        } = cause_of(name)
        else {
            panic!("{name}");
        };

        assert!(package.starts_with("hello-"));
        assert_ne!(issues, [""; 0]);
        assert!(
            issues.iter().all(|issue| issue.starts_with("CVE-")),
            "{issues:?}"
        );
    }
}

#[test]
fn a_broken_package_is_named_in_both_wordings() {
    let older = "error: Refusing to evaluate package 'hello-2.12.3' in /nix/store/x-source/package.nix:58 because it is marked as broken\n";

    for output in [
        recorded("broken.cppnix"),
        recorded("broken.lix"),
        older.to_owned(),
    ] {
        assert_eq!(
            explain(&output),
            Some(Cause::Broken {
                package: "hello-2.12.3".to_owned()
            })
        );
    }
}

#[test]
fn a_package_refused_for_another_reason_is_unknown() {
    assert_unknown(
        "error: Refusing to evaluate package 'a-1' in /x.nix:5 because it is not available on the requested hostPlatform:",
    );
}
