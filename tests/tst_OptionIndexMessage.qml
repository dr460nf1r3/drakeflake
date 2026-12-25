import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 600
    height: 400

    FakeApp {
        id: fakeApp

        property int reloads: 0

        systemModel: FakeModel {
            property string target_error: ""

            function reload(): void {
                fakeApp.reloads++;
            }

            of: "SystemModel"
        }
    }

    FakeModel {
        id: fakeOptions

        property int size: 0
        property string error: ""

        of: "OptionModel"
    }

    Component {
        id: indexComponent

        OptionIndexMessage {
            width: root.width
            app: fakeApp
            options: fakeOptions
        }
    }

    Component {
        id: systemComponent

        NoSystemMessage {
            width: root.width
            app: fakeApp
        }
    }

    TestCase {
        function init(): void {
            fakeOptions.size = 0;
            fakeOptions.error = "";
            fakeApp.systemModel.target_error = "";
        }

        function test_aFailedLoadStopsWaitingAndOffersAnotherTry(): void {
            const message = createTemporaryObject(indexComponent, root);
            verify(message.visible && message.busy);
            verify(!message.helpfulAction.enabled);

            fakeOptions.error = "attribute <b>x</b> missing";
            verify(!message.busy);
            verify(message.explanation.includes("&lt;b&gt;"), message.explanation);
            message.helpfulAction.trigger();
            compare(fakeApp.reloads, 1);

            fakeOptions.size = 5;
            verify(!message.visible);
        }

        function test_onlyTheMissingSystemIsNamed(): void {
            fakeApp.systemModel.target_error = "no flake.nix";
            verify(!createTemporaryObject(indexComponent, root).visible);
            const message = createTemporaryObject(systemComponent, root);
            verify(message.visible);
            message.helpfulAction.trigger();
            compare(fakeApp.shownOf("settings"), ["system"]);
        }

        name: "OptionIndexMessage"
        when: windowShown
    }
}
