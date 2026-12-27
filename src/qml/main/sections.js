.pragma library

// The sidebar follows this order. The first group starts right below the name of the app, without a title.
function all() {
    return [
        {
            name: "overview",
            group: 0,
            title: qsTr("Overview"),
            icon: "go-home",
            tooltip: qsTr("This system, a search over everything and the main sections"),
            help: "overview.md",
            key: 1
        },
        {
            name: "changes",
            group: 0,
            title: qsTr("Changes"),
            icon: "document-edit",
            tooltip: "",
            help: "applying.md",
            term: "staged"
        },
        {
            name: "options",
            group: 0,
            title: qsTr("Options"),
            icon: "view-list-details",
            tooltip: "",
            help: "options.md",
            term: "option",
            key: 2,
            showsOptions: true
        },
        {
            name: "tree",
            group: 0,
            viewOf: "options",
            title: qsTr("Tree View"),
            icon: "view-list-tree",
            tooltip: qsTr("Browse every option as a tree, including defaults"),
            help: "options.md#browse-all-options-as-a-tree",
            term: "option",
            showsOptions: true
        },
        {
            name: "configured",
            group: 0,
            viewOf: "options",
            title: qsTr("Configured"),
            icon: "dialog-ok",
            tooltip: qsTr("Everything your host's configuration currently sets"),
            help: "options.md#see-everything-your-host-sets",
            term: "option",
            showsOptions: true
        },
        {
            name: "home",
            group: 0,
            title: qsTr("Home Manager"),
            icon: "user",
            tooltip: qsTr("Home Manager options of the users on this host"),
            help: "home-manager.md",
            term: "home-manager",
            wholeSystem: true,
            key: 3,
            showsOptions: true
        },
        {
            name: "hometree",
            group: 0,
            viewOf: "home",
            title: qsTr("Home Manager Tree"),
            icon: "view-list-tree",
            tooltip: "",
            help: "home-manager.md",
            term: "home-manager",
            wholeSystem: true,
            showsOptions: true
        },
        {
            name: "packages",
            group: 0,
            title: qsTr("Packages"),
            icon: "package",
            tooltip: "",
            help: "packages.md",
            key: 4,
            term: "nixpkgs"
        },
        {
            name: "recipes",
            group: 0,
            title: qsTr("Recipes"),
            icon: "view-pim-tasks",
            tooltip: qsTr("Answer a few questions about a goal and get the settings for it"),
            help: "recipes.md"
        },
        {
            name: "functions",
            group: 0,
            title: qsTr("Functions"),
            icon: "code-function",
            tooltip: qsTr("Nix functions of lib, builtins and pkgs with their documentation, searched offline"),
            help: "functions.md",
            key: 5
        },
        {
            name: "generations",
            group: 0,
            title: qsTr("Generations"),
            icon: "view-history",
            tooltip: qsTr("Earlier versions of your system: compare, test or go back"),
            help: "maintenance.md#generations",
            term: "generation",
            key: 6,
            needsGenerations: true
        },
        {
            name: "actions",
            group: 1,
            title: qsTr("Actions"),
            icon: "run-build",
            tooltip: qsTr("One-off tasks: create images of this system"),
            help: "maintenance.md#actions",
            key: 7
        },
        {
            name: "cleanup",
            group: 1,
            title: qsTr("Cleanup"),
            icon: "edit-clear-all",
            tooltip: qsTr("Free disk space: old generations and unused packages"),
            help: "maintenance.md#cleanup",
            term: "garbage-collection",
            key: 8
        },
        {
            name: "services",
            group: 1,
            title: qsTr("Services"),
            icon: "view-process-system",
            tooltip: qsTr("What systemd runs: failed units, their logs and the settings behind them"),
            help: "services.md",
            linuxOnly: true
        },
        {
            name: "installed",
            group: 1,
            title: qsTr("Installed"),
            icon: "drive-harddisk",
            tooltip: qsTr("What the running system consists of and what brings it in"),
            help: "installed.md",
            term: "closure"
        },
        {
            name: "vulnerabilities",
            group: 1,
            title: qsTr("Vulnerabilities"),
            icon: "tools-report-bug",
            tooltip: qsTr("Packages of the running system with known vulnerabilities (CVEs)"),
            help: "vulnerabilities.md",
            term: "cve"
        },
        {
            name: "inputs",
            group: 1,
            title: qsTr("Inputs"),
            icon: "download",
            tooltip: qsTr("Flake inputs from flake.lock: sources, revisions and updates"),
            help: "inputs.md",
            term: "input",
            key: 9
        },
        {
            name: "caches",
            group: 1,
            viewOf: "inputs",
            wholeSystem: true,
            title: qsTr("Binary Caches"),
            icon: "internet-services",
            tooltip: qsTr("Where Nix gets packages it does not build"),
            help: "binary-caches.md",
            term: "binary-cache"
        },
        {
            name: "upgrade",
            group: 1,
            title: qsTr("Upgrade Assistant"),
            icon: "arrow-up-double",
            tooltip: qsTr("Options in your configuration that were renamed or removed"),
            help: "upgrade.md"
        },
        {
            name: "checkup",
            group: 1,
            title: qsTr("Check-Up"),
            icon: "view-calendar-tasks",
            tooltip: qsTr("Unused inputs, second copies, dead code and improvements in your flake"),
            help: "checkup.md"
        },
        {
            name: "pulls",
            group: 1,
            title: qsTr("Pull Requests"),
            icon: "vcs-merge-request",
            tooltip: qsTr("Follow a change from the pull request to your system"),
            help: "pull-requests.md"
        },
        {
            name: "devshells",
            group: 1,
            title: qsTr("Dev Shells"),
            icon: "code-context",
            tooltip: qsTr("Tools for a project that are not installed on the system"),
            help: "dev-shells.md"
        },
        {
            name: "fleet",
            group: 1,
            title: qsTr("Fleet"),
            icon: "network-connect",
            tooltip: qsTr("The nodes of this flake's colmena hive"),
            help: "fleet.md",
            term: "hive",
            needsHive: true
        },
        {
            name: "secrets",
            group: 1,
            title: qsTr("Secrets"),
            icon: "lock",
            tooltip: qsTr("Files encrypted with sops and what uses them"),
            help: "secrets.md",
            term: "sops"
        },
        {
            name: "impermanence",
            group: 1,
            title: qsTr("Impermanence"),
            icon: "window-pin",
            tooltip: qsTr("What survives a reboot and what is removed"),
            help: "impermanence.md",
            term: "impermanence",
            wholeSystem: true,
            linuxOnly: true
        },
        {
            name: "history",
            group: 1,
            title: qsTr("History"),
            icon: "document-revert",
            tooltip: qsTr("Earlier saved settings: see the differences, restore one"),
            help: "applying.md#history-and-restoring"
        },
        {
            name: "log",
            group: 2,
            title: qsTr("Console"),
            icon: "dialog-scripts",
            tooltip: "",
            help: "applying.md#the-console"
        },
        {
            name: "settings",
            group: 2,
            title: qsTr("Settings"),
            icon: "configure",
            tooltip: "",
            help: "settings.md"
        },
        {
            name: "docs",
            group: 2,
            title: qsTr("Documentation"),
            icon: "documentation",
            tooltip: qsTr("How to use each page"),
            help: ""
        },
        {
            name: "about",
            group: 2,
            title: qsTr("About"),
            icon: "help-hint",
            tooltip: "",
            help: "introduction.md"
        }
    ];
}

