.pragma library

// Each address was opened and its modules read before it came into the list.
function flakes() {
    return [flake("agenix", "github:ryantm/agenix", qsTr("Secrets encrypted with age")), flake("disko", "github:nix-community/disko", qsTr("Partitions and file systems as options")), flake("home-manager", "github:nix-community/home-manager", qsTr("Programs and dotfiles of each user")), flake("impermanence", "github:nix-community/impermanence", qsTr("Keeps chosen files when the root is wiped at boot")), flake("lanzaboote", "github:nix-community/lanzaboote", qsTr("Secure Boot")), flake("nix-index-database", "github:nix-community/nix-index-database", qsTr("Finds the package of a command that is not installed")), flake("nixos-hardware", "github:NixOS/nixos-hardware", qsTr("Settings for laptops and boards")), flake("NixOS-WSL", "github:nix-community/NixOS-WSL", qsTr("NixOS in the Windows Subsystem for Linux")), flake("nur", "github:nix-community/NUR", qsTr("Packages of the community, not reviewed by nixpkgs")), flake("sops-nix", "github:Mic92/sops-nix", qsTr("Secrets encrypted with sops")), flake("stylix", "github:nix-community/stylix", qsTr("One color scheme and font for the whole system"))];
}

function flake(name, reference, hint) {
    return {
        label: name,
        value: reference,
        hint: hint
    };
}

// The modules a system of this kind can import, as `<output>:<name>`.
function modules(outputs, kind) {
    const system = {
        nixos: "nixosModules",
        darwin: "darwinModules"
    }[kind];

    if (!system && kind !== "home")
        return [];

    // Both names of the output usually hold the same modules.
    const home = outputs.some(output => output.kind === "homeModules") ? "homeModules" : "homeManagerModules";

    const found = [];

    for (const output of outputs.filter(each => each.kind === system || each.kind === home)) {
        for (const name of output.names)
            found.push({
                id: output.kind + ":" + name,
                name: name,
                home: kind !== "home" && output.kind === home
            });
    }

    return found;
}

// Shown only, since the app does not import them.
function others(outputs) {
    return outputs.filter(output => output.kind === "overlays" || output.kind.startsWith("packages."));
}

function refusal(plan) {
    const refusal = plan.refusal;

    switch (refusal.reason) {
    case "no-inputs":
        return qsTr("%1 imports the generated file, but its modules do not get the argument inputs.").arg(refusal.host);
    case "no-home-manager":
        return qsTr("%1 imports the generated file, but has no Home Manager as a system module.").arg(refusal.host);
    case "other-system":
        return qsTr("%1 imports the generated file, but the modules are for another system.").arg(refusal.host);
    default:
        return qsTr("%1 cannot be evaluated, so DrakeFlake does not know whether its modules get the argument inputs. See the Console for details.").arg(refusal.host);
    }
}

function specialArgs(kind) {
    return (kind === "home" ? "extraSpecialArgs" : "specialArgs") + " = { inherit inputs; };";
}
