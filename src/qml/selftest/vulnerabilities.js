.pragma library

function page(test) {
    return test.app.pageStack.items[0];
}

function model(test) {
    return test.app.vulnerabilityModel;
}

function rows(test) {
    return page(test).found.rows;
}

function steps(test) {
    // A build sandbox runs no NixOS, so there is nothing to scan.
    const isMissing = () => model(test).error !== "";

    return [
        {
            name: "vulnerabilities before a scan",
            run: () => test.app.showSection("vulnerabilities"),
            then: () => {
                test.check(!model(test).scanning && model(test).scanned_at === 0, "a scan started by itself");
                test.check(test.findChild(page(test), "vulnerabilityPlaceholder").visible, "no explanation before the first scan");
            },
            delay: 500
        },
        {
            name: "screenshot vulnerabilities before a scan",
            run: () => test.shot("09n-vulnerabilities-empty")
        },
        {
            name: "scan with a recorded vulnix answer",
            run: () => test.findChild(page(test), "vulnerabilityPlaceholder").helpfulAction.trigger(),
            timeout: 60000,
            until: () => !model(test).scanning,
            then: () => {
                if (isMissing()) {
                    test.log("no scan: " + model(test).error);
                    return;
                }

                test.check(rows(test).map(row => row.name).join() === "openssl,curl,zlib", "rows: " + JSON.stringify(rows(test)));
                page(test).openKey = rows(test)[0].key;
            },
            delay: 600
        },
        {
            name: "screenshot vulnerabilities",
            run: () => test.shot("09n-vulnerabilities")
        },
        {
            name: "a hidden finding leaves the list",
            skip: isMissing,
            run: () => model(test).set_hidden("curl", "CVE-2026-0003", true),
            until: () => page(test).found.hidden === 1,
            then: () => test.check(rows(test).every(row => row.name !== "curl"), "curl is still listed")
        },
        {
            name: "and comes back",
            skip: isMissing,
            run: () => model(test).set_hidden("curl", "CVE-2026-0003", false),
            until: () => page(test).found.hidden === 0,
            then: () => {
                test.check(rows(test).some(row => row.name === "curl"), "curl did not come back");
                page(test).openKey = "";
            }
        }
    ];
}
