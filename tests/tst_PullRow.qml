import QtQuick
import QtTest

import "../src/qml/pages/pulls"
import "../src/qml/pages/pulls/status.js" as Status

Item {
    id: root

    width: 800
    height: 600

    Component {
        id: rowComponent

        PullRow {
            width: 600
            busy: false
            canRebuild: true
        }
    }

    SignalSpy {
        id: updateSpy

        signalName: "updateRequested"
    }

    TestCase {
        function step(name: string, reached: bool, branch: string): var {
            return {
                step: name,
                branch: branch,
                reached: reached,
                at: 1577836800
            };
        }

        function pull(state: string, steps: var, note: var): var {
            return {
                input: "nixpkgs",
                repo: "NixOS/nixpkgs",
                name: "nixpkgs",
                number: 605218,
                title: "<b>firefox</b>",
                url: "https://github.com/NixOS/nixpkgs/pull/605218",
                state: state,
                checked_at: 1577836800,
                steps: steps,
                note: note,
                done: false,
                unchecked: false,
                waits_for_update: false
            };
        }

        function test_status_data(): var {
            const merged = step("merged", true, "");
            const reached = step("channel", true, "nixos-unstable");
            const pinned = {
                kind: "pinned"
            };
            return [
                {
                    tag: "open",
                    pull: pull("open", [], null),
                    text: "Open, not merged yet."
                },
                {
                    tag: "open for another release",
                    pull: pull("open", [], {
                        kind: "other-branch",
                        base: "release-26.05",
                        follows: "nixos-unstable"
                    }),
                    text: "It goes to the branch release-26.05, but the input nixpkgs follows nixos-unstable. An update does not bring it."
                },
                {
                    tag: "closed",
                    pull: pull("closed", [], null),
                    text: "Closed without a merge."
                },
                {
                    tag: "staging",
                    pull: pull("merged", [merged, step("main", false, "master"), step("channel", false, "nixos-unstable"), step("lock", false, "")], null),
                    text: "Merged. Waiting for master."
                },
                {
                    tag: "in the channel",
                    pull: pull("merged", [merged, reached, step("lock", false, "")], null),
                    text: "Your next update of nixpkgs brings it."
                },
                {
                    tag: "in the lock",
                    pull: pull("merged", [merged, reached, step("lock", true, ""), step("running", false, "")], null),
                    text: "Your flake.lock has it. Your next rebuild brings it."
                },
                {
                    tag: "in the lock of another host",
                    pull: pull("merged", [merged, reached, step("lock", true, "")], null),
                    text: "Your flake.lock has it."
                },
                {
                    tag: "running",
                    pull: pull("merged", [merged, reached, step("lock", true, ""), step("running", true, "")], null),
                    text: "The running system has it."
                },
                {
                    tag: "pinned",
                    pull: pull("merged", [merged, step("lock", false, "")], pinned),
                    text: "The input nixpkgs is pinned to a fixed revision. An update does not bring it."
                },
                {
                    tag: "pinned to a revision that has it",
                    pull: pull("merged", [merged, step("lock", true, "")], pinned),
                    text: "Your flake.lock has it."
                },
                {
                    tag: "input gone",
                    pull: pull("merged", [], {
                        kind: "no-input"
                    }),
                    text: "This flake has no input “nixpkgs” for NixOS/nixpkgs anymore."
                }
            ];
        }

        function test_status(data: var): void {
            compare(Status.text(data.pull), data.text);
        }

        function test_anUncheckedLockPromisesNothing(): void {
            const entry = pull("merged", [step("merged", true, ""), step("lock", false, "")], null);
            entry.unchecked = true;
            compare(Status.text(entry), "The current flake.lock is not checked yet.");
        }

        function test_offersTheNextAction(): void {
            const waiting = pull("merged", [step("merged", true, ""), step("lock", false, "")], null);
            waiting.waits_for_update = true;
            const row = createTemporaryObject(rowComponent, root, {
                pull: waiting
            });
            const update = findChild(row, "pullUpdate");
            const rebuild = findChild(row, "pullRebuild");
            updateSpy.target = row;
            verify(update.visible && !rebuild.visible);
            compare(update.text, "Update nixpkgs");
            update.clicked();
            compare(updateSpy.count, 1);

            row.pull = pull("merged", [step("merged", true, ""), step("lock", true, ""), step("running", false, "")], null);
            verify(!update.visible && rebuild.visible);
            row.canRebuild = false;
            verify(!rebuild.visible);
        }

        function test_theTitleIsPlainText(): void {
            const row = createTemporaryObject(rowComponent, root, {
                pull: pull("open", [], null)
            });
            const title = findChild(row, "pullTitle");
            compare(title.textFormat, Text.PlainText);
            compare(title.text, "<b>firefox</b>");
        }

        function test_theTrailNamesEachStep(): void {
            const row = createTemporaryObject(rowComponent, root, {
                pull: pull("merged", [step("merged", true, ""), step("channel", false, "nixos-unstable")], null)
            });
            const labels = [];
            const walk = item => {
                if (item.objectName === "pullStep")
                    labels.push(item.Accessible.name);
                for (const child of item.children)
                    walk(child);
            };
            walk(row);
            compare(labels, ["Merged, reached", "nixos-unstable, not reached"]);
        }

        function test_aPackageCanBeTakenUntilTheLockHasIt(): void {
            const row = createTemporaryObject(rowComponent, root, {
                pull: pull("open", [], null)
            });
            const back = findChild(row, "pullSwitch");
            verify(row.canTake && !back.visible);

            row.packages = ["firefox"];
            compare(findChild(row, "pullPackages").text, "used for firefox");
            verify(!back.visible);

            row.pull = pull("merged", [step("merged", true, ""), step("lock", true, "")], null);
            verify(!row.canTake && back.visible);
        }

        function test_onlyNixpkgsHasPackagesToTake(): void {
            const other = pull("open", [], null);
            other.repo = "nix-community/home-manager";
            const row = createTemporaryObject(rowComponent, root, {
                pull: other
            });
            verify(!row.canTake);
            row.pull = pull("closed", [], null);
            verify(!row.canTake);
        }

        name: "PullRow"
        when: windowShown
    }
}
