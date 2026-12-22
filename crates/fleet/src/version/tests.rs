use super::*;

fn version(output: &str) -> Version {
    Version::from_output(output).unwrap()
}

#[test]
fn reads_release_and_pre_release_output() {
    assert_eq!(version("Colmena 0.6.0\n").to_string(), "0.6.0");
    assert_eq!(version("Colmena 0.7.0-pre\n").to_string(), "0.7.0-pre");
    assert_eq!(version("colmena 1.2.3").to_string(), "1.2.3");
}

#[test]
fn minimum_is_supported_and_newer_ones_too() {
    for output in [
        "Colmena 0.6.0",
        "Colmena 0.6.1",
        "Colmena 0.7.0-pre",
        "Colmena 1.0.0",
    ] {
        assert!(version(output).is_supported(), "{output}");
    }
}

#[test]
fn older_and_pre_releases_of_the_minimum_are_not() {
    for output in [
        "Colmena 0.5.0-pre",
        "Colmena 0.5.9",
        "Colmena 0.4.0",
        "Colmena 0.6.0-pre",
    ] {
        assert!(!version(output).is_supported(), "{output}");
    }
}

#[test]
fn unreadable_output_names_its_first_line() {
    for output in [
        "",
        "Colmena",
        "Colmena x.y.z",
        "Colmena 0.6",
        "Colmena 0.6.0.1",
        "deploy-rs 1.0.0",
    ] {
        let Err(FleetError::UnknownVersion(found)) = Version::from_output(output) else {
            panic!("{output} parsed");
        };

        assert_eq!(found, first_line(output));
    }
}

#[test]
fn first_line_is_cut() {
    let long = format!("\n  {}\nsecond", "x".repeat(200));

    assert_eq!(first_line(&long), "x".repeat(80));
}