function groups() {
    return ["", qsTr("Maintain"), qsTr("App")];
}

function find(name) {
    return all().find(section => section.name === name) || null;
}

function title(name) {
    const section = find(name);
    return section ? section.title : "";
}

function term(name) {
    return find(name)?.term ?? "";
}

function helpTopic(name) {
    const section = find(name);
    return section ? section.help : "";
}

// A target that is only a home has no users of its own and no root file system.
function offered(name, macos, wholeSystem) {
    const section = find(name);
    if (section === null)
        return true;
    return (section.linuxOnly !== true || !macos) && (section.wholeSystem !== true || wholeSystem !== false);
}

// The entries of the sidebar on this system, `on` says what it has.
function sidebar(on) {
    return all().filter(entry => entry.viewOf === undefined && offered(entry.name, on.macos, on.wholeSystem) && (entry.needsGenerations !== true || on.generations) && (entry.needsHive !== true || on.hive));
}

// The entry that is highlighted for a page without its own.
function sidebarEntry(name) {
    const section = find(name);
    return section !== null && section.viewOf !== undefined ? section.viewOf : name;
}

function showsOptions(name) {
    const section = find(name);
    return section !== null && section.showsOptions === true;
}

// Qt maps Ctrl to the Command key on macOS.
function shortcut(name) {
    const section = find(name);
    return section && section.key ? "Ctrl+" + section.key : "";
}
