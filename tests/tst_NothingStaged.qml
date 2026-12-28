import QtQuick
import QtTest

import "../src/qml/pages/changes"

Item {
    id: root

    width: 600
    height: 400

    FakeApp {
        id: fakeApp

        systemModel: FakeModel {
            id: fakeSystem

            property var capabilities: fakeSystem.like("capabilities", {
                rebuild: ["build", "test", "guard", "switch", "boot"]
            })
            property bool running: false
            property string unapplied: ""
            property string tried_mode: ""
            property string rebuilt: ""

            function rebuild(mode: string): string {
                fakeSystem.rebuilt = mode;
                return "";
            }

            of: "SystemModel"
            helpers: ["rebuilt"]
        }
    }

    Component {
        id: placeholderComponent

        NothingStaged {
            app: fakeApp
            width: root.width
        }
    }

    TestCase {
        function test_aRefusedTryIsOfferedAgainAsItWasChosen_data(): var {
            return [
                {
                    tag: "nothing tried",
                    tried: "",
                    mode: "switch"
                },
                {
                    tag: "next boot",
                    tried: "boot",
                    mode: "boot"
                },
                {
                    tag: "until reboot",
                    tried: "test",
                    mode: "test"
                },
                {
                    tag: "no longer possible",
                    tried: "vm",
                    mode: "switch"
                }
            ];
        }

        function test_aRefusedTryIsOfferedAgainAsItWasChosen(data: var): void {
            const placeholder = createTemporaryObject(placeholderComponent, root);
            const usual = placeholder.helpfulAction.text;
            fakeSystem.unapplied = "cancelled";
            fakeSystem.tried_mode = data.tried;
            compare(placeholder.helpfulAction.text === usual, data.mode === "switch");
            placeholder.helpfulAction.trigger();
            compare(fakeSystem.rebuilt, data.mode);
            fakeSystem.tried_mode = "";
        }

        name: "NothingStaged"
        when: windowShown
    }
}
