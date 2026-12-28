pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami
import "selftest/options.js" as Options
import "selftest/otherhost.js" as OtherHost
import "selftest/missing.js" as Missing
import "selftest/compare.js" as Compare
import "selftest/gitsync.js" as GitSync
import "selftest/darwin.js" as Darwin
import "selftest/packages.js" as Packages
import "selftest/apps.js" as Apps
import "selftest/details.js" as Details
import "selftest/changes.js" as Changes
import "selftest/rescue.js" as Rescue
import "selftest/home.js" as Home
import "selftest/impermanence.js" as Impermanence
import "selftest/inputs.js" as Inputs
import "selftest/installed.js" as Installed
import "selftest/dependencies.js" as Dependencies
import "selftest/devshells.js" as DevShells
import "selftest/intent.js" as Intent
import "selftest/secrets.js" as Secrets
import "selftest/upgrade.js" as Upgrade
import "selftest/checkup.js" as Checkup
import "selftest/services.js" as Services
import "selftest/vulnerabilities.js" as Vulnerabilities
import "selftest/pulls.js" as Pulls
import "selftest/pins.js" as Pins
import "selftest/hardware.js" as Hardware
import "selftest/maintenance.js" as Maintenance
import "selftest/settings.js" as Settings
import "selftest/menu.js" as Menu
import "selftest/merging.js" as Merging
import "selftest/narrow.js" as Narrow
import "selftest/window.js" as WindowState
import "selftest/choices.js" as Choices
import "selftest/edge.js" as Edge
import "selftest/setup.js" as Setup
import "selftest/targets.js" as Targets
import "selftest/output.js" as Output
import "selftest/overview.js" as Overview
import "selftest/functions.js" as Functions
import "selftest/docs.js" as Docs
import "selftest/glossary.js" as Glossary
import "selftest/tour.js" as Tour
import "selftest/fleet.js" as Fleet
import "selftest/fleetnodes.js" as FleetNodes
import "selftest/fleetdeploy.js" as FleetDeploy
import "selftest/fleetupkeep.js" as FleetUpkeep
import "selftest/fleetbootstrap.js" as FleetBootstrap
import "selftest/krunner.js" as Krunner
import "selftest/entries.js" as Entries
import "selftest/explain.js" as Explain
import "selftest/packageplaces.js" as PackagePlaces
import "selftest/recipes.js" as Recipes
import "selftest/recipesmore.js" as RecipesMore
import "selftest/standalone.js" as Standalone
import "selftest/ownfiles.js" as OwnFiles
import "selftest/ownvalues.js" as OwnValues
import "selftest/ownentries.js" as OwnEntries
import "selftest/ownuseless.js" as OwnUseless
import "selftest/ownlists.js" as OwnLists
import "selftest/customise.js" as Customise
import "selftest/customisesource.js" as CustomiseSource
import "selftest/addinput.js" as AddInput
import "selftest/caches.js" as Caches
import "selftest/ownplaces.js" as OwnPlaces
import "main/kinds.js" as Kinds

