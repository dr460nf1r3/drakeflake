import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 500
    height: 400

    FakeApp {
        id: fakeApp

        optionModel: FakeModel {
            id: options

            property int revision: 0
            property var found: []

            function related(query: string, count: int): var {
                return options.like("related", options.found.slice(0, count));
            }

            of: "OptionModel"
            helpers: ["found"]
        }
    }

    Component {
        id: hitsComponent

        RelatedHits {
            width: root.width
            app: fakeApp
            options: fakeApp.optionModel
            query: "battery"
        }
    }

    TestCase {
        property var related: null

        function hit(name: string): var {
            return {
                kind: "option",
                target: "home-manager.users.alice." + name,
                label: name,
                title: "Make the <b>battery</b> last longer",
                words: ["battery", "longer"]
            };
        }

        function rows(): var {
            return Array.from(related.children).filter(child => child.objectName === "relatedHit" && child.visible);
        }

        function init(): void {
            fakeApp.shown = [];
            options.found = [hit("services.tlp.enable"), hit("services.thermald.enable")];
            related = createTemporaryObject(hitsComponent, root);
        }

        function test_aHitSaysWhyItIsThereAndOpensItsOption(): void {
            tryVerify(() => rows().length === 2);
            const row = rows()[0];
            compare(row.Accessible.name, "services.tlp.enable");
            const labels = row.contentItem.children;
            compare(labels[1].text, "Make the <b>battery</b> last longer · found by battery, longer");
            compare(labels[1].textFormat, Text.PlainText);

            mouseClick(row);
            compare(fakeApp.shownOf("option"), ["home-manager.users.alice.services.tlp.enable"]);
        }

        function test_aNameWithADotFoldsTheHitsToOneLine(): void {
            related.query = "services.tlp";
            const unfold = findChild(related, "unfoldRelated");
            tryCompare(unfold, "visible", true);
            compare(unfold.text, "Show 2 Hits by Task");
            compare(rows().length, 0);
            verify(!findChild(related, "relatedHeading").visible);

            waitForRendering(related);
            mouseClick(unfold);
            tryVerify(() => rows().length === 2);

            related.query = "services.thermald";
            tryVerify(() => rows().length === 0);
        }

        function test_nothingFoundTakesNoRoom(): void {
            verify(related.height > 0);
            options.found = [];
            compare(related.height, 0);
            verify(!related.visible);
        }

        function test_aNewSearchOfTheModelAsksAgain(): void {
            compare(related.hits.length, 2);
            options.found = [];
            options.revision++;
            compare(related.hits.length, 0);
        }

        name: "RelatedHits"
        when: windowShown
    }
}
