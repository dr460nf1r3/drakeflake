use super::*;

#[test]
fn modes_per_run() {
    use drakeflake_flake::SystemKind;

    let nixos = Capabilities::of(SystemKind::NixOs, SystemKind::NixOs);
    assert_eq!(parse_mode("save", nixos.apply), Some(Mode::Save));
    assert_eq!(parse_mode("switch", nixos.review), Some(Mode::Switch));
    assert_eq!(parse_mode("build", nixos.review), None);
    assert_eq!(parse_mode("save", nixos.review), None);
    assert_eq!(parse_mode("save", nixos.rebuild), None);
    assert_eq!(parse_mode("boot", nixos.rebuild), Some(Mode::Boot));
    assert_eq!(parse_mode("nope", nixos.apply), None);

    let darwin = Capabilities::of(SystemKind::Darwin, SystemKind::Darwin);
    assert_eq!(parse_mode("test", darwin.apply), None);
    assert_eq!(parse_mode("boot", darwin.review), None);
    let elsewhere = Capabilities::of(SystemKind::Darwin, SystemKind::NixOs);
    assert_eq!(parse_mode("switch", elsewhere.apply), None);
    assert_eq!(parse_mode("save", elsewhere.apply), Some(Mode::Save));
}
