{ lib, ... }:
{
  services.nextcloud.hostName = lib.mkIf true (
    # The self-test edits this.
    "one"
  );
}
