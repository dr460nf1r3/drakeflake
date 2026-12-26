import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 700
    height: 360

    FakeModel {
        id: fakeGenerations

        property var history: []
        property bool history_loading: false
        property string git_problem: ""
        property var git_status: fakeGenerations.like("git_status", {
            state: "behind",
            branch: "main",
            upstream: "origin/main",
            ahead: 0,
            behind: 9,
            changed: 0,
            folder: "",
            fetched: 1766480000,
            commits: ["1", "2", "3", "4", "5", "6"].map(short => ({
                        short: short,
                        subject: "commit " + short,
                        date: 1766480000
                    }))
        })

        function load_history(): void {
        }

        function load_git(): void {
        }

        of: "GenerationsModel"
    }

    FakeApp {
        id: fakeApp

        generationsModel: fakeGenerations

        systemModel: FakeModel {
            property bool target_ready: true
            property bool running: false
            property string operation: ""
            property string managed_path: ""

            of: "SystemModel"
        }
    }

    Component {
        id: pageComponent

        HistoryPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function test_onlyAGitRepositoryHasCommitsToCompare(): void {
            const page = createTemporaryObject(pageComponent, root);
            const compareAction = page.actions.find(action => action.objectName === "compareCommits");
            const status = fakeGenerations.git_status;
            verify(compareAction.visible);

            fakeGenerations.git_status = {
                state: "none"
            };
            verify(!compareAction.visible);
            fakeGenerations.git_status = status;
        }

        function test_theEmptyMessageStaysBelowTheCommits(): void {
            fakeGenerations.history = [];
            const page = createTemporaryObject(pageComponent, root);
            const placeholder = findChild(page, "historyPlaceholder");
            verify(placeholder.visible);
            const header = placeholder.parent;
            tryVerify(() => header.height > root.height / 2);
            for (const other of header.children.filter(child => child !== placeholder && child.visible))
                verify(placeholder.y >= other.y + other.height, "over " + other);
        }

        function test_settingsWithoutATimeCannotBeCompared_data(): var {
            return [
                {
                    tag: "with a time",
                    saved: 1766480000
                },
                {
                    tag: "without",
                    saved: 0
                }
            ];
        }

        function test_settingsWithoutATimeCannotBeCompared(data: var): void {
            fakeGenerations.history = [
                {
                    file: "/a.bak",
                    saved: data.saved,
                    options: 1,
                    packages: 0,
                    changes: []
                }
            ];
            const page = createTemporaryObject(pageComponent, root);
            tryVerify(() => findChild(page, "compareEntry") !== null);
            compare(findChild(page, "compareEntry").visible, data.saved > 0);
        }

        name: "HistoryPage"
        when: windowShown
    }
}