Item {
    id: test

    property var app: null
    property int step: 0
    property double stepStarted: Date.now()
    property double waitUntil: 0
    property string flake: ""
    property string host: ""
    property int stagedBefore: 0
    property string scratchFlake: ""
    property int scratchStaged: 0
    readonly property real smallIcon: Kirigami.Units.iconSizes.smallMedium
    readonly property int savedCount: test.app && test.app.systemModel.home_users.length > 0 ? 4 : 3
    readonly property string dir: test.app ? test.app.systemModel.selftest("dir") : ""
    readonly property string applyMode: test.app ? test.app.systemModel.selftest("apply") : ""
    readonly property bool isDarwin: test.app ? test.app.systemModel.selftest("suite") === "darwin" : false
    readonly property bool offline: test.app ? test.app.systemModel.selftest("offline") === "1" : false
    readonly property bool isPlain: test.app ? test.app.systemModel.selftest("suite") === "plain" : false
    readonly property bool isMissing: test.app ? test.app.systemModel.selftest("suite") === "missing" : false
    readonly property bool isHive: test.app ? test.app.systemModel.selftest("suite") === "hive" : false
    readonly property bool isStandalone: test.app ? test.app.systemModel.selftest("suite") === "standalone" : false
    readonly property var steps: [].concat(test.isMissing ? Missing.steps(test) : test.isStandalone ? Standalone.steps(test) : test.isHive ? [].concat(Fleet.steps(test), FleetNodes.steps(test), FleetDeploy.steps(test), FleetUpkeep.steps(test), GitSync.steps(test), FleetBootstrap.steps(test), Narrow.steps(test)) : test.isDarwin ? [].concat(Darwin.steps(test), Targets.darwin(test), Overview.flakeSource(test), DevShells.darwin(test), Edge.darwin(test), Menu.steps(test), Docs.steps(test), Tour.steps(test), WindowState.steps(test), Setup.steps(test), Setup.fromScratch(test)) : [].concat(Options.basics(test), test.isPlain ? Rescue.notNow(test) : [], Packages.search(test), Overview.steps(test), Intent.steps(test), FleetNodes.hidden(test), Overview.flakeSource(test), Functions.steps(test), Dependencies.unchecked(test), test.isPlain ? Merging.list(test) : [], Changes.review(test), Dependencies.newSystem(test), Home.steps(test), Impermanence.steps(test), Packages.sets(test), Apps.steps(test), Details.steps(test), Upgrade.beforeUpdate(test), Inputs.steps(test), Pulls.steps(test), Pins.steps(test), Hardware.steps(test), Customise.steps(test), CustomiseSource.steps(test), Inputs.quit(test), Options.values(test), Options.tree(test), Home.tree(test), Merging.tree(test), Maintenance.steps(test), OtherHost.steps(test), Installed.steps(test), Dependencies.installed(test), Services.steps(test), Vulnerabilities.steps(test), Upgrade.steps(test), OwnFiles.rename(test), Checkup.steps(test), DevShells.steps(test), OwnFiles.change(test), OwnValues.steps(test), OwnPlaces.write(test), OwnEntries.steps(test), OwnLists.steps(test), OwnUseless.steps(test), AddInput.steps(test), Caches.steps(test), Secrets.steps(test), Settings.steps(test), Krunner.steps(test), Narrow.steps(test), Menu.steps(test), Docs.steps(test), Glossary.steps(test), Tour.steps(test), WindowState.steps(test), Choices.steps(test), PackagePlaces.steps(test), Recipes.steps(test), RecipesMore.steps(test), Edge.steps(test), Setup.steps(test), Options.stress(test), Changes.apply(test), Output.steps(test), test.applyMode === "" ? [] : [].concat(Compare.steps(test), OwnFiles.move(test), OwnPlaces.adopt(test)), test.isPlain ? Targets.steps(test) : [], Setup.fromScratch(test), test.isPlain ? Explain.steps(test) : [], Entries.steps(test)), [
        {
            name: "done",
            run: () => {
                test.log("PASS");
                Qt.quit();
            }
        }
    ])
    property bool started: false
    // A picture is taken on the next frame, so the next step would change what it shows.
    property int pendingShots: 0

    function log(text: string): void {
        console.warn("SELFTEST " + text);
    }

    function fail(text: string): void {
        console.error("SELFTEST FAIL at step " + test.step + " (" + test.steps[test.step].name + "): " + text);
        console.error("SELFTEST state: options size=" + test.app.optionModel.size + " total=" + test.app.optionModel.total + " packages size=" + test.app.packageModel.size + " total=" + test.app.packageModel.total + " error=" + test.app.packageModel.error + " activity=" + test.app.systemModel.activity + "\nlog:\n" + test.app.consoleModel.log_text());
        Qt.exit(1);
    }

    function themeColor(role: string): string {
        return Kirigami.Theme[role].toString();
    }

    function check(condition: bool, text: string): bool {
        if (!condition)
            test.fail(text);
        return condition;
    }

    function checkCommitted(): void {
        const log = test.app.consoleModel.log_text();
        test.check(log.indexOf("Created a git repository") >= 0, "no git repository created for the fixture");
        test.check(test.app.systemModel.last_commit !== "", "apply did not commit");
    }

    function shot(name: string): void {
        let top = test.app.contentItem;
        while (top.parent)
            top = top.parent;

        const bar = test.app.menuBar;
        const themed = test.app.systemModel.selftest("theme") !== "";
        bar.hiddenForShot = themed && !name.includes("menu");
        const overview = test.app.sectionPages.overview;
        if (overview)
            overview.versionHiddenForShot = themed;

        // One image pixel per point, so a Retina display gives the same size as any other.
        test.pendingShots++;
        top.grabToImage(result => {
            test.pendingShots--;
            bar.hiddenForShot = false;
            result.saveToFile(test.dir + "/" + name + ".png");
            test.log("screenshot " + name);
        });
    }

    function restoreWindowSize(): void {
        test.app.width = 1600;
        test.app.height = 900;
    }

    function bottomInWindow(item: var): real {
        return item ? item.mapToItem(null, 0, item.height).y : -1;
    }

    function checkHeadersAligned(what: string): void {
        const page = test.app.pageStack.items[0];
        const drawer = test.bottomInWindow(test.app.globalDrawer.header);
        const toolbar = test.bottomInWindow(page ? page.globalToolBarItem : null);
        test.log(what + ": drawer header ends at " + drawer + ", page toolbar at " + toolbar);
        test.check(toolbar > 0 && Math.abs(drawer - toolbar) <= 1, what + ": drawer header ends at " + drawer + " but the page toolbar at " + toolbar);
    }

    // Reading details never evaluates, so a step waiting for a value asks for it.
    function details(name: string): var {
        const info = test.app.optionModel.details(name);

        if (info.valueState === Kinds.valueUnknown)
            test.app.optionModel.request_value(name);

        return info;
    }

    // Start from an item: a window exposes no children list.
    function findChild(item: var, name: string): var {
        if (!item)
            return null;

        if (item.objectName === name)
            return item;

        for (const child of item.children || []) {
            const found = test.findChild(child, name);

            if (found)
                return found;
        }

        return null;
    }

    function findText(item: var, name: string, needle: string): var {
        if (!item)
            return null;

        if (item.objectName === name && String(item.name ?? item.text).indexOf(needle) >= 0)
            return item;

        for (const child of item.children || []) {
            const found = test.findText(child, name, needle);

            if (found)
                return found;
        }

        return null;
    }

    function shownAsPlainText(item: var): bool {
        return item !== null && item.textFormat === Text.PlainText;
    }

    // Kirigami messages render through a TextEdit, whose getText() returns what the user sees.
    function renderedText(item: var): string {
        if (!item)
            return "";

        if (typeof item.getText === "function")
            return item.getText(0, item.length);

        let text = "";

        for (const child of item.children || [])
            text += test.renderedText(child);

        return text;
    }

    function valueSettled(name: string): bool {
        const state = test.details(name).valueState;
        return state === Kinds.valueReady || state === Kinds.valueError;
    }

    Timer {
        interval: 200
        repeat: true
        running: test.app !== null && test.dir !== ""

        onTriggered: {
            const current = test.steps[test.step];

            if (!current) {
                Qt.quit();
                return;
            }

            if (Date.now() < test.waitUntil || test.pendingShots > 0)
                return;

            if (!test.started) {
                if (current.skip && current.skip()) {
                    test.step++;
                    return;
                }

                test.log("step " + test.step + ": " + current.name);
                test.started = true;
                test.stepStarted = Date.now();

                if (current.run) {
                    try {
                        current.run();
                    } catch (error) {
                        test.fail("threw: " + error);
                    }
                }
            }

            let waiting = true;
            let thrown = "";
            try {
                waiting = !!current.until && !current.until();
            } catch (error) {
                thrown = ": " + error;
            }

            if (waiting) {
                if (Date.now() - test.stepStarted > (current.timeout || 60000)) {
                    test.shot("timeout-step-" + test.step);
                    test.fail("timed out waiting" + thrown);
                }
                return;
            }

            if (current.then) {
                // A throw would repeat the step until the script's timeout.
                try {
                    current.then();
                } catch (error) {
                    test.fail("threw: " + error);
                }
            }

            test.started = false;
            test.step++;
            test.waitUntil = Date.now() + (current.delay || 0);
        }
    }
}
