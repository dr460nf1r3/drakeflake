import QtQuick
import QtTest

import "../src/qml/pages/changes"

Item {
    id: root

    width: 600
    height: 400

    Component {
        id: rowComponent

        StagedRow {
            width: root.width
            key: "option:a.names"
            kind: "option"
            name: "services.openssh.settings.PermitRootLogin"
            change_type: "set"
            before: ""
            after: "audio"
            check: ""
            check_message: ""
            priority: ""
            mode: "typed"
            host: ""
            note: ""
            specialisation: ""
            user: ""
            adds: false
        }
    }

    TestCase {
        function test_anAddedItemIsNotCalledAValue_data(): var {
            return [
                {
                    adds: true,
                    before: "",
                    text: "Add audio"
                },
                {
                    adds: true,
                    before: "video",
                    text: "Add audio (was video)"
                },
                {
                    adds: false,
                    before: "",
                    text: "Set to audio"
                },
                {
                    adds: false,
                    before: "video",
                    text: "video  →  audio"
                }
            ];
        }

        function test_anAddedItemIsNotCalledAValue(data: var): void {
            const row = createTemporaryObject(rowComponent, root, {
                adds: data.adds,
                before: data.before
            });
            compare(findChild(row, "stagedChangeValue").text, data.text);
        }

        name: "StagedRow"
        when: windowShown
    }
}
