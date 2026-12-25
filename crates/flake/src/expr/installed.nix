sys:
let
  __NAME_OF__
  all = builtins.tryEval (map nameOf (sys.config.environment.systemPackages or sys.config.home.packages));
in if all.success then builtins.filter (n: n != null) all.value else [ ]
