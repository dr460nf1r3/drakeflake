import QtQuick
import QtTest

import "../src/qml/main"

Item {
    id: root

    FakeApp {
        id: fakeApp

        property int hidden: 0

        function hidePassiveNotification(): void {
            fakeApp.hidden++;
        }

        tour: ({
                active: false
            })

        changeModel: FakeModel {
            property int count: 0

            of: "ChangeModel"
        }
    }

    Component {
        id: noticeComponent

        StagedNotice {
            app: fakeApp
        }
    }

    TestCase {
        function init(): void {
            fakeApp.changeModel.count = 0;
            fakeApp.shown = [];
            fakeApp.hidden = 0;
            fakeApp.section = "packages";
            createTemporaryObject(noticeComponent, root);
        }

        function test_severalChangesInARowShareOneNotice(): void {
            fakeApp.changeModel.count = 1;
            fakeApp.changeModel.count = 2;
            compare(fakeApp.shownOf("notice").length, 1);
        }

        function test_onlyMoreChangesElsewhereAreAnnounced(): void {
            fakeApp.section = "changes";
            fakeApp.changeModel.count = 3;
            fakeApp.section = "packages";
            fakeApp.changeModel.count = 2;
            compare(fakeApp.shownOf("notice").length, 0);
            fakeApp.changeModel.count = 3;
            compare(fakeApp.shownOf("notice").length, 1);
        }

        function test_theNoticeGoesOnTheChangesPage(): void {
            fakeApp.changeModel.count = 1;
            fakeApp.section = "options";
            compare(fakeApp.hidden, 0);
            fakeApp.section = "changes";
            compare(fakeApp.hidden, 1);
            fakeApp.section = "packages";
            fakeApp.section = "changes";
            compare(fakeApp.hidden, 1);
        }

        name: "StagedNotice"
        when: windowShown
    }
}
