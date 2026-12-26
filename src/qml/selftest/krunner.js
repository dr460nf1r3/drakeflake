.pragma library

const option = "services.openssh.enable";
const homeOption = "home-manager.users.alice.programs.git.enable";

function steps(test) {
    const requests = () => test.app.targetsModel;
    const page = () => test.app.pageStack.currentItem;
    const noAlice = () => !test.app.systemModel.home_users.includes("alice");

    return [
        {
            name: "krunner: the settings say whether the plugin is installed",
            run: () => test.app.showSettings("integrations"),
            timeout: 10000,
            until: () => test.findChild(test.app.sectionPages.settings, "krunnerState") !== null,
            then: () => {
                const settings = test.app.sectionPages.settings;
                const state = test.findChild(settings, "krunnerState");
                const start = test.app.settingsModel.krunner_installed() ? "Installed." : "Not installed.";
                test.check(state.visible && state.text.startsWith(start), "the KRunner line says " + state.text);
            },
            delay: 600
        },
        {
            name: "krunner: scroll to the KRunner section",
            run: () => {
                const settings = test.app.sectionPages.settings;
                const flick = settings.flickable;
                const state = test.findChild(settings, "krunnerState");
                const top = state.mapToItem(flick.contentItem, 0, 0).y - 200;
                flick.contentY = Math.max(0, Math.min(top, flick.contentHeight - flick.height));
            },
            delay: 600
        },
        {
            name: "screenshot krunner settings",
            run: () => test.shot("10h-settings-krunner"),
            delay: 600
        },
        {
            name: "krunner: open an option",
            run: () => requests().option_requested(option, ""),
            timeout: 60000,
            until: () => page().isOptionDetails === true && page().optionName === option,
            then: () => test.check(test.app.section === "options", "the option opened on " + test.app.section),
            delay: 600
        },
        {
            name: "screenshot krunner option",
            run: () => test.shot("10i-krunner-option"),
            delay: 600
        },
        {
            name: "krunner: an unknown option is searched",
            run: () => requests().option_requested("services.nosuchthing", ""),
            timeout: 10000,
            until: () => test.app.optionQuery === "services.nosuchthing",
            then: () => {
                test.check(!page().isOptionDetails, "details of an unknown option opened");
                test.app.optionQuery = "";
                test.app.optionModel.search("");
            }
        },
        {
            name: "krunner: open an option of Home Manager",
            skip: noAlice,
            run: () => requests().option_requested(homeOption, "alice"),
            timeout: 600000,
            until: () => page().isOptionDetails === true && page().optionName === homeOption,
            then: () => test.check(test.app.section === "home", "the option opened on " + test.app.section)
        },
        {
            name: "krunner: open a package",
            run: () => requests().package_requested("firefox"),
            timeout: 600000,
            until: () => page().isPackageDetails === true && page().attr === "firefox",
            then: () => test.check(test.app.section === "packages", "the package opened on " + test.app.section),
            delay: 600
        },
        {
            name: "screenshot krunner package",
            run: () => test.shot("10j-krunner-package"),
            delay: 600
        },
        {
            name: "krunner: leave the details",
            run: () => test.app.showSection("about"),
            delay: 500
        }
    ];
}
