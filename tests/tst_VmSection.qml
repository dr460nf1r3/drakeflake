import QtQuick
import QtTest

import "../src/qml/pages/actions"

Item {
    id: root

    width: 700
    height: 300

    Component {
        id: sectionComponent

        VmSection {
            width: 600
            hosts: ["alpha", "beta"]
            ownHost: "alpha"
            busy: false
        }
    }

    SignalSpy {
        id: spy

        signalName: "startRequested"
    }

    TestCase {
        function section(properties: var): var {
            const item = createTemporaryObject(sectionComponent, root, properties);
            verify(item !== null);
            spy.target = item;
            spy.clear();
            return item;
        }

        function test_theChosenHostIsStarted(): void {
            const item = section({});
            findChild(item, "vmStart").clicked();
            compare(spy.signalArguments[0][0], "alpha");
            findChild(item, "vmHost").picked("beta");
            findChild(item, "vmStart").clicked();
            compare(spy.signalArguments[1][0], "beta");
        }

        function test_aHostOfThePreviousTargetIsNotStarted(): void {
            const item = section({});
            findChild(item, "vmHost").picked("beta");
            item.hosts = ["gamma"];
            item.ownHost = "gamma";
            findChild(item, "vmStart").clicked();
            compare(spy.signalArguments[0][0], "gamma");
        }

        function test_oneHostNeedsNoPicker(): void {
            verify(!findChild(section({
                hosts: ["alpha"]
            }), "vmHost").visible);
        }

        function test_aRunningOperationBlocksTheStart(): void {
            verify(!findChild(section({
                busy: true
            }), "vmStart").enabled);
        }

        name: "VmSection"
        when: windowShown
    }
}
