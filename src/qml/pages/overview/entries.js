.pragma library

function pages() {
    return [page("options", qsTr("Options"), qsTr("Search and change NixOS options"), qsTr("nixos settings configuration")), page("home", qsTr("Home Manager"), qsTr("Settings of the users on this host"), qsTr("user home dotfiles")), page("packages", qsTr("Packages"), qsTr("Add, remove or try packages"), qsTr("software programs apps install")), page("recipes", qsTr("Recipes"), qsTr("Get the settings for a goal"), qsTr("guide goal how to wizard")), page("functions", qsTr("Functions"), qsTr("Nix functions of lib, builtins and pkgs, with documentation"), qsTr("noogle lib builtins function documentation type")), page("generations", qsTr("Generations"), qsTr("Go back to an earlier system"), qsTr("rollback boot previous")), page("actions", qsTr("Actions"), qsTr("Rebuild, create images, start in a VM"), qsTr("image iso vm qemu")), page("cleanup", qsTr("Cleanup"), qsTr("Free disk space"), qsTr("garbage collect gc disk space delete")), page("services", qsTr("Services"), qsTr("See what runs, what failed and why"), qsTr("systemd systemctl journalctl unit daemon timer log restart")), page("installed", qsTr("Installed"), qsTr("What the running system consists of"), qsTr("size closure why depends big large store path")), page("vulnerabilities", qsTr("Vulnerabilities"), qsTr("Packages with known security problems"), qsTr("cve vulnix security scan nvd")), page("inputs", qsTr("Inputs"), qsTr("Check and update flake.lock"), qsTr("flake lock update upgrade")), page("upgrade", qsTr("Upgrade Assistant"), qsTr("Find renamed, removed and new options"), qsTr("deprecated obsolete release migrate warnings")), page("checkup", qsTr("Check-Up"), qsTr("Find leftovers in the files of your flake"), qsTr("lint deadnix statix unused inputs follows dead code")), page("pulls", qsTr("Pull Requests"), qsTr("See when a change reaches your system"), qsTr("pr github nixpkgs channel track merge")), page("devshells", qsTr("Dev Shells"), qsTr("Open or start the shell of a project"), qsTr("nix develop direnv devshell mkshell project toolchain")), page("secrets", qsTr("Secrets"), qsTr("Edit files encrypted with sops"), qsTr("sops-nix age encrypted password token key")), page("impermanence", qsTr("Impermanence"), qsTr("What survives a reboot and what is removed"), qsTr("persistence persist tmpfs btrfs rollback ephemeral wipe")), page("changes", qsTr("Changes"), qsTr("Review and apply staged changes"), qsTr("staged apply save")), page("configured", qsTr("Configured"), qsTr("Everything set in your flake"), qsTr("set values defined")), page("history", qsTr("History"), qsTr("Earlier applies and their files"), qsTr("backup restore undo")), page("log", qsTr("Console"), qsTr("Output of the programs the app runs"), qsTr("log output terminal")), page("settings", qsTr("Settings"), qsTr("Flake, host, layout, tray and logging"), qsTr("preferences configure")), page("docs", qsTr("Documentation"), qsTr("The handbook: how to use each page"), qsTr("help manual handbook guide")), page("about", qsTr("About"), qsTr("Version, license and links"), qsTr("version license help")), page("caches", qsTr("Binary Caches"), qsTr("Where Nix gets packages it does not build"), qsTr("substituters cachix trusted public keys nix-community"))];
}

