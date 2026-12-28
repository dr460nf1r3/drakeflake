import QtQuick
import QtQuick.Window
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/main"
import "../src/qml/main/tour.js" as Steps
import "../src/qml/pages/overview"

Item {
    id: root

    width: 900
    height: 600

    FakeModel {
        id: fakeSystem

        property string flake: "/flake"
        property string host: "alpha"
        property string kind: "nixos"
        property bool target_ready: true
        property string target_error: ""
        property string home_state: "none"
        property string home_user: ""
        property bool busy: false
        property bool running: false
        property string operation: ""
        property string activity: ""
        property var warnings: fakeSystem.like("warnings", [])
        property var capabilities: fakeSystem.like("capabilities", {
            apply: ["save", "switch"]
        })

        function cancel(): void {
        }

        of: "SystemModel"
    }

    FakeIndex {
        id: fakeOptions

        of: "OptionModel"
    }

    FakeIndex {
        id: fakeHome

        of: "OptionModel"
    }

    FakeModel {
        id: fakeChanges

        property bool ready: true
        property int revision: 0
        property var stagedNames: []
        property var unstaged: []

        function setting(name: string, specialisation: string): var {
            return fakeChanges.like("setting", {
                state: fakeChanges.stagedNames.includes(name) ? "set" : ""
            });
        }

        function unstage(key: string): void {
            fakeChanges.unstaged = fakeChanges.unstaged.concat([key]);
        }

        function stage(names: var): void {
            fakeChanges.stagedNames = names;
            fakeChanges.revision++;
        }

        of: "ChangeModel"
        helpers: ["stagedNames", "unstaged", "stage"]
    }

    FakeModel {
        id: fakeTour

        property var progress: fakeTour.like("progress", {
            status: "new"
        })

        function save(progress: var): void {
            fakeTour.progress = progress;
        }

        of: "TourModel"
    }

    StubPage {
        id: section
    }

    StubPage {
        id: details

        isOptionDetails: true
    }

    StubPage {
        id: preview

        isPreview: true
    }

    QtObject {
        id: stack

        property var items: [section]
        readonly property int depth: stack.items.length
    }

    FakeApp {
        id: fakeApp

        property string optionQuery: ""
        property string homeQuery: ""
        property bool reduceMotion: false

        function showSection(name: string): void {
            fakeApp.section = name;
            stack.items = [section];
        }

        function showOption(name: string, source: var, specialisation: var): void {
            details.optionName = name;
            details.specialisation = specialisation ?? "";
            details.dirty = false;
            stack.items = [section, details];
        }

        pageStack: stack
        systemModel: fakeSystem
        optionModel: fakeOptions
        homeModel: fakeHome
        changeModel: fakeChanges
        tourModel: fakeTour
    }

    Component {
        id: tourComponent

        Tour {
            app: fakeApp
        }
    }

    Component {
        id: footerComponent

        WindowFooter {
            app: fakeApp
            contentX: 0
            windowWidth: root.width
            width: root.width
        }
    }

    Component {
        id: cardComponent

        TourCard {
            app: fakeApp
            width: 600
        }
    }

    Component {
        id: shortcutsComponent

        Shortcuts {
            app: fakeApp
        }
    }

    TestCase {
        function init(): void {
            root.width = 900;
            fakeSystem.running = false;
            fakeSystem.target_ready = true;
            fakeSystem.home_state = "none";
            fakeSystem.home_user = "";
            fakeSystem.capabilities = fakeSystem.like("capabilities", {
                apply: ["save", "switch"]
            });
            fakeOptions.load(["programs.htop.enable", "a.port"]);
            fakeHome.load([]);
            fakeHome.searched = "";
            fakeChanges.unstaged = [];
            fakeChanges.stage([]);
            fakeTour.progress = fakeTour.like("progress", {
                status: "new"
            });
            fakeApp.showSection("overview");
            replaceTour();
        }

        function cleanup(): void {
            fakeApp.tour.active = false;
        }

        function replaceTour(): void {
            const old = fakeApp.tour;
            fakeApp.tour = tourComponent.createObject(root);
            old?.destroy();
        }

        function goTo(step: string): void {
            const tour = fakeApp.tour;
            tour.start();
            if (step === "welcome")
                return;
            tour.next();
            if (step === "find")
                return;
            fakeApp.showOption("programs.htop.enable", null, "");
            tryCompare(tour, "step", "read");
            if (step === "read")
                return;
            tour.next();
            if (step === "stage")
                return;
            fakeChanges.stage(["programs.htop.enable"]);
            tryCompare(tour, "staged", true);
            tour.next();
            if (step === "review")
                return;
            stack.items = [section, preview];
            tryCompare(tour, "previewed", true);
            tour.next();
            if (step === "end")
                tour.next();
            compare(tour.step, step);
        }

        function test_eachStepWaitsForTheUser(): void {
            const tour = fakeApp.tour;
            tour.start();
            compare(tour.step, "welcome");
            tour.next();
            compare([tour.step, fakeApp.section, fakeOptions.searched], ["find", "options", "htop"]);
            verify(!tour.canContinue);

            fakeApp.showOption("a.port", null, "");
            tryCompare(tour, "step", "read");
            compare(tour.option, "a.port");
            tour.next();
            verify(!tour.canContinue, "nothing is staged");
            compare(tour.anchorKey, "edit");
            details.dirty = true;
            compare(tour.anchorKey, "stage");

            fakeChanges.stage(["a.port"]);
            tryCompare(tour, "staged", true);
            compare(tour.anchorKey, "", "the disabled button is marked");
            verify(!tour.astray);
            tour.next();
            compare([tour.step, fakeApp.section], ["review", "changes"]);
            verify(!tour.canContinue, "the preview was not opened");
            stack.items = [section, preview];
            tryCompare(tour, "canContinue", true);
            tour.next();
            tour.next();
            compare(tour.step, "end");
            tour.unstage();
            compare(fakeChanges.unstaged, ["option:a.port"]);
            compare(fakeTour.progress.status, "done");
            verify(!tour.offered);
        }

        function test_whatWasStagedBeforeStays(): void {
            const tour = fakeApp.tour;
            fakeChanges.stage(["programs.htop.enable"]);
            tour.start();
            tour.next();
            fakeApp.showOption("programs.htop.enable", null, "");
            tryCompare(tour, "step", "read");
            tour.next();
            verify(tour.canContinue);
            verify(!tour.staged);
            fakeChanges.revision++;
            wait(0);
            verify(!tour.staged, "the tour would offer to unstage it");
        }

        function test_theSuggestionFollowsTheHost_data(): var {
            return [
                {
                    tag: "NixOS without a home",
                    options: ["programs.htop.enable"],
                    home: [],
                    name: "programs.htop.enable"
                },
                {
                    tag: "NixOS with a home",
                    options: ["programs.htop.enable"],
                    home: ["home-manager.users.alice.programs.btop.enable"],
                    name: "home-manager.users.alice.programs.btop.enable"
                },
                {
                    tag: "a home on its own",
                    options: ["programs.btop.enable", "programs.htop.enable"],
                    home: [],
                    name: "programs.btop.enable"
                },
                {
                    tag: "nix-darwin",
                    options: ["programs.zsh.enable"],
                    home: [],
                    name: undefined
                }
            ];
        }

        function test_theSuggestionFollowsTheHost(data: var): void {
            fakeSystem.home_user = "alice";
            fakeOptions.load(data.options);
            fakeHome.load(data.home);
            compare(Steps.suggestion(fakeApp)?.name, data.name);
        }

        function test_aHomeIsSearchedOnItsOwnPage(): void {
            fakeSystem.home_state = "available";
            fakeSystem.home_user = "alice";
            const tour = fakeApp.tour;
            tour.start();
            verify(!tour.canContinue, "the options of the home are not read");
            fakeHome.load(["home-manager.users.alice.programs.btop.enable"]);
            tour.next();
            compare([fakeApp.section, fakeApp.homeQuery, fakeHome.searched], ["home", "btop", "btop"]);
            const text = Steps.text("find", tour.view);
            verify(text.includes("Open programs.btop.enable in the list"), text);
        }

        function test_anInterruptedTourGoesOnWhereItStopped(): void {
            goTo("stage");
            fakeApp.showSection("overview");
            fakeSystem.target_ready = false;
            replaceTour();
            const card = createTemporaryObject(cardComponent, root);
            verify(card.visible);
            compare(findChild(card, "takeTour").text, "Continue the Tour");

            findChild(card, "takeTour").clicked();
            compare([fakeApp.tour.step, fakeApp.section], ["stage", "overview"]);
            fakeSystem.target_ready = true;
            compare([fakeApp.tour.step, fakeApp.section, details.optionName], ["stage", "options", "programs.htop.enable"]);
            verify(!card.visible);
        }

        function test_aSkippedTourIsNotOfferedAndGoesOnWhenAsked(): void {
            goTo("review");
            createTemporaryObject(shortcutsComponent, root);
            keyClick(Qt.Key_Escape);
            verify(!fakeApp.tour.active);
            verify(!fakeApp.tour.offered);
            compare(fakeChanges.unstaged, []);

            fakeApp.showSection("overview");
            fakeApp.tour.start();
            compare([fakeApp.tour.step, fakeApp.section, fakeApp.tour.staged], ["review", "changes", true]);
        }

        function test_noThanksKeepsTheCardAway(): void {
            const card = createTemporaryObject(cardComponent, root);
            verify(card.visible);
            findChild(card, "declineTour").clicked();
            verify(!card.visible);
            compare(fakeTour.progress.status, "skipped");
        }

        function test_whatCannotGoOnStartsAtTheSearch_data(): var {
            return [
                {
                    tag: "another target",
                    target: "/flake#beta",
                    option: "programs.htop.enable"
                },
                {
                    tag: "an option that is gone",
                    target: "/flake#alpha",
                    option: "programs.gone.enable"
                }
            ];
        }

        function test_whatCannotGoOnStartsAtTheSearch(data: var): void {
            fakeTour.progress = fakeTour.like("progress", {
                status: "running",
                step: "stage",
                target: data.target,
                option: data.option,
                staged: true
            });
            fakeApp.tour.start();
            compare([fakeApp.tour.step, fakeApp.section, fakeApp.tour.staged], ["find", "options", false]);
        }

        function test_aClosedOptionGoesBackToTheSearch(): void {
            goTo("stage");
            fakeApp.showSection("settings");
            tryCompare(fakeApp.tour, "step", "find");
            compare(fakeApp.section, "settings");
        }

        function test_theFrameFollowsTheControl(): void {
            goTo("find");
            const frame = fakeApp.tour.frame;
            tryCompare(frame, "visible", true);
            const gap = frame.gap;
            tryVerify(() => frame.x === 50 - gap && frame.width === 200 + 2 * gap);
            section.control.x = 80;
            tryCompare(frame, "x", 80 - gap);
            section.control.x = 50;
        }

        function test_aPageWithoutTheControlCanBeOpened(): void {
            goTo("review");
            const footer = createTemporaryObject(footerComponent, root);
            verify(!findChild(footer, "tourPage").visible);
            const anchors = section.tourAnchors;
            section.tourAnchors = {};
            verify(findChild(footer, "tourPage").visible);
            tryCompare(fakeApp.tour.frame, "visible", false);
            fakeApp.section = "settings";
            findChild(footer, "tourPage").clicked();
            compare(fakeApp.section, "changes");
            section.tourAnchors = anchors;
        }

        function test_theTourWaitsForAnOperation(): void {
            goTo("review");
            stack.items = [section, preview];
            tryCompare(fakeApp.tour, "canContinue", true);
            fakeSystem.operation = "update-lock";
            fakeSystem.running = true;
            verify(!fakeApp.tour.canContinue);
            const footer = createTemporaryObject(footerComponent, root);
            verify(findChild(footer, "tourHint").text.includes("Updating the inputs"));
            fakeSystem.operation = "";
        }

        function test_theBarFitsTheSmallestWindow_data(): var {
            return Steps.names.map(name => ({
                        tag: name
                    }));
        }

        function test_theBarFitsTheSmallestWindow(data: var): void {
            goTo(data.tag);
            // The minimum size in Main.qml, 22 by 20 grid units.
            root.width = 22 * Kirigami.Units.gridUnit;
            const footer = createTemporaryObject(footerComponent, root);
            verify(footer.height > 0);
            verify(footer.height < 10 * Kirigami.Units.gridUnit, "the bar takes " + footer.height);
            verify(!findChild(footer, "tourText").truncated);
            for (const name of ["tourSkip", "tourBack", "tourNext", "tourUnstage", "tourFinish"]) {
                const button = findChild(footer, name);
                const right = button.mapToItem(footer, button.width, 0).x;
                verify(!button.visible || right <= footer.width, name + " ends at " + right);
                const bottom = button.mapToItem(footer, 0, button.height).y;
                verify(!button.visible || bottom <= footer.height, name + " ends below the bar");
            }
        }

        function test_theContentIsCenteredUnderThePages(): void {
            goTo("find");
            root.width = 2161;
            const footer = createTemporaryObject(footerComponent, root, {
                contentX: 234
            });
            const content = findChild(footer, "tourContent");
            compare(content.width, 46 * Kirigami.Units.gridUnit);
            const left = content.mapToItem(footer, 0, 0).x - footer.contentX;
            compare(left - footer.contentX, footer.windowWidth - left - content.width);
        }

        function test_theApplyTextFitsTheHost(): void {
            goTo("apply");
            const tour = fakeApp.tour;
            compare(tour.anchorKey, "apply");
            verify(Steps.text("apply", tour.view).includes("asks for your password"));
            verify(!Steps.text("apply", tour.view).includes("asks once more"));
            fakeSystem.capabilities = fakeSystem.like("capabilities", {
                apply: ["save", "switch"],
                review: ["switch"]
            });
            verify(Steps.text("apply", tour.view).includes("asks once more"));
            fakeSystem.capabilities = fakeSystem.like("capabilities", {
                apply: ["save"]
            });
            compare(tour.anchorKey, "apply");
            verify(Steps.text("apply", tour.view).includes("on the NixOS machine"));
        }

        name: "Tour"
        when: windowShown
    }

    // Pages with the members that the tour looks at.
    component StubPage: Item {
        id: stub

        property bool isOptionDetails: false
        property bool isPreview: false
        property string optionName: ""
        property string specialisation: ""
        property bool dirty: false
        property bool editable: true
        property var tourAnchors: ({
                search: control,
                value: control,
                edit: control,
                stage: control,
                preview: control,
                file: control,
                apply: control
            })
        readonly property alias control: control

        anchors.fill: parent

        Item {
            id: control

            x: 50
            y: 40
            width: 200
            height: 30
        }
    }
}
