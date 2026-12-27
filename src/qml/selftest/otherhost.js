.pragma library
.import "../main/kinds.js" as Kinds

function steps(test) {
    const system = () => test.app.systemModel;
    const prompt = () => test.app.consoleModel.prompt;

    // Without the question the step would switch the real machine.
    const isThisMachine = () => ["", system().host].includes(system().selftest("machine")) || !system().capabilities.rebuild.includes("switch");

    return [
        {
            name: "a switch to another host asks first",
            skip: isThisMachine,
            run: () => {
                test.check(system().rebuild("switch") === "", "the rebuild was refused");
                test.app.showSection("log");
            },
            timeout: 120000,
            until: () => prompt().length > 0 || !system().running,
            then: () => test.check(prompt().startsWith("This machine is ") && prompt().endsWith("Switch it to " + system().host + "?"), "asked: " + prompt()),
            delay: 800
        },
        {
            name: "screenshot of the question about another host",
            skip: isThisMachine,
            run: () => test.shot("09k-other-host"),
            delay: 400
        },
        {
            name: "a no leaves the machine as it is",
            skip: isThisMachine,
            run: () => test.app.consoleModel.answer_no(),
            timeout: 30000,
            until: () => !system().running && system().last_result !== "",
            then: () => {
                test.check(system().last_result === Kinds.outcomeCancelled, "the no ended as " + system().last_result);
                test.check(prompt() === "", "the question stays");
            }
        }
    ];
}
