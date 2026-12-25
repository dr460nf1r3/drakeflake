import QtQuick
import QtTest

import "recorded.js" as Recorded

// Stands for a Rust model. The tests fail when it differs from the recording in tests/recorded.
QtObject {
    id: root

    // The type of the model, such as `CheckupModel`.
    required property string of
    // The members that only the tests use.
    property list<string> helpers: []
    // What is compared. A fake with rows has to be a ListModel, so it holds this one.
    property QtObject fake: root
    readonly property QtObject recording: QtObject {
        id: recording

        readonly property var model: Recorded.read(root.of)
        property var differences: []
        // No test runs yet while the fakes are made, so nothing can fail.
        property bool isReady: false
        readonly property ListModel empty: ListModel {
        }
        readonly property TestCase test: TestCase {
            function test_the_fake_has_the_interface_of_the_model(): void {
                compare(recording.differences.concat(recording.compareMembers()).join("\n"), "", root.of);
            }

            name: "FakeModel"
        }

        function expect(member: string, value: var): void {
            const found = Recorded.differences(recording.shapeOf(member), value, root.of + "." + member);
            recording.differences.push(...found);
            if (recording.isReady && found.length > 0)
                recording.test.fail(found.join("\n"));
        }

        function shapeOf(member: string): var {
            const examples = {
                string: [""],
                bool: [false],
                int: [0],
                real: [0]
            };
            return Recorded.shapeOf(recording.model.examples[member] ?? examples[recording.model.properties[member]] ?? []);
        }

        function compareMembers(): var {
            const inherited = root.fake === root ? ["of", "helpers", "fake", "recording", "like"] : Object.keys(recording.empty).concat("recorded");
            const names = Object.keys(root.fake).filter(name => name !== "objectName" && !inherited.includes(name) && !(name.endsWith("Changed") && name.slice(0, -7) in root.fake));
            const gone = root.helpers.filter(name => !names.includes(name)).map(name => name + " is no member");
            return gone.concat(...names.map(name => recording.compareMember(name)));
        }

        function compareMember(name: string): var {
            const model = recording.model;
            const value = root.fake[name];
            const isKnown = name in model.properties || name in model.slots || name in model.signals;
            if (root.helpers.includes(name) || !isKnown)
                return root.helpers.includes(name) === isKnown ? [name + (isKnown ? " is no helper" : " is unknown")] : [];
            if (name in model.properties)
                return Recorded.differences(recording.shapeOf(name), value, name);
            if (name in model.signals)
                return typeof value?.connect === "function" ? [] : [name + " is a signal"];
            const takes = model.slots[name].takes;
            return typeof value === "function" && value.length === takes.length ? [] : [name + " takes (" + takes.join(", ") + ")"];
        }
    }

    // `value` as the model answers `member`, with an empty value for each key that is left out.
    function like(member: string, value: var): var {
        recording.expect(member, value);
        return Recorded.completed(recording.shapeOf(member), value);
    }

    Component.onCompleted: {
        recording.isReady = true;
        for (const name of Object.keys(recording.model.examples)) {
            if (!(name in recording.model.properties) || !(name in root.fake))
                continue;
            const check = () => recording.expect(name, root.fake[name]);
            root.fake[name + "Changed"].connect(check);
            // A QtObject in place of JSON has values that change one by one.
            for (const key of Object.keys(root.fake[name] ?? {}))
                root.fake[name][key + "Changed"]?.connect(check);
        }
    }
}