function actions() {
    return [entry(qsTr("Rebuild and Switch"), qsTr("Build the system and switch to it now"), qsTr("nixos-rebuild nh switch apply"), {
            kind: "rebuild",
            mode: "switch"
        }), entry(qsTr("Rebuild for the Next Boot"), qsTr("Build the system and use it from the next start"), qsTr("nixos-rebuild boot"), {
            kind: "rebuild",
            mode: "boot"
        }), entry(qsTr("Rebuild Until the Next Reboot"), qsTr("Switch to it now without making it the default"), qsTr("nixos-rebuild test try"), {
            kind: "rebuild",
            mode: "test"
        }), entry(qsTr("Rebuild with a Safety Timer"), qsTr("Switch to it now and go back unless you confirm within two minutes"), qsTr("nixos-rebuild rollback confirm network lock out"), {
            kind: "rebuild",
            mode: "guard"
        }), entry(qsTr("Build Only"), qsTr("Build the system without switching to it"), qsTr("nixos-rebuild build check"), {
            kind: "rebuild",
            mode: "build"
        }), entry(qsTr("Try in a VM"), qsTr("Build the system and start it in QEMU with an empty disk"), qsTr("nixos-rebuild build-vm qemu virtual machine test"), {
            kind: "rebuild",
            mode: "vm"
        }), entry(qsTr("Update All Inputs"), qsTr("Lock every flake input to its newest version"), qsTr("flake update upgrade lock"), {
            kind: "update-inputs"
        }), entry(qsTr("Check Inputs for Updates"), qsTr("Ask upstream for newer versions"), qsTr("flake lock outdated"), section("inputs")), entry(qsTr("Clean Up Old Generations"), qsTr("Delete old systems and free disk space"), qsTr("garbage collect gc"), section("cleanup")), entry(qsTr("Create an Image"), qsTr("ISO, VM or cloud image of a host"), qsTr("iso qcow vm image"), nixosActions()), entry(qsTr("Start Another Host in a VM"), qsTr("Try a host in QEMU"), qsTr("qemu virtual machine test"), nixosActions()), entry(qsTr("Apply Known Fixes for My Laptop Model"), qsTr("Find Modules under Your Hardware on the Actions page"), qsTr("nixos-hardware computer thinkpad framework dell asus module quirks"), nixosActions()), entry(qsTr("Review and Apply Changes"), qsTr("Staged changes, preview and apply"), qsTr("staged save apply"), section("changes")), entry(qsTr("Setup Assistant"), qsTr("Choose the flake, host and output file again"), qsTr("wizard first start import"), {
            kind: "setup"
        }), entry(qsTr("Take the Tour"), qsTr("Change one setting, step by step"), qsTr("tutorial introduction learn first start help"), {
            kind: "tour"
        })];
}

function settings() {
    return [entry(qsTr("System Flake"), qsTr("Settings › System"), qsTr("flake folder path"), settingsTab("system")), entry(qsTr("Host"), qsTr("Settings › System"), qsTr("hostname machine"), settingsTab("system")), entry(qsTr("Output File"), qsTr("Settings › System"), qsTr("generated file drakeflake.nix"), settingsTab("system")), entry(qsTr("Refresh"), qsTr("Settings › System"), qsTr("refresh"), settingsTab("system")), entry(qsTr("Rebuild Caches"), qsTr("Settings › System"), qsTr("cache index"), settingsTab("system")), entry(qsTr("File Layout"), qsTr("Settings › System"), qsTr("split files parts rules"), settingsTab("system")), entry(qsTr("Tray Icon"), qsTr("Settings › Notifications"), qsTr("notification autostart login"), settingsTab("notifications")), entry(qsTr("Highlighting Theme"), qsTr("Settings › App"), qsTr("colours colors dark light"), settingsTab("app")), entry(qsTr("Explain Terms"), qsTr("Settings › App"), qsTr("glossary meaning words question mark help"), settingsTab("app")), entry(qsTr("Log Detail"), qsTr("Settings › App"), qsTr("debug log level"), settingsTab("app"))];
}

function settingsTab(tab) {
    return {
        kind: "settings",
        tab: tab
    };
}

function nixosActions() {
    return Object.assign(section("actions"), {
        images: true
    });
}

function section(name) {
    return {
        kind: "section",
        section: name
    };
}

function page(name, title, subtitle, keywords) {
    return entry(title, subtitle, keywords, section(name));
}

function entry(title, subtitle, keywords, open) {
    return {
        title: title,
        subtitle: subtitle,
        keywords: keywords,
        open: open
    };
}
