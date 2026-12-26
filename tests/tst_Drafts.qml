import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    FakeModel {
        id: fakeChanges

        property int revision: 0
        property var saved: ({})
        property var calls: []
        property string refusal: ""

        function setting(name: string, specialisation: string): var {
            return fakeChanges.like("setting", fakeChanges.saved[specialisation + name] ?? {});
        }

        // Rust answers with the items that others set. Here they are always `wheel`.
        function field_start(name: string, specialisation: string, about: var): var {
            const adds = about.priority !== "force";
            return fakeChanges.like("field_start", {
                text: adds ? "" : about.current,
                adds: adds,
                others: about.current.length > 0 ? ["wheel"] : [],
                byWords: false
            });
        }

        function validate(type: string, input: string, mode: string): string {
            return type === "int" && isNaN(input) ? "not a number" : "";
        }

        function stage_setting(name: string, type: string, input: string, settings: var): string {
            fakeChanges.calls.push([name, type, input, settings]);
            return fakeChanges.refusal;
        }

        of: "ChangeModel"
        helpers: ["saved", "calls", "refusal"]
    }

    Component {
        id: draftsComponent

        Drafts {
            changes: fakeChanges
            target: "/flake#alpha"
        }
    }

    Component {
        id: watcherComponent

        QtObject {
            required property var drafts
            required property string name
            readonly property var draft: drafts.of(name, "")
            property int changes: 0

            onDraftChanged: changes++
        }
    }

    TestCase {
        id: testCase

        property var drafts: null

        function init(): void {
            fakeChanges.saved = {};
            fakeChanges.calls = [];
            fakeChanges.refusal = "";
            testCase.drafts = createTemporaryObject(draftsComponent, root);
        }

        function type(name: string, specialisation: string, text: string): var {
            const shown = testCase.drafts.of(name, specialisation) ?? testCase.drafts.saved(name, specialisation, {}, "");
            testCase.drafts.edit(shown, {
                text: text
            });
            return testCase.drafts.of(name, specialisation);
        }

        function names(): var {
            return testCase.drafts.all.map(draft => draft.specialisation + draft.name);
        }

        function test_aFieldStartsFromWhatIsSaved(): void {
            compare(testCase.drafts.saved("a.b", "", {}, "wheel"), {
                name: "a.b",
                specialisation: "",
                text: "",
                mode: "typed",
                priority: "",
                host: ""
            });

            fakeChanges.saved = {
                "a.b": {
                    state: "managed",
                    input: "x",
                    settings: {
                        mode: "expression",
                        priority: "force",
                        host: "beta"
                    }
                }
            };
            const typed = type("a.b", "", "y");
            compare([typed.text, typed.mode, typed.priority, typed.host], ["y", "expression", "force", "beta"]);
        }

        function test_aResetStartsAsIfNothingWasSaved(): void {
            fakeChanges.saved = {
                "a.b": {
                    state: "reset",
                    input: "gone",
                    settings: {}
                }
            };
            compare(testCase.drafts.saved("a.b", "", {}, "wheel").text, "");
        }

        function test_aNewPriorityKeepsTypedItems_data(): var {
            return [
                {
                    tag: "nothing typed, replacing",
                    text: "",
                    from: "",
                    to: "force",
                    then: "wheel"
                },
                {
                    tag: "nothing typed, adding",
                    text: "wheel",
                    from: "force",
                    to: "",
                    then: ""
                },
                {
                    tag: "typed, replacing",
                    text: "audio\nvideo",
                    from: "",
                    to: "force",
                    then: "wheel\naudio\nvideo"
                },
                {
                    tag: "typed, adding",
                    text: "wheel\naudio",
                    from: "force",
                    to: "",
                    then: "audio"
                },
                {
                    tag: "typed, still adding",
                    text: "audio",
                    from: "",
                    to: "before",
                    then: undefined
                }
            ];
        }

        function test_aNewPriorityKeepsTypedItems(data: var): void {
            const shown = Object.assign(testCase.drafts.saved("a.b", "", {}, "wheel"), {
                text: data.text,
                priority: data.from
            });
            const change = testCase.drafts.prioritised(shown, {}, "wheel", data.to);
            compare(change.priority, data.to);
            compare(change.text, data.then);

            shown.mode = "expression";
            compare(testCase.drafts.prioritised(shown, {}, "wheel", data.to).text, undefined);
        }

        function test_theSavedTextTypedAgainIsStillADraft(): void {
            type("a.b", "", "x");
            type("a.b", "", "");
            compare(testCase.drafts.of("a.b", "").text, "");
        }

        function test_aDraftStaysThroughAReload(): void {
            const draft = type("a.b", "", "x");
            fakeChanges.revision++;
            compare(testCase.drafts.of("a.b", ""), draft);
        }

        function test_everyTargetKeepsItsOwn(): void {
            type("a.b", "", "x");
            testCase.drafts.target = "/flake#beta";
            compare(testCase.drafts.all, []);
            type("a.c", "", "y");
            testCase.drafts.target = "/flake#alpha";
            compare(names(), ["a.b"]);
        }

        function test_aDraftIsDroppedAlone(): void {
            const draft = type("a.b", "", "x");
            type("a.b", "gaming", "y");
            testCase.drafts.drop(draft);
            compare(names(), ["gaminga.b"]);
        }

        function test_draftsOfAnEntry(): void {
            for (const name of ["users.bob", "users.bob.uid", "users.bobby.uid", "users"])
                type(name, "", "x");
            type("users.bob.uid", "gaming", "x");
            compare(testCase.drafts.below("users.bob").map(draft => draft.specialisation + draft.name), ["users.bob", "users.bob.uid", "gamingusers.bob.uid"]);
        }

        function test_aDraftMovesToAnotherScope(): void {
            testCase.drafts.move(type("a.b", "", "x"), "gaming", "");
            compare(names(), ["gaminga.b"]);
            testCase.drafts.move(testCase.drafts.of("a.b", "gaming"), "", "beta");
            compare(names(), ["a.b"]);
            testCase.drafts.move(testCase.drafts.of("a.b", ""), "", "");
            compare(testCase.drafts.of("a.b", "").host, "");
        }

        function test_aScopeWithADraftOfItsOwnKeepsIt(): void {
            type("a.b", "gaming", "inner");
            testCase.drafts.move(type("a.b", "", "general"), "gaming", "beta");
            compare(testCase.drafts.of("a.b", "").text, "general");
            const inner = testCase.drafts.of("a.b", "gaming");
            compare([inner.text, inner.host], ["inner", ""]);
        }

        function test_stagingEndsTheDraft(): void {
            const draft = type("a.b", "gaming", "x");
            fakeChanges.refusal = "refused";
            compare(testCase.drafts.stage(draft, "string"), "refused");
            compare(names(), ["gaminga.b"]);

            fakeChanges.refusal = "";
            compare(testCase.drafts.stage(draft, "string"), "");
            compare(names(), []);
            compare(fakeChanges.calls.pop(), ["a.b", "string", "x",
                {
                    mode: "typed",
                    priority: "",
                    host: "",
                    specialisation: "gaming"
                }
            ]);
        }

        function test_severalAreStagedTogetherOrNotAtAll(): void {
            type("a.uid", "", "x");
            type("a.name", "", "y");
            const typeOf = name => name === "a.uid" ? "int" : "string";
            compare(testCase.drafts.stageAll(testCase.drafts.below("a"), typeOf), {
                "a.uid": "not a number"
            });
            compare(fakeChanges.calls, []);
            compare(names(), ["a.uid", "a.name"]);

            type("a.uid", "", "7");
            compare(testCase.drafts.stageAll(testCase.drafts.below("a"), typeOf), {});
            compare(fakeChanges.calls.length, 2);
            compare(names(), []);
        }

        function test_aWrittenDraftEndsUnlessItWasTypedSince(): void {
            const sent = type("a.b", "", "x");
            type("a.b", "", "newer");
            testCase.drafts.written(sent);
            compare(testCase.drafts.of("a.b", "").text, "newer");
            type("a.b", "", "x");
            testCase.drafts.written(sent);
            compare(names(), []);
        }

        function test_aCustomisedPackageIsADraftWhileSomethingIsUnstaged(): void {
            testCase.drafts.keepCustomised("waybar", "{}");
            compare(testCase.drafts.customised("waybar"), "{}");
            compare(names(), ["waybar"]);
            compare(testCase.drafts.of("waybar", ""), null);
            testCase.drafts.keepCustomised("waybar", "");
            compare(testCase.drafts.customised("waybar"), "");
            compare(names(), []);
        }

        function test_typingReachesOnlyItsOwnField(): void {
            type("a.b", "", "x");
            type("a.c", "", "x");
            const watcher = createTemporaryObject(watcherComponent, root, {
                drafts: testCase.drafts,
                name: "a.c"
            });
            watcher.changes = 0;
            type("a.b", "", "xy");
            compare(watcher.changes, 0);
            type("a.c", "", "xy");
            compare(watcher.changes, 1);
        }

        name: "Drafts"
        when: windowShown
    }
}
