import QtQuick
import QtTest

import "../src/qml/pages/settings"

Item {
    id: root

    width: 800
    height: 600

    FakeModel {
        id: fakeSettings

        property string layout_mode: "area-module"
        property string layout_rules: ""

        of: "SettingsModel"
    }

    Component {
        id: sectionComponent

        LayoutSection {
            width: 700
            labelColumnWidth: 100
            settingsModel: fakeSettings
        }
    }

    TestCase {
        property var section: null
        property var layout: null
        property var rules: null

        function init(): void {
            fakeSettings.layout_mode = "area-module";
            fakeSettings.layout_rules = "services.web = web.nix";
            section = createTemporaryObject(sectionComponent, root);
            layout = findChild(section, "settingsLayout");
            rules = findChild(section, "settingsRules");
        }

        function test_startsWithTheSavedLayout(): void {
            compare(layout.currentValue, "area-module");
            compare(rules.text, "services.web = web.nix");
        }

        function test_followsALayoutSavedElsewhere(): void {
            rules.text = "services.mail = mail.nix";
            fakeSettings.layout_mode = "single";
            compare(layout.currentValue, "single");
            compare(rules.text, "services.mail = mail.nix");
        }

        function test_anUnrelatedNotifyKeepsTheEdit(): void {
            layout.picked("area");
            fakeSettings.layout_modeChanged();
            compare(layout.currentValue, "area");
        }

        name: "LayoutSectionTests"
        when: windowShown
    }
}
