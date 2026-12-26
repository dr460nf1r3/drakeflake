.pragma library
.import "../main/kinds.js" as Kinds

function page(test) {
    return test.app.pageStack.items[0];
}

function button(test, name) {
    const message = test.findChild(test.findChild(page(test), "errorExplanation"), "explanationText");
    return Array.from(message.actions).find(action => action.objectName === name);
}

// The stand-in for nh fails in the way that the host name asks for.
function build(test, mistake) {
    test.app.changeModel.clear();
    test.check(test.app.changeModel.stage_option("networking.hostName", "string", mistake) === "", "stage failed");
}

function checked(test) {
    const changes = test.app.changeModel;
    return changes.count === 1 && changes.checks_pending === 0;
}

function failed(test) {
    const system = test.app.systemModel;
    return !system.running && system.last_result !== "" && system.target_ready && test.app.changeModel.ready;
}

function steps(test) {
    if (test.applyMode === "")
        return [];

    const explained = () => test.app.consoleModel.explanations.run;

    return [
        {
            name: "explain: a build that fails on an undefined variable",
            run: () => build(test, "explain-undefined"),
            timeout: 300000,
            until: () => checked(test),
            then: () => test.app.startApply("build")
        },
        {
            name: "explain: the card names the file and the line",
            timeout: 600000,
            until: () => failed(test) && explained() !== null,
            then: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeFailed, "the build ended with " + test.app.systemModel.last_result);
                test.check(explained().key === "undefined-variable", "explained as " + explained().key);
                const text = test.renderedText(test.findChild(page(test), "explanationText"));
                test.check(text.includes("pkgs") && text.includes("values.nix, line 6"), "the card says " + text);
                const open = button(test, "explainOpen");
                test.check(open.visible && open.enabled, "the file cannot be opened");
            },
            delay: 800
        },
        {
            name: "screenshot explained error",
            run: () => test.shot("18-explained-error"),
            delay: 600
        },
        {
            name: "explain: a build that fails with an unknown error",
            run: () => build(test, "explain-unknown"),
            timeout: 300000,
            until: () => checked(test),
            then: () => test.app.startApply("build")
        },
        {
            name: "explain: the unknown error is quoted as plain text",
            timeout: 600000,
            until: () => failed(test) && explained() !== null,
            then: () => {
                test.check(explained().key === "unknown", "explained as " + explained().key);
                const quote = test.findChild(test.findChild(page(test), "explanationQuote"), "content");
                test.check(quote.visible && test.shownAsPlainText(quote), "the message is not shown as plain text");
                test.check(quote.text.includes("<b>boom</b>"), "the message is changed: " + quote.text);
                test.check(!quote.text.includes("\u001b"), "the message holds an escape code");
                const shown = Array.from(test.findChild(page(test), "explanationText").actions).filter(action => action.visible);
                test.check(shown.length === 1 && shown[0].objectName === "explainCopy", "an unknown error offers " + shown.map(action => action.text));
            },
            delay: 800
        },
        {
            name: "screenshot unknown error",
            run: () => test.shot("18b-unknown-error"),
            delay: 600
        },
        {
            name: "explain: a build to cancel",
            run: () => build(test, "explain-wait"),
            timeout: 300000,
            until: () => checked(test),
            then: () => test.app.startApply("build")
        },
        {
            name: "explain: the build prints an error and goes on",
            timeout: 600000,
            until: () => test.app.consoleModel.log_text().includes("still building"),
            then: () => test.app.systemModel.cancel()
        },
        {
            name: "explain: a cancelled build has no card",
            timeout: 60000,
            until: () => failed(test),
            then: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeCancelled, "the cancel ended as " + test.app.systemModel.last_result);
                test.check(explained() === null, "a cancelled build is explained as " + explained()?.key);
            }
        }
    ];
}
