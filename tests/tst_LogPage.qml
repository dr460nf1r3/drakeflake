import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 700
    height: 400

    ListModel {
        id: lines

        property FakeModel recorded: FakeModel {
            of: "ConsoleModel"
            fake: lines
            helpers: ["retries"]
        }
        property int line_count: 0
        property string prompt: ""
        property var conflicts: ({
                files: [],
                links: [],
                backups: []
            })
        property var explanations: lines.recorded.like("explanations", {})
        property int retries: 0

        function retry_with_backups(): void {
            lines.retries += 1;
        }

        function set_terminal_size(columns: int, rows: int): void {
        }
    }

    FakeModel {
        id: fakeSystem

        property bool running: false
        property string operation: ""
        property string last_result: ""
        property string last_mode: ""
        property string last_stop: ""
        property bool lock_updated: false
        property bool can_restore: false
        property var capabilities: fakeSystem.like("capabilities", {
            rebuild: []
        })

        of: "SystemModel"
    }

    FakeModel {
        id: fakeUnits

        property var new_failures: []
        property string openKey: ""

        function open(key: string): void {
            fakeUnits.openKey = key;
        }

        function forget_new_failures(): void {
            fakeUnits.new_failures = [];
        }

        of: "UnitsModel"
        helpers: ["openKey"]
    }

    FakeApp {
        id: fakeApp

        readonly property var consoleColors: ({
                loaded: false
            })

        systemModel: fakeSystem
        consoleModel: lines
        unitsModel: fakeUnits
    }

    LogPage {
        id: page

        app: fakeApp
        anchors.fill: parent
    }

    TestCase {
        function init(): void {
            lines.clear();
            fakeSystem.running = false;
            lines.conflicts = {
                files: [],
                links: [],
                backups: []
            };
            tryCompare(page.flickable, "height", page.height);
            print_lines("first", 300);
            page.flickable.positionViewAtBeginning();
            tryVerify(() => !page.flickable.settling && newestIsAtTheBottom());
        }

        function test_a_late_failure_leads_to_the_services(): void {
            const message = findChild(page, "lateFailures");
            verify(!message.visible);

            const failure = unit => ({
                        key: "system:" + unit,
                        unit: unit,
                        of_user: false
                    });
            fakeUnits.new_failures = [failure("a.service"), failure("b.service")];
            lines.explanations = lines.recorded.like("explanations", {
                run: {
                    key: "unit-failed",
                    names: ["a.service"]
                }
            });
            verify(message.visible);
            verify(message.text.includes("b.service"));
            verify(!message.text.includes("a.service"));

            message.actions[0].trigger();
            compare(fakeUnits.openKey, "system:b.service");
            compare(fakeApp.section, "services");
            message.actions[1].trigger();
            verify(!message.visible);
            lines.explanations = lines.recorded.like("explanations", {});
        }

        function test_theResultSaysWhatHappenedToTheSystem_data(): var {
            return [
                {
                    tag: "switch",
                    result: "ok",
                    mode: "switch",
                    stop: "",
                    text: "The new system is active."
                },
                {
                    tag: "boot",
                    result: "ok",
                    mode: "boot",
                    stop: "",
                    text: "The new system starts with the next boot."
                },
                {
                    tag: "not kept",
                    result: "cancelled",
                    mode: "guard",
                    stop: "went-back",
                    text: "The new system was not kept. The previous one runs again."
                },
                {
                    tag: "cancelled",
                    result: "cancelled",
                    mode: "switch",
                    stop: "",
                    text: "Cancelled."
                }
            ];
        }

        function test_theResultSaysWhatHappenedToTheSystem(data: var): void {
            fakeSystem.operation = "rebuild";
            fakeSystem.running = true;
            fakeSystem.last_mode = data.mode;
            fakeSystem.last_stop = data.stop;
            fakeSystem.running = false;
            fakeSystem.last_result = data.result;
            compare(findChild(page, "resultMessage").text, data.text);
            fakeSystem.last_result = "";
            fakeSystem.operation = "";
        }

        // Every seventh line wraps, so the heights the view assumes are wrong.
        function print_lines(prefix: string, count: int): void {
            for (let i = 0; i < count; i++)
                lines.insert(0, {
                    text: `${prefix} ${i}` + (i % 7 === 0 ? " " + "x".repeat(300) : ""),
                    html: "",
                    kind: "plain",
                    hidden: i % 11 === 3
                });
        }

        function run(prefix: string): void {
            fakeSystem.running = true;
            for (let burst = 0; burst < 8; burst++) {
                print_lines(`${prefix}-${burst}`, 15);
                wait(20);
            }
            fakeSystem.running = false;
        }

        function lineTop(index: int): real {
            const item = page.flickable.itemAtIndex(index);
            return item === null ? NaN : item.mapToItem(page.flickable, 0, 0).y;
        }

        function newestIsAtTheBottom(): bool {
            const newest = page.flickable.itemAtIndex(0);
            return newest !== null && Math.abs(lineTop(0) + newest.height - page.flickable.height) < 1;
        }

        function test_theViewStaysWithTheNewestLine(): void {
            run("second");
            tryVerify(() => newestIsAtTheBottom());
        }

        function test_aNewRunReturnsToTheNewestLine(): void {
            page.flickable.contentY -= 1500;
            verify(!page.flickable.following);
            run("second");
            tryVerify(() => newestIsAtTheBottom());
        }

        function test_theHeaderDoesNotEndFollowing_data(): var {
            return [
                {
                    tag: "short output",
                    count: 3
                },
                {
                    tag: "long output",
                    count: 300
                }
            ];
        }

        function test_theHeaderDoesNotEndFollowing(data: var): void {
            lines.clear();
            print_lines("run", data.count);
            tryVerify(() => newestIsAtTheBottom());
            fakeSystem.last_result = "ok";
            tryVerify(() => page.flickable.height < page.height);
            fakeSystem.last_result = "";
            tryCompare(page.flickable, "height", page.height);
            wait(50);
            verify(page.flickable.following);
            print_lines("more", 60);
            tryVerify(() => newestIsAtTheBottom());
        }

        function test_aRunAfterAnExplainedErrorIsFollowed(): void {
            const none = lines.recorded.like("explanations", {});
            const explained = lines.recorded.like("explanations", {
                run: {
                    key: "builder-failed",
                    lines: Array.from({
                        length: 25
                    }, (_, index) => `broken line ${index}`)
                }
            });

            for (let turn = 0; turn < 10; turn++) {
                fakeSystem.last_result = "failed";
                lines.explanations = explained;
                wait(turn * 3);
                verify(page.flickable.following, "after the error");
                fakeSystem.last_result = "";
                fakeSystem.running = true;
                lines.explanations = none;
                print_lines("again", 3);
                tryVerify(() => page.flickable.following && newestIsAtTheBottom());
                fakeSystem.running = false;
            }
        }

        function test_aCancelIsNoFailure(): void {
            fakeSystem.last_result = "failed";
            verify(page.resultText().startsWith("Failed."));
            fakeSystem.last_result = "cancelled";
            compare(page.resultText(), "Cancelled.");
            fakeSystem.last_result = "";
        }

        function test_theResultNamesWhatEnded(): void {
            fakeSystem.last_result = "ok";
            compare(page.resultText(), "The last operation finished.");
            fakeSystem.operation = "cleanup";
            fakeSystem.operation = "";
            compare(page.resultText(), "The cleanup finished.");
            fakeSystem.last_result = "";
        }

        function test_linesReadFurtherUpDoNotMove(): void {
            page.flickable.contentY -= 1500;
            wait(50);
            const list = page.flickable;
            const middle = list.indexAt(10, list.contentY + 200);
            const before = lineTop(middle);
            const added = 60;
            for (let burst = 0; burst < 6; burst++) {
                print_lines("later", added / 6);
                wait(20);
            }
            tryVerify(() => Math.abs(lineTop(middle + added) - before) < 1);
        }

        function test_scrollingBackFollowsAgain(): void {
            page.flickable.contentY -= 300;
            verify(!page.flickable.following);
            for (let turn = 0; turn < 20; turn++)
                mouseWheel(page.flickable, 100, 100, 0, -1200);
            tryVerify(() => page.flickable.following && newestIsAtTheBottom());
        }

        function test_theScrollBarStaysAndMovesTheOutput(): void {
            const bar = findChild(page, "consoleScrollBar");
            verify(bar.visible && bar.opacity === 1);
            verify(bar.position + bar.size > 0.99);
            mouseDrag(bar, bar.width / 2, bar.height - 5, 0, -200);
            verify(page.flickable.contentY < -1000);
            verify(!page.flickable.following);
        }

        function test_anErrorIsExplainedUntilTheNextRun(): void {
            const card = findChild(page, "errorExplanation");
            verify(!card.visible);
            lines.explanations = lines.recorded.like("explanations", {
                run: {
                    key: "syntax",
                    detail: "unexpected end of file"
                }
            });
            tryVerify(() => card.visible);
            verify(findChild(card, "explanationText").text.includes("unexpected end of file"));
            tryVerify(() => newestIsAtTheBottom());
            fakeSystem.running = true;
            verify(!card.visible);
            fakeSystem.running = false;
            lines.explanations = lines.recorded.like("explanations", {});
        }

        function test_filesInTheWayOfAHomeOfferBackups(): void {
            const message = findChild(page, "homeConflicts");
            verify(!message.visible);
            lines.conflicts = {
                files: ["/home/alice/.bashrc", "/home/alice/<b>.profile"],
                links: [],
                backups: []
            };
            verify(message.visible);
            verify(message.text.includes("/home/alice/.bashrc"));
            verify(!message.text.includes("<b>"));
            verify(message.actions[0].visible);
            message.actions[0].trigger();
            compare(lines.retries, 1);

            fakeSystem.running = true;
            verify(!message.visible);
            fakeSystem.running = false;
        }

        function test_anExistingBackupOffersNoRetry(): void {
            const message = findChild(page, "homeConflicts");
            lines.conflicts = {
                files: ["/home/alice/.bashrc"],
                links: [],
                backups: ["/home/alice/.profile.backup"]
            };
            verify(message.text.includes("/home/alice/.profile.backup"));
            verify(!message.text.includes("/home/alice/.bashrc"));
            verify(!message.actions[0].visible);
        }

        function test_aLinkInTheWayOffersNoRetry(): void {
            const message = findChild(page, "homeConflicts");
            lines.conflicts = {
                files: ["/home/alice/.bashrc"],
                links: ["/home/alice/.zshrc"],
                backups: []
            };
            verify(message.text.includes("/home/alice/.zshrc"));
            verify(!message.text.includes("/home/alice/.bashrc"));
            verify(!message.actions[0].visible);
        }

        function test_aLongListIsCut(): void {
            lines.conflicts = {
                files: Array.from({
                    length: 12
                }, (_, index) => `/home/alice/file-${index}`),
                links: [],
                backups: []
            };
            const text = findChild(page, "homeConflicts").text;
            verify(text.includes("file-9"));
            verify(!text.includes("file-10"));
            verify(text.includes("2 more are in the output below."));
        }

        name: "LogPage"
        when: windowShown
    }
}
