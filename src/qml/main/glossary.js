.pragma library

// The only source of these texts. `scripts/glossary-docs.sh` writes them to the guide page.
// `darwin` and `home` replace the text for a target of that kind.
function find(name) {
    switch (name) {
    case "activation":
        return {
            title: qsTr("Activation"),
            text: qsTr("The step that makes a new system the running one. It updates the files in /etc, creates users and restarts services."),
            darwin: qsTr("The step that makes a new system the running one. It updates the files in /etc, applies the macOS settings and restarts services."),
            home: qsTr("The step that puts a new home into use. It links the files into your home folder and restarts your user services."),
            guide: "applying.md#what-happens-when-you-apply"
        };
    case "area":
        return {
            title: qsTr("Area"),
            text: qsTr("The first part of an option name, for example services in services.openssh.enable. DrakeFlake can write one generated file per area."),
            guide: "settings.md#generated-files"
        };
    case "binary-cache":
        return {
            title: qsTr("Binary cache"),
            text: qsTr("A server with finished builds. Nix downloads a package from there instead of building it, and a signature shows that the package was not changed."),
            guide: "binary-caches.md"
        };
    case "build":
        return {
            title: qsTr("Build"),
            text: qsTr("Nix makes a package or a whole system from its sources. The result goes into the Nix store. The running system stays as it is."),
            guide: "applying.md#applying"
        };
    case "closure":
        return {
            title: qsTr("Closure"),
            text: qsTr("A store path together with everything it needs to run. The closure of your system is all that has to be on the disk for it."),
            guide: "installed.md"
        };
    case "customised-package":
        return {
            title: qsTr("Customised package"),
            text: qsTr("A package that is built with other features, patches or flags than nixpkgs uses. No binary cache has it, so your machine builds it."),
            guide: "packages.md#customise-a-package"
        };
    case "cve":
        return {
            title: qsTr("CVE"),
            text: qsTr("The public number of a known security problem, for example CVE-2024-3094. A package can be listed with a CVE although your use of it is not affected."),
            guide: "vulnerabilities.md#read-the-result"
        };
    case "derivation":
        return {
            title: qsTr("Derivation"),
            text: qsTr("The exact instructions for one build: the sources, the tools and the steps. Nix writes them to a .drv file before it builds.")
        };
    case "entry":
        return {
            title: qsTr("Entry"),
            text: qsTr("An item that you name yourself inside of an option, for example a user in users.users or a site in services.nginx.virtualHosts."),
            guide: "options.md#named-entries"
        };
    case "evaluation":
        return {
            title: qsTr("Evaluation"),
            text: qsTr("Nix reads your flake and works out the value of each option and what has to be built. Your running system does not change in this step.")
        };
    case "exception":
        return {
            title: qsTr("Exception"),
            text: qsTr("Your permission for a package that nixpkgs refuses to build otherwise, because it is unfree or insecure."),
            guide: "packages.md#allow-unfree-insecure-and-broken-packages"
        };
    case "flake":
        return {
            title: qsTr("Flake"),
            text: qsTr("A folder with a file flake.nix. It says which sources your system is built from and what comes out of them."),
            guide: "introduction.md#what-it-changes"
        };
    case "follows":
        return {
            title: qsTr("Follows"),
            text: qsTr("Makes an input use one of your own inputs instead of a second copy. This saves downloads and disk space."),
            guide: "inputs.md#inputs-of-inputs"
        };
    case "garbage-collection":
        return {
            title: qsTr("Garbage collection"),
            text: qsTr("Deletes everything in the Nix store that nothing uses any more. What an existing generation needs stays, so old generations have to go first."),
            guide: "maintenance.md#cleanup"
        };
    case "generated-file":
        return {
            title: qsTr("Generated file"),
            text: qsTr("A .nix file that DrakeFlake writes and overwrites. The configuration of your host imports it once."),
            guide: "settings.md#generated-files"
        };
    case "generation":
        return {
            title: qsTr("Generation"),
            text: qsTr("One saved version of your system. Each rebuild with a change that stays after a restart makes a new one, and you can start an older one again."),
            darwin: qsTr("One saved version of your nix-darwin system. Each rebuild with a change makes a new one, and you can switch back to an older one."),
            home: qsTr("One saved version of your home. Each switch to a changed home makes a new one, and you can switch back to an older one."),
            guide: "maintenance.md#generations"
        };
    case "hive":
        return {
            title: qsTr("Hive"),
            text: qsTr("The part of a flake that describes several computers for the program colmena, so that they can be updated together."),
            guide: "fleet.md"
        };
    case "home-manager":
        return {
            title: qsTr("Home Manager"),
            text: qsTr("Sets up the programs and files of one user, in the way NixOS sets up the whole system."),
            guide: "home-manager.md"
        };
    case "host":
        return {
            title: qsTr("Host"),
            text: qsTr("The configuration of one computer in your flake. It has a name in nixosConfigurations."),
            darwin: qsTr("The configuration of one Mac in your flake. It has a name in darwinConfigurations."),
            home: qsTr("The configuration of one home in your flake. It has a name in homeConfigurations, for example alice@laptop."),
            guide: "setup.md#choose-the-host"
        };
    case "impact":
        return {
            title: qsTr("Impact"),
            text: qsTr("What the staged changes would do to the running system: other packages, restarted services and the disk space they take."),
            guide: "applying.md#check-the-impact"
        };
    case "impermanence":
        return {
            title: qsTr("Impermanence"),
            text: qsTr("The root file system is emptied at every boot. Only the files and folders that you list are kept."),
            guide: "impermanence.md"
        };
    case "input":
        return {
            title: qsTr("Input"),
            text: qsTr("A source that your flake uses, for example nixpkgs. Its exact version is written in the lock file."),
            guide: "inputs.md"
        };
    case "insecure":
        return {
            title: qsTr("Insecure"),
            text: qsTr("nixpkgs marks a package as insecure when it has known security problems that are not fixed in this version. It is only built after you allow it."),
            guide: "packages.md#insecure-packages"
        };
    case "lock-file":
        return {
            title: qsTr("Lock file"),
            text: qsTr("The file flake.lock. It holds the exact version of every input, so a rebuild gives the same result until you update."),
            guide: "inputs.md"
        };
    case "managed":
        return {
            title: qsTr("Managed"),
            text: qsTr("Set by DrakeFlake in its generated file. You can hand the setting back to your own files at any time."),
            guide: "applying.md#hand-a-setting-back-to-your-configuration"
        };
    case "module":
        return {
            title: qsTr("Module"),
            text: qsTr("A .nix file that adds options, gives them values or does both. Your configuration is made of many modules."),
            guide: "inputs.md#add-an-input"
        };
    case "nix-darwin":
        return {
            title: qsTr("nix-darwin"),
            text: qsTr("Sets up a Mac with Nix modules, in the way NixOS sets up a Linux system."),
            guide: "darwin.md"
        };
    case "nix-store":
        return {
            title: qsTr("Nix store"),
            text: qsTr("The folder /nix/store. Nix keeps all packages and systems there, and nothing in it is changed after it was built."),
            guide: "maintenance.md#cleanup"
        };
    case "nixpkgs":
        return {
            title: qsTr("nixpkgs"),
            text: qsTr("The collection of packages and NixOS modules that most flakes use as an input."),
            guide: "packages.md"
        };
    case "node":
        return {
            title: qsTr("Node"),
            text: qsTr("One computer of a hive. DrakeFlake reaches it over SSH."),
            guide: "fleet.md#the-node-list"
        };
    case "option":
        return {
            title: qsTr("Option"),
            text: qsTr("One setting with a name, for example services.openssh.enable. A module defines the option, and your configuration gives it a value."),
            guide: "options.md"
        };
    case "option-type":
        return {
            title: qsTr("Option type"),
            text: qsTr("Says which values an option takes, for example true or false, a number or a list of packages. Nix refuses a value of another type."),
            guide: "options.md#type-checks"
        };
    case "overlay":
        return {
            title: qsTr("Overlay"),
            text: qsTr("A change to nixpkgs that adds or replaces packages. Everything that uses a replaced package is built again with the new one."),
            guide: "packages.md#only-this-package-or-everywhere"
        };
    case "own-file":
        return {
            title: qsTr("Own file"),
            text: qsTr("A .nix file that you wrote yourself. DrakeFlake changes it only when you ask for it and shows the difference first."),
            guide: "options.md#change-a-setting-in-your-own-file"
        };
    case "pinned-package":
        return {
            title: qsTr("Pinned package"),
            text: qsTr("A package from a fixed version of another nixpkgs. An update of your inputs does not change it."),
            guide: "packages.md#take-a-package-from-another-channel"
        };
    case "priority":
        return {
            title: qsTr("Priority"),
            text: qsTr("Decides which value wins when several files set the same option. For lists and sets it also decides whether the values are added together."),
            guide: "options.md#priority"
        };
    case "recipient":
        return {
            title: qsTr("Recipient"),
            text: qsTr("A public key that a file with secrets is encrypted for. Whoever has the matching private key can read the file."),
            guide: "secrets.md#read-the-details"
        };
    case "save-only":
        return {
            title: qsTr("Save only"),
            text: qsTr("DrakeFlake writes the generated files and stops there. The running system does not change until the next rebuild."),
            guide: "applying.md#applying"
        };
    case "sops":
        return {
            title: qsTr("sops"),
            text: qsTr("A program that encrypts the values in a file, so that passwords and keys can be stored in your flake. DrakeFlake never decrypts such a file."),
            guide: "secrets.md"
        };
    case "specialisation":
        return {
            title: qsTr("Specialisation"),
            text: qsTr("A named variant of your NixOS system with extra settings, for example for gaming. You can switch to it without a rebuild."),
            guide: "options.md#specialisations"
        };
    case "staged":
        return {
            title: qsTr("Staged"),
            text: qsTr("Chosen in the app, but not written to a file yet."),
            guide: "applying.md#check-your-staged-changes"
        };
    case "standalone-home":
        return {
            title: qsTr("Standalone home"),
            text: qsTr("Home Manager without NixOS or nix-darwin. A switch changes only the programs and files of one user and needs no password."),
            guide: "home-manager.md#home-manager-on-its-own"
        };
    case "state-version":
        return {
            title: qsTr("State version"),
            text: qsTr("The release that a system or home was first installed with. Programs use it to keep the format of old data. It is not the version you run, so do not raise it for an update.")
        };
    case "store-path":
        return {
            title: qsTr("Store path"),
            text: qsTr("One file or folder in the Nix store. A code in its name depends on how it was built, so several versions can exist next to each other."),
            guide: "installed.md"
        };
    case "target":
        return {
            title: qsTr("Target"),
            text: qsTr("A flake, a host and an output file, saved under one name. All pages show the target that is loaded."),
            guide: "targets.md"
        };
    case "unfree":
        return {
            title: qsTr("Unfree"),
            text: qsTr("The licence of the package restricts its use, changes or copies. nixpkgs only builds it after you allow it."),
            guide: "packages.md#unfree-packages"
        };
    default:
        return null;
    }
}

function text(name, kind) {
    const term = find(name);
    return term[kind] ?? term.text;
}
