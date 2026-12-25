sys:
let
  accounts = sys.config.users.users or { };
  homes = if sys.options ? home-manager && sys.options.home-manager ? users then sys.config.home-manager.users or { } else { };
  __NAME_OF__
  names = list:
    let r = builtins.tryEval (builtins.filter (n: n != null) (map nameOf list));
    in if r.success then r.value else [ ];
  # nix-darwin has no isNormalUser, and its system accounts start with an underscore.
  person = name: account:
    account.isNormalUser or (!(account.isHidden or false) && name != "root" && builtins.substring 0 1 name != "_");
  own = builtins.filter
    (name: !(homes ? ${name}) && accounts.${name} ? packages && person name accounts.${name})
    (builtins.attrNames accounts);
in
map (name: {
  inherit name;
  home = true;
  packages = names (homes.${name}.home.packages ++ (accounts.${name}.packages or [ ]));
}) (builtins.attrNames homes)
++ map (name: {
  inherit name;
  home = false;
  packages = names accounts.${name}.packages;
}) own
