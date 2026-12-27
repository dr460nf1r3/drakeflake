.pragma library

function page(test) {
    return test.app.pageStack.items[0];
}

function model(test) {
    return test.app.secretsModel;
}

function row(test, name) {
    return page(test).found.rows.find(row => row.name === name);
}

const password = "users.users.alice.hashedPasswordFile";

function state(test, option) {
    return test.app.changeModel.option_state(option);
}

function declare(test, name, owner) {
    return model(test).declare({
        file: row(test, "secrets/system.yaml").file,
        keys: ["old-token"],
        name: name,
        owner: owner
    });
}

function steps(test) {
    const isPlain = () => test.app.systemModel.home_users.length === 0;

    return [
        {
            name: "secrets page",
            run: () => test.app.showSection("secrets"),
            timeout: 120000,
            until: () => model(test).ready && !model(test).reading,
            then: () => {
                test.check(model(test).declared_error === "", "secrets: " + model(test).declared_error);

                if (isPlain()) {
                    test.check(test.findChild(page(test), "secretsPlaceholder").visible, "no word that there are no encrypted files");
                    test.check(test.findChild(page(test), "secretsUnsupported").visible, "no word that sops-nix is missing");
                    return;
                }

                const system = row(test, "secrets/system.yaml");
                test.check(page(test).found.rows.length === 2, "files: " + JSON.stringify(page(test).found.rows));
                test.check(system.missing === 1 && system.unused.join() === "old-token", "system.yaml: " + JSON.stringify(system));
                test.check(row(test, "secrets/alice.yaml").secrets[0].user === "alice", "the secret of alice is missing");
                page(test).openFile = system.file;
                test.check(system.secrets.some(secret => secret.access.endsWith("0400")), "no secret shows its mode: " + JSON.stringify(system.secrets));
            },
            delay: 800
        },
        {
            name: "screenshot secrets",
            run: () => test.shot("09p-secrets")
        },
        {
            name: "a host without sops-nix gets the way to add it",
            skip: () => !isPlain(),
            run: () => test.findChild(page(test), "secretsUnsupported").actions[0].trigger(),
            then: () => {
                const top = test.app.pageStack.items[test.app.pageStack.depth - 1];
                test.check(test.app.section === "inputs" && test.findChild(top, "flakeReference").text === "github:Mic92/sops-nix", "sops-nix is not filled in");
                test.shot("09p-secrets-add-sops");
            },
            delay: 800
        },
        {
            name: "back to the secrets",
            skip: () => !isPlain(),
            run: () => test.app.showSection("secrets"),
            delay: 800
        },
        {
            name: "edit two files with sops",
            skip: isPlain,
            run: () => {
                page(test).found.rows.forEach(row => page(test).pick(row.file, true));
                test.findChild(page(test), "secretList").forceLayout();
                page(test).actions[0].trigger();
            },
            delay: 1500
        },
        {
            name: "both files show the new key",
            skip: isPlain,
            run: () => model(test).refresh_files(),
            until: () => page(test).found.rows.every(row => row.keys.includes("extra")),
            then: () => test.check(model(test).error === "", "sops: " + model(test).error)
        },
        {
            name: "a new file outside the flake is refused",
            skip: isPlain,
            run: () => test.check(model(test).create("../up.yaml") !== "" && model(test).create("secrets/system.yaml") !== "", "a bad name was taken")
        },
        {
            name: "a new file",
            skip: isPlain,
            run: () => test.check(model(test).create("secrets/new.yaml") === "", "the new file was refused"),
            delay: 1500
        },
        {
            name: "the new file is listed",
            skip: isPlain,
            run: () => model(test).refresh_files(),
            until: () => row(test, "secrets/new.yaml") !== undefined,
            then: () => test.check(row(test, "secrets/new.yaml").keys.join() === "token", "new file: " + JSON.stringify(row(test, "secrets/new.yaml")))
        },
        {
            name: "a file outside git warns before it is used",
            skip: isPlain,
            run: () => {
                const file = row(test, "secrets/new.yaml");
                const dialog = page(test).declareDialog;
                dialog.show(file, ["token"]);
                test.check(test.findChild(dialog.contentItem, "declareUntracked").visible === file.untracked, "the warning does not fit " + JSON.stringify(file));
            },
            delay: 800
        },
        {
            name: "screenshot of the warning",
            skip: isPlain,
            run: () => test.shot("09r-declare-untracked")
        },
        {
            name: "the dialog for a new secret",
            skip: isPlain,
            run: () => page(test).declareDialog.show(row(test, "secrets/system.yaml"), ["old-token"]),
            delay: 800
        },
        {
            name: "screenshot declare a secret",
            skip: isPlain,
            run: () => test.shot("09r-declare-secret")
        },
        {
            name: "declare a secret",
            skip: isPlain,
            run: () => {
                page(test).declareDialog.close();
                test.check(declare(test, "old-token", "alice") === "", "the secret was refused");
            },
            until: () => state(test, "sops.secrets.old-token.owner") === "set",
            then: () => {
                const system = row(test, "secrets/system.yaml");
                test.check(!system.unused.includes("old-token"), "the key still counts as unused: " + JSON.stringify(system));
                const staged = system.secrets.find(secret => secret.name === "old-token" && secret.staged);
                test.check(staged !== undefined && staged.access === "alice 0400", "the staged secret: " + JSON.stringify(staged));
                test.shot("09r-secret-staged");
                test.check(declare(test, "old-token", "") !== "", "the same name was taken twice");
                test.check(declare(test, "../up", "") !== "", "a name outside of the folder was taken");
            }
        },
        {
            name: "a password reads the new secret",
            skip: isPlain,
            run: () => test.check(model(test).use_secret("old-token", password, "null or string") === "", "the password was refused"),
            until: () => state(test, password) === "set" && state(test, "sops.secrets.old-token.neededForUsers") === "set" && test.app.changeModel.checks_pending === 0,
            then: () => {
                test.check(state(test, "sops.secrets.old-token.owner") === "", "the owner is still staged");
                test.check(test.app.changeModel.check_status(password) !== "failed", "check: " + test.app.changeModel.check_message(password));
                test.check(model(test).remove("", "old-token") !== "", "a secret in use was removed");
                test.app.changeModel.unstage("option:" + password);
            }
        },
        {
            name: "the new secret is taken back",
            skip: isPlain,
            run: () => test.check(model(test).remove("", "old-token") === "", "the secret was not removed"),
            until: () => state(test, "sops.secrets.old-token.neededForUsers") === "",
            then: () => test.check(row(test, "secrets/system.yaml").unused.includes("old-token"), "the key is not listed as unused again")
        }
    ];
}
