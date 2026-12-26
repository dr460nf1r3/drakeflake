import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    readonly property string sshd: "services.openssh.enable"
    readonly property string git: "home-manager.users.bob.programs.git.enable"

    FakeModel {
        id: fakeSystem

        property string home_state: "available"
        property string home_user: "alice"
        property var home_users: fakeSystem.like("home_users", ["alice", "bob"])

        signal state_changed

        function select_home_user(user: string): void {
            fakeSystem.home_user = user;
        }

        of: "SystemModel"
    }

    FakeIndex {
        id: options

        of: "OptionModel"
    }

    FakeIndex {
        id: home

        of: "OptionModel"
    }

    FakeIndex {
        id: packages

        function is_known(name: string): bool {
            return packages.names.includes(name);
        }

        of: "PackageModel"
    }

    FakeTargets {
        id: fakeTargets
    }

    FakeApp {
        id: fakeApp

        property string optionQuery: ""
        property string homeQuery: ""
        property string packageQuery: ""

        systemModel: fakeSystem
        targetsModel: fakeTargets
        optionModel: options
        homeModel: home
        packageModel: packages
        section: "overview"
    }

    Component {
        id: openerComponent

        HitOpener {
            app: fakeApp
        }
    }

    TestCase {
        function init(): void {
            for (const index of [options, home, packages]) {
                index.load([]);
                index.error = "";
                index.searched = "";
            }

            fakeSystem.home_state = "available";
            fakeSystem.home_user = "alice";
            fakeApp.setupOpen = false;
            fakeApp.section = "overview";
            fakeApp.optionQuery = "";
            fakeApp.packageView = "apps";
            fakeApp.shown = [];
            createTemporaryObject(openerComponent, root);
        }

        function test_aLoadedOptionOpensAtOnce(): void {
            options.load([root.sshd]);
            fakeTargets.option_requested(root.sshd, "");
            tryCompare(fakeApp, "shown", [["section", "options"], ["option", root.sshd, "optionModel"]]);
            compare(fakeApp.section, "options");
        }

        function test_aPackageWaitsForTheIndex(): void {
            fakeTargets.package_requested("firefox");
            tryCompare(fakeApp, "section", "packages");
            wait(0);
            compare(fakeApp.shownOf("package"), []);
            packages.load(["firefox"]);
            tryCompare(fakeApp, "shown", [["section", "packages"], ["package", "firefox"]]);
            packages.state_changed();
            wait(0);
            compare(fakeApp.shown.length, 2);
        }

        function test_anUnknownNameIsSearched(): void {
            options.load([root.sshd]);
            fakeTargets.option_requested("services.gone", "");
            tryCompare(options, "searched", "services.gone");
            compare(fakeApp.optionQuery, "services.gone");
            compare(fakeApp.shownOf("option"), []);
        }

        function test_aFailedIndexEndsTheWait(): void {
            fakeTargets.package_requested("firefox");
            tryCompare(fakeApp, "section", "packages");
            packages.error = "no packages";
            packages.state_changed();
            tryCompare(packages, "searched", "firefox");
            compare(fakeApp.packageView, "packages");
        }

        function test_aHomeOptionSwitchesToItsUser(): void {
            home.load(["home-manager.users.alice.programs.git.enable"]);
            fakeTargets.option_requested(root.git, "bob");
            tryCompare(fakeSystem, "home_user", "bob");
            home.state_changed();
            wait(0);
            compare(home.searched, "", "the options of alice answered for bob");
            home.load([]);
            wait(0);
            home.load([root.git]);
            tryCompare(fakeApp, "shown", [["section", "home"], ["option", root.git, "homeModel"]]);
        }

        function test_anotherPageEndsTheWait(): void {
            fakeTargets.option_requested(root.sshd, "");
            tryCompare(fakeApp, "section", "options");
            fakeApp.section = "log";
            options.load([root.sshd]);
            wait(0);
            compare(fakeApp.shownOf("option"), []);
            compare(fakeApp.section, "log");
        }

        function test_theSetupIgnoresTheRequest(): void {
            fakeApp.setupOpen = true;
            options.load([root.sshd]);
            fakeTargets.option_requested(root.sshd, "");
            wait(0);
            compare(fakeApp.section, "overview");
            compare(fakeApp.shown, []);
        }

        name: "HitOpener"
        when: windowShown
    }
}
