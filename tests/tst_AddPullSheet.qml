import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages/pulls"

Item {
    id: root

    width: 1100
    height: 900

    FakeModel {
        id: fakePulls

        property bool adding: false
        property string add_error: ""
        property var inputs: fakePulls.like("inputs", [
            {
                name: "nixpkgs",
                repo: "NixOS/nixpkgs"
            }
        ])
        property var offered: ["nixpkgs"]
        property var calls: []
        property int cancelled: 0

        function inputs_for(text: string): var {
            return fakePulls.like("inputs_for", fakePulls.offered);
        }

        function forget_add_error(): void {
            fakePulls.add_error = "";
        }

        function add(text: string, input: string): void {
            fakePulls.calls = fakePulls.calls.concat([[text, input]]);
            fakePulls.adding = true;
        }

        function cancel_add(): void {
            fakePulls.cancelled += 1;
        }

        of: "PullsModel"
        helpers: ["offered", "calls", "cancelled"]
    }

    Component {
        id: sheetComponent

        AddPullSheet {
            pulls: fakePulls
        }
    }

    TestCase {
        function init(): void {
            fakePulls.adding = false;
            fakePulls.add_error = "";
            fakePulls.offered = ["nixpkgs"];
            fakePulls.calls = [];
            fakePulls.cancelled = 0;
        }

        function opened(text: string): var {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.show();
            tryCompare(sheet, "opened", true);
            findChild(sheet.contentItem, "addPullField").text = text;
            return sheet;
        }

        function test_closesOnceTheEntryIsThere(): void {
            const sheet = opened("605218");
            sheet.submit();
            compare(fakePulls.calls, [["605218", ""]]);
            verify(sheet.opened);
            fakePulls.adding = false;
            tryCompare(sheet, "opened", false);
        }

        function test_cancelStopsTheRequest(): void {
            const sheet = opened("605218");
            sheet.submit();
            compare(fakePulls.cancelled, 0);
            mouseClick(sheet.standardButton(Kirigami.Dialog.Cancel));
            tryCompare(sheet, "opened", false);
            tryCompare(fakePulls, "cancelled", 1);
        }

        function test_staysOpenWithTheReason(): void {
            const sheet = opened("605218");
            sheet.submit();
            fakePulls.add_error = "GitHub does not know this pull request.";
            fakePulls.adding = false;
            verify(sheet.opened);
            verify(findChild(sheet.contentItem, "addPullError").visible);
        }

        function test_asksBetweenInputsOfOneRepository(): void {
            fakePulls.offered = ["nixpkgs", "nixpkgs-stable"];
            const sheet = opened("605218");
            const picker = findChild(sheet.contentItem, "addPullInput");
            compare(picker.currentLabel, "nixpkgs");
            picker.picked("nixpkgs-stable");
            sheet.submit();
            compare(fakePulls.calls, [["605218", "nixpkgs-stable"]]);
        }

        function test_nothingIsSentTwiceOrEmpty(): void {
            const sheet = opened("  ");
            sheet.submit();
            compare(fakePulls.calls.length, 0);
            findChild(sheet.contentItem, "addPullField").text = "1";
            sheet.submit();
            sheet.submit();
            compare(fakePulls.calls.length, 1);
        }

        name: "AddPullSheet"
        when: windowShown
    }
}
