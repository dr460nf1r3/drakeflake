.pragma library
.import "../main/kinds.js" as Kinds

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function press(test, name) {
    top(test).actions.find(action => action.objectName === name).trigger();
}

function steps(test) {
    const model = () => test.app.inputsModel;
    const page = () => test.app.pageStack.items[0];
    const skip = () => !test.isPlain;
    const has = name => model().inputs.some(input => input.name === name);

    return [
        {
            name: "inputs page before an input is added",
            skip: skip,
            run: () => test.app.showSection("inputs"),
            timeout: 120000,
            until: () => has("nixpkgs") && !model().checking,
            delay: 300
        },
        {
            name: "a flake that is no flake is refused",
            skip: skip,
            run: () => {
                press(test, "addInputAction");
                test.findChild(top(test), "flakeReference").text = "--impure";
                test.findChild(top(test), "readFlake").clicked();
            },
            then: () => test.check(test.findChild(top(test), "readError").visible, "an option was accepted as a flake"),
            delay: 300
        },
        {
            name: "a flake with a local folder as input is refused",
            skip: skip,
            run: () => {
                test.findChild(top(test), "flakeReference").text = "github:example/local-input";
                test.findChild(top(test), "readFlake").clicked();
            },
            timeout: 60000,
            until: () => !model().adding.running && model().adding.error !== "",
            then: () => {
                test.check(model().adding.offer === null, "a flake that reads local files was evaluated");
                test.check(model().adding.error.includes("/home/somebody"), "the folder is not named: " + model().adding.error);
                test.check(test.findChild(top(test), "readError").visible, "the refusal is not shown");
            },
            delay: 300
        },
        {
            name: "screenshot refused input",
            skip: skip,
            run: () => test.shot("09e-add-input-refused"),
            delay: 500
        },
        {
            name: "a known flake says what it offers",
            skip: skip,
            run: () => {
                test.findChild(top(test), "knownFlakes").picked("github:Mic92/sops-nix");
                test.check(model().adding.offer === null, "the flake was read before the click");
                test.findChild(top(test), "readFlake").clicked();
            },
            timeout: 60000,
            until: () => !model().adding.running,
            then: () => {
                const offer = model().adding.offer;
                test.check(model().adding.error === "" && offer !== null, "reading: " + model().adding.error);
                test.check(offer.follows.join() === "nixpkgs", "follows: " + offer.follows.join());
                test.check(offer.outputs.some(output => output.kind === "nixosModules" && output.names.includes("sops")), "outputs: " + JSON.stringify(offer.outputs));
            },
            delay: 500
        },
        {
            name: "a module is chosen",
            skip: skip,
            run: () => test.findChild(top(test), "moduleChooser").choose("nixosModules:sops", true),
            delay: 400
        },
        {
            name: "screenshot add input",
            skip: skip,
            run: () => test.shot("09e-add-input"),
            delay: 500
        },
        {
            name: "the change is reviewed before it is written",
            skip: skip,
            run: () => press(test, "reviewInput"),
            timeout: 120000,
            until: () => !model().adding.running,
            then: () => {
                const plan = model().adding.plan;
                test.check(plan !== null, "no plan: " + model().adding.error);
                test.check(plan.changes[0].diff.includes("github:Mic92/sops-nix"), "diff: " + plan.changes[0].diff);
                test.check(plan.refusal !== null && plan.refusal.reason === "no-inputs", "the fixture passes no inputs to its modules: " + JSON.stringify(plan.refusal));
                test.check(test.findChild(top(test), "specialArgs").visible, "no line to add");
                test.check(!has("sops-nix"), "the input is there before the change");
            },
            delay: 500
        },
        {
            name: "screenshot review input",
            skip: skip,
            run: () => test.shot("09e-add-input-review"),
            delay: 500
        },
        {
            name: "the input is written",
            skip: skip,
            run: () => press(test, "applyChanges"),
            timeout: 120000,
            until: () => !test.app.systemModel.running && model().adding.done && has("sops-nix") && !model().checking,
            then: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "the change failed");
                test.check(test.findChild(top(test), "planDone").visible, "nothing says that it is done");
                top(test).closed();
            },
            delay: 500
        },
        {
            name: "a removal is reviewed too",
            skip: skip,
            run: () => page().remove("sops-nix"),
            timeout: 60000,
            until: () => !model().adding.running,
            then: () => test.check(model().adding.plan !== null && model().adding.plan.removes, "no plan: " + model().adding.error),
            delay: 500
        },
        {
            name: "screenshot remove input",
            skip: skip,
            run: () => test.shot("09e-remove-input"),
            delay: 500
        },
        {
            name: "the input is removed",
            skip: skip,
            run: () => press(test, "applyChanges"),
            timeout: 120000,
            until: () => !test.app.systemModel.running && model().adding.done && !has("sops-nix") && !model().checking,
            then: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "the removal failed");
                top(test).closed();
            },
            delay: 500
        },
        {
            name: "an input in use is not removed",
            skip: skip,
            run: () => page().remove("nixpkgs"),
            timeout: 60000,
            until: () => !model().adding.running,
            then: () => {
                test.check(model().adding.plan === null, "nixpkgs can be removed");
                test.check(test.findChild(top(test), "reviewProblem").text.includes("flake.nix"), "the file that uses it is not named: " + model().adding.error);
                top(test).closed();
            },
            delay: 300
        }
    ];
}
