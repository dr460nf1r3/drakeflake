use super::{Remark, plain_settings};

fn names(text: &str) -> Vec<String> {
    plain_settings(text)
        .unwrap()
        .into_iter()
        .map(|setting| setting.name.to_string())
        .collect()
}

#[test]
fn only_a_plain_value_under_no_condition_counts() {
    let text = "{ config, lib, pkgs, ... }:
let
  port = 80;
in
{
  config = lib.mkMerge [
    { a.default = lib.mkDefault 1; }
    (lib.mkIf config.x.enable { b.conditional = true; })
  ];
  c.own = lib.mkIf config.x.enable true;
  d.either = if config.x.enable then 1 else 2;
  e.other = config.x.port;
  f.bound = port;
  g.package = pkgs.git;
  h.list = [ \"a\" ] ++ lib.optionals config.x.enable [ \"b\" ];
  i.commented = [
    # keep
    1
  ];
  l.\"a.b\" = { };
}
";

    assert_eq!(names(text), ["a.default", "g.package", "l.\"a.b\""]);
}

#[test]
fn a_setting_in_two_places_of_a_file_is_left_out() {
    assert_eq!(names("{ imports = [ { a = 1; } ]; a = 2; b = 3; }"), ["b"]);
}

#[test]
fn a_comment_goes_with_its_line_only() {
    let text = "{
  a = 1; # why
  # about b
  b = 2;
  c = 3;
}
";

    let remarks: Vec<_> = plain_settings(text)
        .unwrap()
        .into_iter()
        .map(|setting| setting.remark)
        .collect();

    assert_eq!(remarks, [Some(Remark::Goes), Some(Remark::Stays), None]);
}

#[test]
fn a_file_with_a_syntax_error_is_refused() {
    plain_settings("{ a = ").unwrap_err();
}
