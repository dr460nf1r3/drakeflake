sys: {
  warnings = sys.config.warnings;
  failed = map (a: a.message) (builtins.filter (a: !a.assertion) sys.config.assertions);
}
