.pragma library
.import "../main/kinds.js" as Kinds
.import "../pages/setup/steps.js" as Steps

const probe = "programs.git.enable";

// Both homes come from the fixture, and scripts/selftest.sh runs the app as alice in a home of its own.
function steps(test) {
    const system = () => test.app.systemModel;
    const settled = () => system().target_ready || system().target_error.length > 0;
    const ended = () => !system().running && system().last_result !== "";
    const secrets = () => test.app.secretsModel;
    const secretsPage = () => test.app.pageStack.items[0];
    const declareSecret = (row, owner) => secrets().declare({
            file: row.file,
            keys: ["mail"],
            name: "mail",
            path: "%r/mail",
            owner: owner
        });
    const conflicts = () => test.findChild(test.app.sectionPages.log.header, "homeConflicts");

    return [
        {
            name: "standalone home target",
            timeout: 600000,
            until: settled,
            then: () => {
                test.flake = system().flake;
                test.check(system().target_error === "", "target error: " + system().target_error);
                test.check(system().host === "alice@alpha" && system().kind === "home", "loaded " + system().host + " of kind " + system().kind);

                const homes = system().hosts.filter(host => host.kind === "home").map(host => host.name).sort();
                test.check(homes.join(",") === "alice@alpha,alice@gamma,bob@beta.example", "homes listed: " + homes.join(", "));
            }
        },
        {
            name: "standalone: only the pages of a home",
            run: () => {
                const shown = name => test.app.globalDrawer.leaf(name).visible;
                test.check(!shown("home") && !shown("impermanence"), "a page of a whole system is offered");
                test.check(shown("options") && shown("generations"), "a page of the home is missing");

                const can = system().capabilities;
                test.check(can.apply.join(",") === "save,build,switch", "apply modes " + can.apply.join(","));
                test.check(can.generation_modes.join(",") === "switch", "generation modes " + can.generation_modes.join(","));
                test.check(!can.images && !can.specialisations, "images or specialisations offered for a home");
                test.check(!test.app.changeModel.host_scope_allowed(probe), "a home offers the scope of one host");
                test.check(system().rebuild("boot") !== "" && !system().running, "a rebuild for the next boot was accepted");
            }
        },
        {
            name: "standalone options",
            run: () => test.app.showOption(probe),
            timeout: 1800000,
            until: () => test.valueSettled(probe),
            then: () => test.check(test.details(probe).valueDisplay === "true", probe + " is " + test.details(probe).valueDisplay),
            delay: 500
        },
        {
            name: "screenshot standalone option",
            run: () => test.shot("standalone-option"),
            delay: 500
        },
        {
            name: "standalone secrets",
            run: () => test.app.showSection("secrets"),
            timeout: 600000,
            until: () => secrets().ready && !secrets().reading && secretsPage().found.rows.length > 0,
            then: () => {
                const row = secretsPage().found.rows[0];
                test.check(secrets().declared_error === "", "secrets: " + secrets().declared_error);
                test.check(row.name === "secrets/alice.yaml" && row.unused.join() === "mail", "the file of alice: " + JSON.stringify(row));
                test.check(!secrets().takes("services.x.passwordFile"), "an option of a home takes a secret");
                test.check(declareSecret(row, "alice") !== "", "a secret of a home got an owner");
                secretsPage().declareDialog.show(row, ["mail"]);
            },
            delay: 800
        },
        {
            name: "screenshot standalone declare a secret",
            run: () => test.shot("standalone-declare-secret"),
            delay: 500
        },
        {
            name: "standalone: declare a secret",
            run: () => {
                secretsPage().declareDialog.close();
                test.check(declareSecret(secretsPage().found.rows[0], "") === "", "the secret was refused");
            },
            until: () => secretsPage().found.rows[0].secrets.some(secret => secret.name === "mail" && secret.staged),
            then: () => {
                test.check(test.app.changeModel.preview().includes("sops.secrets.mail"), "the secret has another option: " + test.app.changeModel.preview());
                test.check(secrets().remove("", "mail") === "", "the secret was not removed");
            }
        },
        {
            name: "standalone: the secret is taken back",
            until: () => secretsPage().found.rows[0].secrets.length === 0 && test.app.changeModel.count === 0
        },
        {
            name: "standalone overview",
            run: () => test.app.showSection("overview"),
            delay: 800,
            then: () => test.shot("standalone-overview")
        },
        {
            name: "standalone save",
            run: () => {
                const changes = test.app.changeModel;
                test.check(changes.stage_option(probe, test.details(probe).type, "false") === "", "stage failed");
                test.check(changes.stage_package("cowsay", true) === "", "package stage failed");
                test.check(changes.preview().includes("home.packages") && !changes.preview().includes("environment.systemPackages"), "packages of a home go to: " + changes.preview());
                test.app.startApply("save");
            },
            timeout: 1800000,
            until: ended,
            then: () => {
                test.check(system().last_result === Kinds.outcomeOk, "save failed");
                test.checkCommitted();
            }
        },
        {
            name: "standalone changes",
            run: () => test.app.showSection("changes"),
            delay: 800,
            then: () => test.shot("standalone-changes")
        },
        {
            name: "standalone generations",
            run: () => test.app.showSection("generations"),
            timeout: 30000,
            until: () => test.app.generationsModel.generations.length > 0,
            then: () => {
                const found = test.app.generationsModel.generations;
                test.check(found.length === 2 && found[0].id === 2 && found[0].running, "generations of the home: " + JSON.stringify(found));
            },
            delay: 800
        },
        {
            name: "screenshot standalone generations",
            run: () => test.shot("standalone-generations"),
            delay: 500
        },
        {
            name: "standalone: a file in the way stops the switch",
            run: () => test.app.sectionPages.generations.switchSheet.chosen(1, "switch"),
            timeout: 60000,
            until: () => ended() && conflicts() !== null && conflicts().visible,
            then: () => {
                test.check(system().last_result !== Kinds.outcomeOk, "the refused switch ended as " + system().last_result);
                test.check(conflicts().text.includes(".bashrc"), "the message names no file: " + conflicts().text);
                test.check(conflicts().actions[0].visible, "no retry with backups");
            },
            delay: 800
        },
        {
            name: "screenshot standalone conflict",
            run: () => test.shot("standalone-conflict"),
            delay: 500
        },
        {
            name: "standalone: try again with backups",
            run: () => conflicts().actions[0].trigger(),
            timeout: 60000,
            until: () => ended() && !conflicts().visible,
            then: () => {
                test.check(system().last_result === Kinds.outcomeOk, "the switch with backups ended as " + system().last_result);
                test.check(test.app.consoleModel.log_text().includes("HOME_MANAGER_BACKUP_EXT=backup"), "the console does not show that backups were asked for");
                test.app.generationsModel.load_generations();
            }
        },
        {
            name: "standalone: the older generation is in use",
            timeout: 30000,
            until: () => test.app.generationsModel.generations.some(generation => generation.id === 1 && generation.running)
        },
        {
            name: "standalone cleanup",
            run: () => test.app.showSection("cleanup"),
            timeout: 60000,
            until: () => !test.app.generationsModel.cleanup_loading && test.app.generationsModel.cleanup_info.total !== undefined,
            then: () => {
                const count = test.findChild(test.app.sectionPages.cleanup.flickable, "cleanupGenerations");
                test.check(count.text === "2 generations of your home", "cleanup counts " + count.text);
            },
            delay: 800
        },
        {
            name: "screenshot standalone cleanup",
            run: () => test.shot("standalone-cleanup"),
            delay: 500
        },
        {
            name: "standalone recommendations",
            run: () => test.app.showSection("actions"),
            timeout: 600000,
            until: () => !!test.app.pageStack.items[0].recommendations?.some(item => item.key === "nh"),
            then: () => {
                const keys = test.app.pageStack.items[0].recommendations.map(item => item.key);
                test.check(!keys.some(key => ["manual", "optimise", "optimise-schedule", "firmware", "microcode"].includes(key)), "a system setting is recommended for a home: " + keys.join(", "));
            },
            delay: 800
        },
        {
            name: "screenshot standalone recommendations",
            run: () => test.shot("standalone-actions"),
            delay: 500
        },
        {
            name: "standalone setup",
            run: () => {
                test.app.setupOpen = true;
                test.app.setupModel.check_import();
            },
            timeout: 600000,
            until: () => ![Kinds.importChecking, Kinds.importIdle].includes(test.app.setupModel.import_status) && test.app.setupItem !== null,
            then: () => {
                test.check(test.app.setupModel.import_status === Kinds.importImported, "import check: " + test.app.setupModel.import_status + " " + test.app.setupModel.import_error);
                test.app.setupItem.step = Steps.importing;
                test.check(test.findChild(test.app.setupItem, "importHint").text.includes("homeManagerConfiguration"), "the import text is the one of a system");
            },
            delay: 800
        },
        {
            name: "screenshot standalone setup",
            run: () => test.shot("standalone-setup"),
            delay: 500
        },
        {
            name: "standalone: the home of someone else",
            run: () => {
                test.app.setupOpen = false;
                test.check(system().retarget(test.flake, "bob@beta.example", "", "home") === "", "the home of bob was refused");
            },
            timeout: 600000,
            until: () => system().host === "bob@beta.example" && settled(),
            then: () => {
                const can = system().capabilities;
                test.check(can.apply.join(",") === "save" && !can.native && !can.generations, "the home of bob offers " + can.apply.join(","));
                test.app.showSection("changes");
            },
            delay: 800
        },
        {
            name: "screenshot standalone other home",
            run: () => test.shot("standalone-other-home"),
            delay: 500
        }
    ];
}
