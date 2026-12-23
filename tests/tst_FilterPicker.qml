import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/components"

Item {
    id: root

    width: 800
    height: 600

    Component {
        id: filterPickerComponent

        FilterPicker {
            width: 200
            height: 40
        }
    }

    SignalSpy {
        id: pickedSpy

        signalName: "picked"
    }

    TestCase {
        function test_currentLabelEmptyByDefault(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            compare(picker.currentLabel, "");
        }

        function test_currentLabelResolves(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.options = [
                {
                    value: "a",
                    label: "Alpha"
                },
                {
                    value: "b",
                    label: "Beta"
                }
            ];
            picker.currentValue = "b";
            compare(picker.currentLabel, "Beta");
        }

        function test_currentLabelUnknownValue(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.options = [
                {
                    value: "a",
                    label: "Alpha"
                }
            ];
            picker.currentValue = "missing";
            compare(picker.currentLabel, "");
        }

        function test_popupClosedByDefault(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            compare(picker.popupOpen, false);
        }

        function test_chooseEmitsPicked(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.options = [
                {
                    value: "a",
                    label: "Alpha"
                },
                {
                    value: "b",
                    label: "Beta"
                }
            ];
            picker.currentValue = "a";
            pickedSpy.target = picker;
            pickedSpy.clear();
            picker.choose("b");
            tryCompare(pickedSpy, "count", 1);
            compare(pickedSpy.signalArguments[0][0], "b");
        }

        function test_chooseSameValueStaysSilent(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.options = [
                {
                    value: "a",
                    label: "Alpha"
                }
            ];
            picker.currentValue = "a";
            pickedSpy.target = picker;
            pickedSpy.clear();
            picker.choose("a");
            compare(pickedSpy.count, 0);
        }

        function test_openAndClosePopup(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.open();
            tryCompare(picker, "popupOpen", true);
            picker.close();
            tryCompare(picker, "popupOpen", false);
        }

        function test_filterNarrowsList(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.options = [
                {
                    value: "a",
                    label: "Alpha"
                },
                {
                    value: "b",
                    label: "Beta"
                },
                {
                    value: "c",
                    label: "Gamma"
                }
            ];
            picker.open();
            tryCompare(picker, "popupOpen", true);
            let list = findChild(picker, "list");
            verify(!!list, "Object exists");
            picker.filterText = "alp";
            tryCompare(list, "count", 1);
            picker.close();
            tryCompare(picker, "popupOpen", false);
        }

        function test_acceptedPicksFirstMatch(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.options = [
                {
                    value: "a",
                    label: "Alpha"
                },
                {
                    value: "b",
                    label: "Beta"
                }
            ];
            picker.open();
            tryCompare(picker, "popupOpen", true);
            let filter = findChild(picker, "filter");
            verify(!!filter, "Object exists");
            pickedSpy.target = picker;
            pickedSpy.clear();
            picker.filterText = "bet";
            filter.accepted();
            tryCompare(pickedSpy, "count", 1);
            compare(pickedSpy.signalArguments[0][0], "b");
        }

        function test_delegateClickChooses(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.options = [
                {
                    value: "a",
                    label: "Alpha"
                },
                {
                    value: "b",
                    label: "Beta"
                }
            ];
            picker.open();
            tryCompare(picker, "popupOpen", true);
            let list = findChild(picker, "list");
            verify(!!list, "Object exists");
            let choice = findChild(list, "choice");
            verify(!!choice, "Object exists");
            pickedSpy.target = picker;
            pickedSpy.clear();
            mouseClick(choice);
            tryCompare(pickedSpy, "count", 1);
            compare(pickedSpy.signalArguments[0][0], "a");
        }

        function test_openClearsFilter(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.filterText = "alp";
            picker.open();
            tryCompare(picker, "popupOpen", true);
            tryCompare(picker, "filterText", "");
            picker.close();
            tryCompare(picker, "popupOpen", false);
        }

        function test_emptyFilterShowsHint(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.options = [
                {
                    value: "a",
                    label: "Alpha"
                },
                {
                    value: "b",
                    label: "Beta"
                }
            ];
            picker.open();
            tryCompare(picker, "popupOpen", true);
            let list = findChild(picker, "list");
            verify(!!list, "Object exists");
            let hint = findChild(picker, "emptyHint");
            verify(!!hint, "Object exists");
            picker.filterText = "zzz";
            tryCompare(list, "count", 0);
            tryCompare(hint, "visible", true);
            picker.close();
            tryCompare(picker, "popupOpen", false);
        }

        function test_hintHiddenWithResults(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.options = [
                {
                    value: "a",
                    label: "Alpha"
                }
            ];
            picker.open();
            tryCompare(picker, "popupOpen", true);
            let hint = findChild(picker, "emptyHint");
            verify(!!hint, "Object exists");
            tryCompare(hint, "visible", false);
            picker.close();
            tryCompare(picker, "popupOpen", false);
        }

        function test_popupStaysInsideTheWindow(): void {
            let picker = createTemporaryObject(filterPickerComponent, root, {
                y: root.height - 60
            });
            verify(!!picker, "Component exists");
            picker.options = Array.from({
                length: 40
            }, (_, index) => ({
                        value: "v" + index,
                        label: "Value " + index
                    }));
            picker.open();
            tryCompare(picker, "popupOpen", true);
            let popup = findChild(picker, "popup");
            verify(!!popup, "Object exists");
            const bottom = popup.contentItem.mapToItem(root, 0, popup.contentItem.height).y + popup.bottomPadding;
            verify(bottom <= root.height, "popup ends at " + bottom + " below the window height " + root.height);
            picker.close();
            tryCompare(picker, "popupOpen", false);
        }

        function test_popupShrinksToFewOptions(): void {
            let picker = createTemporaryObject(filterPickerComponent, root);
            verify(!!picker, "Component exists");
            picker.options = [
                {
                    value: "a",
                    label: "Alpha"
                },
                {
                    value: "b",
                    label: "Beta"
                }
            ];
            picker.open();
            tryCompare(picker, "popupOpen", true);
            let popup = findChild(picker, "popup");
            let list = findChild(picker, "list");
            verify(popup.height < Kirigami.Units.gridUnit * 24, "popup is " + popup.height + " tall for two options");
            tryVerify(() => list.height >= list.contentHeight - 1, 1000, "the list is " + list.height + " tall for " + list.contentHeight);
            picker.close();
            tryCompare(picker, "popupOpen", false);
        }

        function test_theArrowKeysReachEveryChoice(): void {
            const picker = createTemporaryObject(filterPickerComponent, root, {
                options: ["a", "b", "c"].map(name => ({
                            value: name,
                            label: name.toUpperCase()
                        })),
                currentValue: "b"
            });
            pickedSpy.target = picker;
            pickedSpy.clear();
            picker.open();
            tryCompare(picker, "popupOpen", true);
            const list = findChild(picker, "list");
            compare(list.currentIndex, 1);

            keyClick(Qt.Key_Down);
            keyClick(Qt.Key_Down);
            compare(list.currentIndex, 2);
            keyClick(Qt.Key_Up);
            keyClick(Qt.Key_Up);
            keyClick(Qt.Key_Up);
            compare(list.currentIndex, 0);
            keyClick(Qt.Key_Return);
            tryCompare(pickedSpy, "count", 1);
            compare(pickedSpy.signalArguments[0][0], "a");
        }

        function test_theNameSaysWhatTheChoiceIsFor(): void {
            const picker = createTemporaryObject(filterPickerComponent, root, {
                options: [
                    {
                        value: "",
                        label: "All areas"
                    }
                ],
                purpose: "Area"
            });
            compare(picker.Accessible.name, "Area: All areas");
        }

        function test_onlyLongListsAreFiltered(): void {
            const picker = createTemporaryObject(filterPickerComponent, root, {
                options: Array.from({
                    length: 8
                }, (_, index) => ({
                            value: index,
                            label: "Value " + index
                        }))
            });
            picker.open();
            tryCompare(picker, "popupOpen", true);
            const filter = findChild(picker, "filter");
            verify(!filter.visible);
            picker.options = picker.options.concat([
                {
                    value: 8,
                    label: "Value 8"
                }
            ]);
            verify(filter.visible);
            picker.close();
            tryCompare(picker, "popupOpen", false);
        }

        function test_theHighlightedChoiceIsReadable(): void {
            const picker = createTemporaryObject(filterPickerComponent, root, {
                options: [
                    {
                        value: "a",
                        label: "Alpha",
                        hint: "The first"
                    },
                    {
                        value: "b",
                        label: "Beta"
                    }
                ],
                currentValue: "a"
            });
            picker.open();
            tryCompare(picker, "popupOpen", true);
            const list = findChild(picker, "list");
            tryVerify(() => list.itemAtIndex(1) !== null);
            const first = list.itemAtIndex(0);
            const second = list.itemAtIndex(1);
            compare(findChild(first.contentItem, "choiceLabel").color, first.Kirigami.Theme.highlightedTextColor);
            compare(findChild(first.contentItem, "choiceHint").color, first.Kirigami.Theme.highlightedTextColor);
            compare(findChild(second.contentItem, "choiceLabel").color, second.Kirigami.Theme.textColor);
            verify(!findChild(second.contentItem, "choiceHint").visible);
            picker.close();
            tryCompare(picker, "popupOpen", false);
        }

        name: "FilterPickerTests"
        when: windowShown
    }
}
