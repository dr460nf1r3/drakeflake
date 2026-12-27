import QtQuick
import QtTest

import "../src/qml/pages/configured"

Item {
    id: root

    width: 800
    height: 600

    FakeModel {
        id: fakeChanges

        property int revision: 0
        property string state: ""

        function option_state(name: string): string {
            return fakeChanges.state;
        }

        of: "ChangeModel"
        helpers: ["state"]
    }

    Component {
        id: rowComponent

        ConfiguredRow {
            width: 600
        }
    }

    SignalSpy {
        id: openedSpy

        signalName: "opened"
    }

    TestCase {
        function rowWith(name: string, prefix: string, state: string): var {
            fakeChanges.state = state;
            return createTemporaryObject(rowComponent, root, {
                index: 0,
                name: name,
                summary: "",
                value: "true",
                defined_in: "",
                read_only: false,
                has_entries: false,
                prefix: prefix,
                changes: fakeChanges
            });
        }

        function test_prefixIsStripped(): void {
            const row = rowWith("home-manager.users.alice.programs.git.enable", "home-manager.users.alice.", "");
            compare(findNamed(row, "configuredName").name, "programs.git.enable");
        }

        function test_withoutPrefixTheFullNameShows(): void {
            const row = rowWith("services.openssh.enable", "", "");
            compare(findNamed(row, "configuredName").name, "services.openssh.enable");
        }

        function test_stagedStateComesFromTheChanges(): void {
            compare(rowWith("a.b", "", "set").stagedState, "set");
            compare(rowWith("a.b", "", "").stagedState, "");
        }

        function findNamed(item: var, name: string): var {
            if (item.objectName === name)
                return item;
            for (const child of item.children) {
                const found = findNamed(child, name);
                if (found)
                    return found;
            }
            return null;
        }

        function test_readOnlyOptionsAreTagged(): void {
            const row = rowWith("system.stateVersion", "", "");
            const tag = findNamed(row, "readOnlyTag");
            verify(!!tag);
            verify(!tag.visible);
            row.read_only = true;
            verify(tag.visible);
        }

        function test_aDescribedRowShowsItsTextAndType(): void {
            const row = rowWith("a.b", "", "");
            row.summary = "Whether to enable git.";
            row.typeText = "boolean";
            verify(!findNamed(row, "configuredSummary").visible && !findNamed(row, "configuredType").visible);
            row.described = true;
            compare(findNamed(row, "configuredSummary").text, "Whether to enable git.");
            verify(findNamed(row, "configuredSummary").visible && findNamed(row, "configuredType").visible);
        }

        function test_clickOpensTheFullName(): void {
            const row = rowWith("home-manager.users.alice.programs.git.enable", "home-manager.users.alice.", "");
            openedSpy.target = row;
            openedSpy.clear();
            row.clicked();
            compare(openedSpy.count, 1);
            compare(openedSpy.signalArguments[0][0], "home-manager.users.alice.programs.git.enable");
        }

        name: "ConfiguredRowTests"
        when: windowShown
    }
}
