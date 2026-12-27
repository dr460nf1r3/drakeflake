sys:
let
  inherit (builtins)
    attrNames
    attrValues
    concatMap
    filter
    tryEval
    ;

  # The configuration of a home on its own has no users, groups or services.
  cfg = sys.config;
  hmUsers = cfg.home-manager.users or { };
  users = cfg.users.users or { };

  # An option without a default throws when nobody sets it.
  shown =
    value:
    let
      read = tryEval (toString value);
    in
    if read.success then read.value else "";

  declared =
    user: config:
    map (secret: {
      inherit user;
      inherit (secret)
        name
        key
        format
        path
        mode
        ;
      file = toString secret.sopsFile;
      owner = toString (secret.owner or "");
      group = toString (secret.group or "");
    }) (attrValues (config.sops.secrets or { }));

  scope =
    user: config:
    if config ? sops.secrets then
      [
        {
          inherit user;
          file = shown (config.sops.defaultSopsFile or "");
          format = config.sops.defaultSopsFormat or "yaml";
          key = config.sops.defaultSopsKey or null;
        }
      ]
    else
      [ ];

  perUser = read: concatMap (user: read user hmUsers.${user}) (attrNames hmUsers);
in
{
  secrets = declared null cfg ++ perUser declared;
  scopes = scope null cfg ++ perUser scope;
  users = attrNames users;
  logins = filter (user: user == "root" || users.${user}.isNormalUser or false) (attrNames users);
  groups = attrNames (cfg.users.groups or { });
  services = attrNames (cfg.systemd.services or { });
  agenix = cfg ? age.secrets;
}
