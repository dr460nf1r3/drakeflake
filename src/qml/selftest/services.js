.pragma library
.import "../main/kinds.js" as Kinds

function page(test) {
    return test.app.pageStack.items[0];
}

function model(test) {
    return test.app.unitsModel;
}

function list(test) {
    return test.findChild(page(test), "unitList");
}

function row(test, unit) {
    return Array.from({
        length: list(test).count
    }, (_, index) => list(test).itemAtIndex(index)).find(item => item?.unit === unit);
}

function steps(test) {
    const opened = () => model(test).opened;

    return [
        {
            name: "services: the failed one is on top",
            run: () => test.app.showSection("services"),
            timeout: 120000,
            until: () => list(test).count > 0 && list(test).itemAtIndex(0)?.active === "failed" && row(test, "leftover.service") === undefined,
            then: () => {
                test.check(model(test).here, "the host counts as another computer");
                test.check(model(test).definitions_error === "", "definitions: " + model(test).definitions_error);
                test.check(list(test).itemAtIndex(0).unit === "sshd.service", "first is " + list(test).itemAtIndex(0).unit);
                test.check(row(test, "pipewire.service") === undefined, "a unit outside the configuration is listed");
                list(test).itemAtIndex(0).clicked();
            }
        },
        {
            name: "services: its settings are found",
            timeout: 120000,
            until: () => (opened().origin ?? null) !== null,
            then: () => {
                const origin = opened().origin;
                test.check(origin.option === "systemd.services.sshd", "defined by " + JSON.stringify(origin));
                test.check(origin.settings[0]?.name === "services.openssh.enable" && origin.settings[0].on === true, "settings: " + JSON.stringify(origin.settings));
                model(test).show_log();
            }
        },
        {
            name: "services: its log is plain text",
            timeout: 30000,
            until: () => model(test).log.state === "ready",
            then: () => test.check(model(test).log.text.includes("<b>/run/sshd</b>"), "log: " + JSON.stringify(model(test).log)),
            delay: 600
        },
        {
            name: "screenshot services",
            run: () => test.shot("09y-services")
        },
        {
            name: "services: a restart runs on the Console",
            run: () => {
                test.check(opened().actions.join() === "restart", "offered: " + opened().actions);

                // The page asks first for sshd, which can hold a remote session.
                page(test).run("restart");
            },
            timeout: 30000,
            until: () => test.app.section === "log" && !test.app.systemModel.running,
            then: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "the restart ended with " + test.app.systemModel.last_result);
                test.app.showSection("services");
            }
        },
        {
            name: "services: the unit runs after it",
            timeout: 30000,
            until: () => row(test, "sshd.service")?.active === "active",
            then: () => {
                page(test).showAll = true;
            }
        },
        {
            name: "services: a unit that no option defines",
            timeout: 30000,
            until: () => row(test, "leftover.service") !== undefined,
            then: () => {
                const label = test.findChild(row(test, "leftover.service"), "unitDescription");
                test.check(label.text.startsWith("<b>Old</b>") && label.textFormat === 0, "the description is no plain text");
                model(test).open("system:leftover.service");
                model(test).show_log();
            }
        },
        {
            name: "services: its log needs a group",
            timeout: 30000,
            until: () => model(test).log.state === "no_access" && (opened().origin ?? null) !== null,
            then: () => {
                test.check(opened().origin.source === "elsewhere" && opened().origin.option === "", "origin: " + JSON.stringify(opened().origin));
                const problem = test.findChild(row(test, "leftover.service"), "unitLogProblem");
                test.check(problem.visible && problem.text.includes("systemd-journal"), "the page says " + problem.text);
            },
            delay: 600
        },
        {
            name: "screenshot service without access",
            run: () => test.shot("09y-service-no-access"),
            then: () => {
                model(test).close();
                page(test).showAll = false;
            }
        }
    ];
}
