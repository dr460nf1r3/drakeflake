sys:
let
  declared =
    user: config:
    map (secret: {
      inherit user;
      inherit (secret)
        name
        key
        format
        path
        ;
      file = toString secret.sopsFile;
    }) (builtins.attrValues (config.sops.secrets or { }));
  users = sys.config.home-manager.users or { };
in
declared null sys.config
++ builtins.concatMap (user: declared user users.${user}) (builtins.attrNames users)
