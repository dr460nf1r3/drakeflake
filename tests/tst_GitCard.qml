import QtQuick
import QtTest

import "../src/qml/pages/history"
import "../src/qml/pages/overview"

Item {
    id: root

    width: 800
    height: 600

    QtObject {
        id: git

        property var git_status: ({
                state: ""
            })
        property string git_problem: ""
        readonly property int git_behind: git.git_status.behind || 0
        property var asked: []

        function fetch_git(): void {
            git.asked.push("fetch");
        }

        function pull_git(): void {
            git.asked.push("pull");
        }

        function dismiss_git_problem(): void {
            git.git_problem = "";
        }
    }

    QtObject {
        id: fakeSystem

        property bool running: false
        property string operation: ""
    }

    QtObject {
        id: fakeApp

        readonly property var generationsModel: git
        property string shown: ""

        function showSection(name: string): void {
            fakeApp.shown = name;
        }
    }

    Component {
        id: cardComponent

        GitCard {
            width: root.width
            generations: git
            system: fakeSystem
        }
    }

    Component {
        id: messageComponent

        BehindMessage {
            width: root.width
            app: fakeApp
        }
    }

    TestCase {
        function repository(state: string, extra: var): void {
            git.git_status = Object.assign({
                state: state,
                branch: "main",
                upstream: "origin/main",
                ahead: 0,
                behind: 0,
                changed: 0,
                folder: "",
                fetched: 0,
                commits: []
            }, extra);
        }

        function commits(count: int): var {
            return Array.from({
                length: count
            }, (_, index) => ({
                        short: "012345" + index,
                        subject: "<b>commit</b> " + index,
                        date: 1750000000
                    }));
        }

        function init(): void {
            git.git_status = {
                state: ""
            };
            git.git_problem = "";
            git.asked = [];
            fakeSystem.running = false;
            fakeSystem.operation = "";
        }

        function test_eachStateHasItsText_data(): var {
            return [
                {
                    tag: "same",
                    text: "main has every commit of origin/main."
                },
                {
                    tag: "ahead",
                    extra: {
                        ahead: 3
                    },
                    text: "main has 3 commits that origin/main does not have."
                },
                {
                    tag: "behind",
                    extra: {
                        behind: 1
                    },
                    text: "origin/main has 1 commit that is not here yet."
                },
                {
                    tag: "diverged",
                    extra: {
                        ahead: 1,
                        behind: 2
                    },
                    text: "main and origin/main have diverged: commits only here: 1, only on the remote: 2. Merge or rebase in a terminal."
                },
                {
                    tag: "unfetched",
                    text: "main follows origin/main, which was not fetched yet."
                },
                {
                    tag: "local",
                    extra: {
                        upstream: ""
                    },
                    text: "main follows no remote branch. Set one in a terminal with git branch --set-upstream-to."
                }
            ];
        }

        function test_eachStateHasItsText(data: var): void {
            repository(data.tag, data.extra || {});
            const card = createTemporaryObject(cardComponent, root);
            compare(findChild(card, "gitRelation").text, data.text);
            compare(findChild(card, "gitFetch").visible, data.tag !== "local");
            compare(findChild(card, "gitPull").visible, data.tag === "behind");
        }

        function test_withoutARepositoryThereIsNothingToFetch(): void {
            const card = createTemporaryObject(cardComponent, root);

            for (const state of ["", "remote", "none"]) {
                git.git_status = {
                    state: state
                };
                verify(findChild(card, "gitRelation").text.length > 0);
                verify(!findChild(card, "gitFetch").visible);
                verify(!findChild(card, "gitPull").visible);
                verify(!findChild(card, "gitDetails").visible);
            }
        }

        function test_theCommitsAreListedAsPlainText(): void {
            repository("behind", {
                behind: 7,
                changed: 2,
                folder: "hosts/<i>nix</i>",
                commits: commits(7)
            });
            const card = createTemporaryObject(cardComponent, root);
            const subject = findChild(card, "gitSubject");
            compare(subject.text, "<b>commit</b> 0");
            compare(subject.textFormat, Text.PlainText);
            compare(findChild(card, "gitMore").text, "… and 2 more");

            const details = findChild(card, "gitDetails");
            compare(details.textFormat, Text.PlainText);
            compare(details.text, "Never fetched · 2 files with uncommitted changes · The flake is the folder hosts/<i>nix</i> of the repository");

            findChild(card, "gitFetch").clicked();
            findChild(card, "gitPull").clicked();
            compare(git.asked, ["fetch", "pull"]);
        }

        function test_aRunningOperationBlocksTheButtons(): void {
            repository("behind", {
                behind: 1,
                commits: commits(1)
            });
            const card = createTemporaryObject(cardComponent, root);
            fakeSystem.running = true;
            fakeSystem.operation = "rebuild";
            verify(!findChild(card, "gitFetch").enabled);
            verify(!findChild(card, "gitPull").enabled);
            verify(!findChild(card, "gitWorking").visible);

            fakeSystem.operation = "git-fetch";
            verify(findChild(card, "gitWorking").visible);
        }

        function test_aProblemStaysUntilItIsDismissed(): void {
            repository("behind", {
                behind: 1
            });
            git.git_problem = "Git did not pull: <b>x</b>";
            const card = createTemporaryObject(cardComponent, root);
            const problem = findChild(card, "gitProblem");
            verify(problem.visible);
            verify(problem.text.includes("&lt;b&gt;"));
            problem.actions[0].trigger();
            verify(!problem.visible);
        }

        function test_theOverviewSpeaksUpOnlyWhenBehind(): void {
            repository("same", {});
            const message = createTemporaryObject(messageComponent, root);
            verify(!message.visible);

            repository("behind", {
                behind: 2,
                upstream: "origin/<b>x</b>"
            });
            verify(message.visible);
            verify(message.text.includes("origin/&lt;b&gt;x&lt;/b&gt;"));
            message.actions[0].trigger();
            compare(fakeApp.shown, "history");
        }

        function test_aMarkerInABranchNameStays(): void {
            repository("diverged", {
                branch: "fix-%2",
                upstream: "origin/%1",
                ahead: 3,
                behind: 4
            });
            const card = createTemporaryObject(cardComponent, root);
            const text = findChild(card, "gitRelation").text;
            verify(text.startsWith("fix-%2 and origin/%1 have diverged"), text);
            verify(text.includes("only here: 3, only on the remote: 4"), text);

            const message = createTemporaryObject(messageComponent, root);
            verify(message.text.includes("origin/%1</span> has 4 commits"), message.text);
        }

        name: "GitCard"
        when: windowShown
    }
}
