import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 900
    height: 700

    FakeDevShells {
        id: fakeModel
    }

    QtObject {
        id: fakeStack

        property int currentIndex: 0
        property var pages: []

        function push(page: var): void {
            fakeStack.pages = [page];
        }

        function removePage(page: var): void {
            fakeStack.pages = [];
            page.destroy();
        }
    }

    FakeApp {
        id: fakeApp

        devShellsModel: fakeModel
        pageStack: fakeStack
        pageParent: root

        systemModel: FakeModel {
            property bool running: false
            property bool target_ready: true
            property string flake: "/flake"

            of: "SystemModel"
        }
        packageModel: FakeTop {
            of: "PackageModel"
        }
        setupModel: FakeModel {
            property var picked: null

            signal state_changed

            of: "SetupModel"
        }
    }

    Component {
        id: pageComponent

        DevShellsPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function init(): void {
            fakeModel.given = {};
            fakeModel.calls = [];
            fakeStack.pages = [];
        }

        function opened(given: var): var {
            fakeModel.given = given;
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);
            fakeModel.calls = [];
            return page;
        }

        function shell(more: var): var {
            return Object.assign({
                name: "default",
                error: null,
                packages: [
                    {
                        name: "go",
                        version: "1.26"
                    }
                ],
                hook: false,
                openable: true,
                listed: ["go"],
                refusal: null
            }, more);
        }

        function withShells(shells: var): var {
            return opened({
                contents: "flake",
                repository: true,
                read: true,
                shells: shells
            });
        }

        function newShell(page: var): var {
            return page.actions.find(action => action.objectName === "newShell");
        }

        function test_anEmptyFolderOffersANewShell(): void {
            const page = opened({});
            compare(findChild(page, "shellsPlaceholder").text, "No dev shells here");
            verify(!findChild(page, "shellNoGit").visible);
            verify(newShell(page).enabled);
            findChild(page, "shellsPlaceholder").helpfulAction.trigger();
            tryCompare(page.newSheet, "opened", true);
        }

        function test_aFolderThatIsGoneOffersNothing(): void {
            const page = opened({
                contents: "missing"
            });
            compare(findChild(page, "shellsPlaceholder").text, "The folder is gone");
            verify(!newShell(page).enabled);
            findChild(page, "forgetFolder").clicked();
            findChild(page, "shellsPlaceholder").helpfulAction.trigger();
            compare(fakeModel.calls, [["forget", "/work/tool"], ["forget", "/work/tool"]]);
        }

        function test_theLoadedFlakeStaysInTheList(): void {
            const page = opened({
                folders: [
                    {
                        path: "/work/tool",
                        loaded: true
                    }
                ]
            });
            verify(!findChild(page, "forgetFolder").visible);
            page.devShells.given = Object.assign({}, page.devShells.given, {
                contents: "missing"
            });
            verify(!findChild(page, "shellsPlaceholder").helpfulAction.enabled);
        }

        function test_aFlakeWithoutGitIsReadAfterAQuestion(): void {
            const page = opened({
                contents: "flake"
            });
            const question = findChild(page, "shellNoGit");
            verify(question.visible);
            question.actions[0].trigger();
            compare(fakeModel.calls, [["read"]]);
        }

        function test_aFailedReadCanBeRepeated(): void {
            const page = opened({
                contents: "flake",
                error: "flake.nix is not tracked by git"
            });
            verify(!findChild(page, "shellNoGit").visible);
            const refresh = page.actions.find(action => action.objectName === "readShells");
            verify(refresh.enabled);
            refresh.trigger();
            compare(fakeModel.calls, [["read"]]);
        }

        function test_namesOfAProjectStayText(): void {
            const page = withShells([shell({
                    name: "<b>ci</b>",
                    refusal: "<u>no</u> list %1",
                    listed: []
                })]);
            for (const name of ["shellName", "shellPackages", "shellRefusal"])
                compare(findChild(page, name).textFormat, Text.PlainText, name);
            compare(findChild(page, "shellName").text, "<b>ci</b>");
            verify(findChild(page, "shellRefusal").text.endsWith("<u>no</u> list %1"));
            verify(!findChild(page, "addShellPackage").visible);
        }

        function test_aShellOpensAndSaysWhyNot(): void {
            const page = withShells([shell({})]);
            findChild(page, "openShell").clicked();
            compare(fakeModel.calls, [["open", "default"]]);
            verify(findChild(page, "shellMessage").text.includes("no &lt;b&gt;terminal"));
        }

        function test_aBrokenShellCannotBeOpened(): void {
            const page = withShells([shell({
                    error: "it <b>fails</b>",
                    packages: []
                })]);
            verify(!findChild(page, "openShell").enabled);
            verify(findChild(page, "shellRowError").text.includes("&lt;b&gt;fails"));
            verify(!findChild(page, "shellPackages").visible);
        }

        function test_aPackageGoesThroughTheReview(): void {
            const page = withShells([shell({})]);
            findChild(page, "removePackage").clicked();
            compare(fakeModel.calls, [["package", "default", "go", false]]);
            compare(fakeStack.pages.length, 1);
            fakeStack.pages[0].closed();
            compare(fakeModel.calls[1], ["drop"]);
            compare(fakeStack.pages.length, 0);
        }

        function test_theReviewSaysWhatHappensBesideTheFiles(): void {
            const page = opened({
                plan: [
                    {
                        file: "flake.nix",
                        diff: "+a",
                        more: 0
                    }
                ],
                creates: true,
                allows: true
            });
            page.review();
            compare(fakeStack.pages[0].notes.length, 2);
            fakeStack.pages[0].confirmed();
            compare(fakeModel.calls, [["apply"]]);
            compare(fakeStack.pages.length, 0);
        }

        function test_onlyABrokenChangeOffersUndo_data(): var {
            return ["broken", "ready", "not-written", "undone"].map(state => ({
                        tag: state,
                        undo: state === "broken"
                    }));
        }

        function test_onlyABrokenChangeOffersUndo(data: var): void {
            const page = opened({
                outcome: {
                    state: data.tag,
                    detail: "a <b>%1</b>",
                    direnv: ""
                }
            });
            const message = findChild(page, "shellOutcome");
            verify(message.visible);
            compare(message.actions[0].visible, data.undo);
            compare(message.text.includes("&lt;b&gt;%1"), data.undo);
            message.actions[data.undo ? 0 : 1].trigger();
            compare(fakeModel.calls, [[data.undo ? "undo" : "dismiss"]]);
        }

        name: "DevShellsPage"
        when: windowShown
    }
}
