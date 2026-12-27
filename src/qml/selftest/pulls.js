.pragma library

function model(test) {
    return test.app.pullsModel;
}

function page(test) {
    return test.app.pageStack.items[0];
}

function sheet(test) {
    return page(test).addSheet;
}

function field(test, name) {
    return test.findChild(sheet(test).contentItem, name);
}

function find(test, number) {
    return model(test).pulls.find(pull => pull.number === number);
}

function add(test, text) {
    if (!sheet(test).visible)
        page(test).actions[0].trigger();

    field(test, "addPullField").text = text;
    sheet(test).customFooterActions[0].trigger();
}

function row(test, number) {
    return test.findText(page(test), "pullNumber", "#" + number);
}

function steps(test) {
    const hasHomeManager = () => model(test).inputs.some(input => input.name === "home-manager");

    return [
        {
            name: "pull requests page is empty",
            run: () => test.app.showSection("pulls"),
            until: () => model(test).loaded,
            then: () => {
                test.check(model(test).error === "", "pull requests: " + model(test).error);
                test.check(model(test).inputs.some(input => input.repo === "NixOS/nixpkgs"), "nixpkgs is not offered");
                test.check(test.findChild(page(test), "pullsPlaceholder").visible, "no placeholder on the empty page");
                test.check(!page(test).actions[0].visible && !page(test).actions[1].visible, "the empty page repeats its buttons in the toolbar");
            },
            delay: 500
        },
        {
            name: "screenshot no pull requests",
            run: () => test.shot("09h-pulls-empty")
        },
        {
            name: "track an open pull request",
            skip: () => test.offline,
            run: () => add(test, "605218"),
            until: () => find(test, 605218) !== undefined && !sheet(test).visible,
            then: () => test.check(find(test, 605218).state === "open", "not shown as open")
        },
        {
            name: "a title from GitHub is plain text",
            skip: () => test.offline,
            until: () => row(test, 605218) !== null,
            then: () => test.check(test.shownAsPlainText(test.findText(page(test), "pullTitle", "<name>")), "the title is not plain text")
        },
        {
            name: "track a merged pull request",
            skip: () => test.offline,
            run: () => add(test, "https://github.com/NixOS/nixpkgs/pull/604102"),
            until: () => find(test, 604102) !== undefined && !sheet(test).visible,
            then: () => {
                const pull = find(test, 604102);
                test.check(pull.steps.map(entry => entry.step + "=" + entry.reached).join() === "merged=true,lock=false", "steps: " + JSON.stringify(pull.steps));
                test.check(pull.note.kind === "pinned", "the pinned input is not named");
            }
        },
        {
            name: "track a pull request of another input",
            skip: () => test.offline || !hasHomeManager(),
            run: () => add(test, "nix-community/home-manager#8123"),
            until: () => find(test, 8123) !== undefined && !sheet(test).visible,
            then: () => {
                test.check(find(test, 8123).waits_for_update, "an update would bring it, but the row does not say so");
                test.check(model(test).waiting_count === 1, "the sidebar counts " + model(test).waiting_count);
            }
        },
        {
            name: "the row offers the update",
            skip: () => test.offline || !hasHomeManager(),
            until: () => test.findText(page(test), "pullUpdate", "home-manager") !== null,
            then: () => test.check(test.findText(page(test), "pullUpdate", "home-manager").visible, "no update button")
        },
        {
            name: "track a dropped pull request",
            skip: () => test.offline,
            run: () => add(test, "600001"),
            until: () => find(test, 600001) !== undefined && !sheet(test).visible,
            delay: 500
        },
        {
            name: "screenshot pull requests",
            skip: () => test.offline,
            run: () => test.shot("09i-pulls")
        },
        {
            name: "a repository outside the flake is refused",
            run: () => add(test, "https://github.com/octocat/hello/pull/1"),
            until: () => model(test).add_error !== "",
            then: () => {
                test.check(sheet(test).visible, "the sheet closed on an error");
                test.check(field(test, "addPullError").visible, "the refusal is not shown");
                test.check(model(test).add_error.includes("octocat/hello"), "refusal: " + model(test).add_error);
            },
            delay: 500
        },
        {
            name: "screenshot refused pull request",
            run: () => test.shot("09j-pulls-refused")
        },
        {
            name: "the request limit names its end",
            skip: () => test.offline,
            run: () => add(test, "429"),
            until: () => model(test).limited_until > 0,
            then: () => {
                sheet(test).close();
                test.check(test.findChild(page(test), "pullsLimit").visible, "the limit is not shown");
            },
            delay: 600
        },
        {
            name: "screenshot request limit",
            skip: () => test.offline,
            run: () => test.shot("09k-pulls-limit")
        },
        {
            name: "a check that works ends the limit",
            skip: () => test.offline,
            run: () => page(test).actions[1].trigger(),
            until: () => !model(test).checking && model(test).limited_until === 0,
            then: () => test.check(model(test).problem === "", "check: " + model(test).problem)
        },
        {
            name: "pull request settings are stored",
            run: () => {
                test.check(model(test).set_check_minutes(5) !== "", "an interval of 5 minutes was accepted");
                test.check(model(test).set_check_minutes(90) === "", "an interval of 90 minutes was refused");
                test.check(model(test).set_check("app") === "", "the check choice was refused");
                test.check(model(test).settings.check === "app" && model(test).settings.check_minutes === 90, "settings: " + JSON.stringify(model(test).settings));
                test.app.showSettings("integrations");
            },
            delay: 500
        },
        {
            name: "the settings page shows the interval",
            run: () => {
                const minutes = test.findChild(page(test), "pullsMinutes");
                test.check(minutes !== null && minutes.value === 90, "the settings page does not show the interval");
                const flick = page(test).flickable;
                flick.contentY = Math.min(minutes.mapToItem(flick.contentItem, 0, 0).y - 200, flick.contentHeight - flick.height);
            },
            delay: 300
        },
        {
            name: "screenshot pull request settings",
            run: () => test.shot("09l-pulls-settings")
        },
        {
            name: "the GitHub login is turned on",
            run: () => {
                const box = test.findChild(page(test), "pullsLogin");
                test.check(!box.checked, "the login is on by default");
                box.toggle();
                box.toggled();
                test.check(model(test).settings.github_login, "the login is not stored");
                test.app.showSection("pulls");
            },
            delay: 500
        },
        {
            name: "a request carries the token on standard input",
            skip: () => test.offline,
            run: () => add(test, "605300"),
            until: () => find(test, 605300) !== undefined || model(test).add_error !== "",
            then: () => {
                test.check(model(test).add_error === "", "with a login: " + model(test).add_error);
            }
        },
        {
            name: "stop tracking",
            run: () => {
                for (const pull of model(test).pulls)
                    model(test).remove(pull.repo, pull.number);
            },
            until: () => model(test).pulls.length === 0
        }
    ];
}
