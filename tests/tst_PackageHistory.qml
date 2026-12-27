import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages/generations"

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 800
    height: 600

    FakeModel {
        id: fakeModel

        property bool timeline_loading: false
        property string timeline_error: ""

        function load_timeline(): void {
        }

        function package_history(query: string): var {
            const step = (id, before, after, oldest) => ({
                        id: id,
                        date: 1766480000,
                        before: before,
                        after: after,
                        oldest: oldest
                    });
            return fakeModel.like("package_history", query === "" || fakeModel.timeline_error !== "" ? {
                matches: 0,
                rows: []
            } : {
                matches: 200,
                rows: [
                    {
                        name: "firefox",
                        now: "",
                        steps: [step(9, "141.0", "", false), step(8, "140.0", "141.0", false), step(7, "", "140.0", false), step(1, "", "139.0", true)]
                    }
                ]
            });
        }

        of: "GenerationsModel"
    }

    FakeApp {
        id: fakeApp

        generationsModel: fakeModel
    }

    Component {
        id: pageComponent

        PackageHistoryPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    Component {
        id: sheetComponent

        DeleteSheet {
        }
    }

    SignalSpy {
        id: confirmedSpy

        signalName: "confirmed"
    }

    TestCase {
        function texts(item: Item, name: string): var {
            let found = item.objectName === name ? [item.text] : [];
            for (const child of item.children)
                found = found.concat(texts(child, name));
            return found;
        }

        function test_theSearchHasTheFocus(): void {
            const page = createTemporaryObject(pageComponent, root);
            tryVerify(() => findChild(page, "packageHistorySearch").activeFocus);
        }

        function test_everyKindOfChangeIsNamed(): void {
            const page = createTemporaryObject(pageComponent, root);
            const list = findChild(page, "packageHistoryList");
            verify(findChild(page, "packageHistoryHint").visible);

            page.query = "fire";
            tryCompare(list, "count", 1);
            compare(texts(list.itemAtIndex(0), "historyStep"), ["removed, was 141.0", "140.0 → 141.0", "added, 140.0", "139.0 (oldest generation)"]);
            compare(texts(list.itemAtIndex(0), "historyNow"), ["not in the newest generation"]);
            verify(findChild(page, "packageHistorySummary").visible);
            verify(!findChild(page, "packageHistoryHint").visible);
        }

        function test_aFailedReadDoesNotSayThatNothingWasFound(): void {
            const page = createTemporaryObject(pageComponent, root);
            fakeModel.timeline_error = "no profile";
            page.query = "fire";
            verify(!findChild(page, "packageHistoryHint").visible);
            fakeModel.timeline_error = "";
        }

        function test_onlyTheDeleteButtonDeletes(): void {
            const sheet = createTemporaryObject(sheetComponent, root);
            confirmedSpy.target = sheet;
            sheet.show({
                id: 41,
                date: 1766480000
            });
            tryCompare(sheet, "opened", true);
            keyClick(Qt.Key_Return);
            compare(confirmedSpy.count, 0);

            sheet.customFooterActions[0].trigger();
            compare(confirmedSpy.count, 1);
            compare(confirmedSpy.signalArguments[0][0], 41);
            tryCompare(sheet, "visible", false);
        }

        name: "PackageHistory"
        when: windowShown
    }
}
