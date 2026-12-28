.pragma library

const MICROCODE = "hardware.cpu.intel.updateMicrocode";

function page(test) {
    return test.app.pageStack.items[0];
}

function flickTo(test, name) {
    const item = test.findChild(page(test), name);
    const flick = page(test).flickable;
    flick.contentY = Math.max(0, Math.min(item.mapToItem(flick.contentItem, 0, 0).y - 100, flick.contentHeight - flick.height));
}

function steps(test) {
    const model = () => test.app.hardwareModel;
    const proposal = key => test.findChild(page(test), "proposal-" + key);

    return [
        {
            name: "the hardware is read and compared",
            run: () => {
                test.stagedBefore = test.app.changeModel.count;
                test.app.showSection("actions");
            },
            timeout: 120000,
            until: () => model().facts !== null && !model().loading,
            then: () => {
                test.check(model().error === "", "hardware: " + model().error);
                test.check(test.findText(page(test), "hardwareFact", "ThinkPad T480") !== null, "the model is not named: " + JSON.stringify(model().facts));
                test.check(test.findText(page(test), "hardwareFact", "Secure Boot is off") !== null, "Secure Boot is not named: " + JSON.stringify(model().facts));
            }
        },
        {
            name: "a setting for the hardware is proposed once",
            timeout: 120000,
            until: () => proposal("microcode") !== null && proposal("power") !== null && proposal("nvidia") !== null && test.findChild(page(test), "hardwareFine").text.includes("weekly trim"),
            then: () => {
                const keys = page(test).recommendations.map(item => item.key);
                test.check(!keys.includes("microcode") && !keys.includes("firmware"), "a hint shows twice: " + keys.join());
                flickTo(test, "hardwareIntro");
            },
            delay: 800
        },
        {
            name: "screenshot hardware check",
            run: () => test.shot("09n-hardware-check")
        },
        {
            // A reload in the background reads the values again and hides the proposal until then.
            name: "a proposal is staged",
            timeout: 120000,
            until: () => proposal("microcode") !== null,
            then: () => test.findChild(proposal("microcode"), "followProposal").clicked()
        },
        {
            name: "the setting is for this host only",
            until: () => test.app.changeModel.option_state(MICROCODE) === "set",
            then: () => {
                const setting = test.app.changeModel.setting(MICROCODE, "");
                test.check(test.app.section === "actions", "staging left the page for " + test.app.section);
                test.check(setting.input === "true", "staged: " + JSON.stringify(setting));
                test.check(setting.settings.host === test.app.systemModel.host, "the setting is not limited to this host: " + JSON.stringify(setting));
            },
            delay: 600
        },
        {
            name: "screenshot staged hardware setting",
            run: () => test.shot("09n-hardware-staged"),
            delay: 300,
            then: () => test.app.showSection("changes")
        },
        {
            name: "a staged proposal is not offered again",
            run: () => test.app.showSection("actions"),
            timeout: 120000,
            until: () => !model().loading && proposal("power") !== null,
            then: () => {
                test.check(proposal("microcode") === null, "the staged setting is proposed again");
                test.app.changeModel.unstage("option:" + MICROCODE);
                test.check(test.app.changeModel.count === test.stagedBefore, "changes are left: " + test.app.changeModel.count);
            }
        },
        {
            name: "a configured disk that does not exist is named and nothing is staged",
            until: () => test.findChild(page(test), "finding-missing-disk") !== null,
            then: () => {
                const finding = test.findChild(page(test), "finding-missing-disk");
                const device = test.findChild(finding, "cardCode");
                test.check(device.text === "/dev/disk/by-label/nixos", "device: " + device.text);
                test.check(test.shownAsPlainText(device), "the device is not plain text");
                test.check(!finding.button.visible, "a finding offers a button");
                flickTo(test, "finding-missing-disk");
            },
            delay: 800
        },
        {
            name: "screenshot missing disk",
            run: () => test.shot("09n-hardware-missing-disk")
        }
    ];
}
