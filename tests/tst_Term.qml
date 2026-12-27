import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/components"
import "../src/qml/main"
import "../src/qml/main/glossary.js" as Glossary
import "../src/qml/main/sections.js" as Sections

Item {
    id: root

    width: 800
    height: 600

    FakeModel {
        id: fakeSettings

        property bool show_terms: true

        of: "SettingsModel"
    }

    FakeModel {
        id: fakeSystem

        property string kind: "nixos"

        of: "SystemModel"
    }

    FakeApp {
        id: fakeApp

        settingsModel: fakeSettings
        systemModel: fakeSystem
    }

    Component {
        id: termComponent

        Term {
            x: 100
            y: 100
            term: "priority"
            app: fakeApp
        }
    }

    Component {
        id: titleComponent

        PageTitle {
        }
    }

    Component {
        id: labelsComponent

        Column {
            width: 300

            FieldLabel {
                objectName: "field"
                text: "Priority:"
                term: "priority"
            }

            FieldLabel {
                objectName: "plain"
                text: "Priority:"
            }

            SectionHeading {
                objectName: "heading"
                text: "Host"
                term: "host"
            }

            Tag {
                objectName: "tag"
                text: "managed"
                term: "managed"
            }
        }
    }

    // Goes back a page in the app.
    Shortcut {
        sequence: "Escape"

        onActivated: test.backs += 1
    }

    // Takes the focus that a closed popup gives back.
    Controls.Button {
        id: before

        text: "before"
        focusPolicy: Qt.StrongFocus
    }

    TestCase {
        id: test

        property var mark: null
        property int backs: 0

        function init(): void {
            fakeSettings.show_terms = true;
            fakeSystem.kind = "nixos";
            fakeApp.shown = [];
            backs = 0;
            fakeApp.setupOpen = false;
            mouseMove(root, 0, 0);
            mark = createTemporaryObject(termComponent, root);
        }

        function openByClick(): void {
            mouseClick(mark);
            tryCompare(mark.popup, "opened", true);
        }

        function test_nothing_is_made_before_the_first_use(): void {
            compare(mark.popup, null);
            verify(mark.width >= 24 && mark.height >= 24, mark.width + " x " + mark.height);
        }

        function test_a_click_opens_the_explanation(): void {
            openByClick();
            const text = findChild(mark.popup.contentItem, "explanation");
            compare(text.text, Glossary.text("priority", "nixos"));
            compare(text.textFormat, Text.PlainText);
            mouseMove(root, 700, 500);
            wait(400);
            verify(mark.popup.opened, "a popup opened by a click stays");
            mouseClick(root, 700, 500);
            tryCompare(mark.popup, "visible", false);
        }

        function test_the_pointer_opens_it_after_a_delay_and_takes_no_focus(): void {
            before.forceActiveFocus();
            mouseMove(mark, 5, 5);
            compare(mark.popup, null);
            tryVerify(() => mark.popup !== null && mark.popup.opened, 3000);
            verify(before.activeFocus);
            mouseMove(mark, 5, mark.height + 10);
            wait(400);
            verify(mark.popup.opened, "the way to the link closes the popup");
            mouseMove(root, 700, 500);
            tryCompare(mark.popup, "visible", false);
        }

        function test_escape_closes_what_the_pointer_opened(): void {
            before.forceActiveFocus();
            mouseMove(mark, 5, 5);
            tryVerify(() => mark.popup !== null && mark.popup.opened, 3000);
            keyClick(Qt.Key_Escape);
            tryCompare(mark.popup, "visible", false);
            compare(backs, 0, "Escape also left the page");
            verify(before.activeFocus);
        }

        function test_keys_data(): var {
            return [
                {
                    tag: "Return",
                    key: Qt.Key_Return
                },
                {
                    tag: "Enter",
                    key: Qt.Key_Enter
                },
                {
                    tag: "Space",
                    key: Qt.Key_Space
                }
            ];
        }

        function test_keys(data: var): void {
            before.forceActiveFocus();
            keyClick(Qt.Key_Tab);
            verify(mark.activeFocus, "Tab does not reach the mark");
            verify(mark.background.visible);
            keyClick(data.key);
            tryCompare(mark.popup, "opened", true);
            verify(mark.popup.activeFocus);
            keyClick(Qt.Key_Tab);
            verify(mark.popup.link.activeFocus, "Tab does not reach the link");
            keyClick(Qt.Key_Escape);
            tryCompare(mark.popup, "visible", false);
            compare(backs, 0, "Escape also left the page");
            verify(mark.activeFocus, "the focus did not go back");
        }

        function test_the_link_opens_the_guide_at_the_heading(): void {
            openByClick();
            mark.popup.link.forceActiveFocus();
            keyClick(Qt.Key_Return);
            compare(fakeApp.shownOf("doc"), ["options.md"]);
            tryCompare(mark.popup, "visible", false);
        }

        function test_no_link_without_a_page_or_below_the_setup(): void {
            mark.term = "evaluation";
            openByClick();
            verify(!mark.popup.link.visible);
            mark.term = "priority";
            verify(mark.popup.link.visible);
            fakeApp.setupOpen = true;
            verify(!mark.popup.link.visible);
        }

        function test_the_setting_hides_the_marks(): void {
            const labels = createTemporaryObject(labelsComponent, root);
            verify(mark.visible);
            fakeSettings.show_terms = false;
            verify(!mark.visible);
            compare(findChild(labels, "field").implicitWidth, findChild(labels, "plain").implicitWidth);
        }

        function test_the_text_follows_the_kind_of_the_target(): void {
            mark.term = "generation";
            const nixos = mark.explanation;
            fakeSystem.kind = "home";
            verify(mark.explanation !== nixos);
            compare(mark.explanation, Glossary.text("generation", "home"));
        }

        function test_the_name_and_the_text_reach_a_screen_reader(): void {
            compare(mark.Accessible.name, "Priority");
            compare(mark.Accessible.description, mark.explanation);
        }

        function test_the_popup_stays_in_the_window(): void {
            mark.x = root.width - mark.width;
            openByClick();
            const left = mark.popup.contentItem.mapToItem(root, 0, 0).x;
            verify(left + mark.popup.contentItem.width <= root.width, "it ends at " + (left + mark.popup.contentItem.width));
        }

        // The marks of the labels ask the window for the setting, so they get the fake here.
        function test_a_label_makes_room_for_its_mark_data(): var {
            return ["field", "heading", "tag"].map(name => ({
                        tag: name
                    }));
        }

        function test_a_label_makes_room_for_its_mark(data: var): void {
            const labels = createTemporaryObject(labelsComponent, root);
            const label = findChild(labels, data.tag);
            const inside = findChild(label, "term-" + label.term);
            const narrow = label.implicitWidth;
            inside.app = fakeApp;
            verify(inside.visible);
            verify(label.implicitWidth >= narrow + inside.width);
            const end = inside.mapToItem(label, inside.width, 0).x;
            verify(end <= label.implicitWidth, "the mark ends at " + end + " of " + label.implicitWidth);
            verify(findChild(labels, "plain").children.every(child => child.item === null), "a label without a word has a mark");
        }

        function test_the_page_title_follows_the_page(): void {
            const page = createTemporaryQmlObject("import org.kde.kirigami as Kirigami; Kirigami.Page { title: 'Inputs' }", root);
            const title = createTemporaryObject(titleComponent, page, {
                page: page,
                term: "input"
            });
            const bar = createTemporaryObject(title.delegate, page);
            compare(findChild(bar, "pageTitle").text, "Inputs");
            page.title = "Other";
            compare(findChild(bar, "pageTitle").text, "Other");
            verify(findChild(bar, "term-input") !== null);
        }

        function test_each_section_names_a_term_once(): void {
            const terms = Sections.all().filter(section => section.showsOptions !== true || section.viewOf === undefined).map(section => Sections.term(section.name)).filter(term => term !== "");
            verify(terms.length > 0);
            compare(new Set(terms).size, terms.length);
            verify(terms.every(term => Glossary.find(term) !== null));
        }

        name: "Term"
        when: windowShown
    }
}
