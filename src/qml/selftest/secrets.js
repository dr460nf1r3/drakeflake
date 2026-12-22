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
                    return;
                }

                const system = row(test, "secrets/system.yaml");
                test.check(page(test).found.rows.length === 2, "files: " + JSON.stringify(page(test).found.rows));
                test.check(system.missing === 1 && system.unused.join() === "old-token", "system.yaml: " + JSON.stringify(system));
                test.check(row(test, "secrets/alice.yaml").secrets[0].user === "alice", "the secret of alice is missing");
                page(test).openFile = system.file;
            },
            delay: 800
        },
        {
            name: "screenshot secrets",
            run: () => test.shot("09p-secrets")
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
        }
    ];
}
