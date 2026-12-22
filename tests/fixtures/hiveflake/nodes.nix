# Addresses are from 192.0.2.0/24 (TEST-NET-1), so nothing real is ever reached.
{
  alpha = {
    system = {
      networking.hostName = "alpha";
      disko.devices.disk.main.device = "/dev/vda";
    };
    deployment = {
      targetHost = "192.0.2.11";
      tags = [
        "web"
        "edge"
      ];
      keys."web.env".text = "";
    };
  };
  beta = {
    system.networking.hostName = "beta";
    deployment = {
      targetHost = "192.0.2.12";
      targetPort = 2222;
      targetUser = "deploy";
      tags = [ "db" ];
      buildOnTarget = true;
    };
  };
  # A node whose deployment options throw, as one with an unset value in a real hive does.
  delta = {
    system.environment.etc."drakeflake-fixture".text = throw "delta has no system yet";
    deployment.targetHost = throw "delta has no address yet";
  };
  gamma = {
    system = { };
    deployment = {
      targetHost = null;
      tags = [ "web" ];
      allowLocalDeployment = true;
    };
  };
}
