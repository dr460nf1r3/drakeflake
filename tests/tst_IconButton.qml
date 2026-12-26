import QtQuick
import QtTest
import QtQuick.Controls
import org.kde.kirigami as Kirigami

import "../src/qml/components"

Item {
    id: root

    width: 800
    height: 600

    Component {
        id: iconButtonComponent

        IconButton {
            width: 40
            height: 40
        }
    }

    Component {
        id: plainComponent

        IconButton {
            icon.width: 12
            icon.height: 12
        }
    }

    TestCase {
        function test_textFeedsAssistiveTools(): void {
            let button = createTemporaryObject(iconButtonComponent, root);
            verify(!!button, "Component exists");
            button.text = qsTr("Refresh");
            compare(button.text, qsTr("Refresh"));
            compare(button.Accessible.name, qsTr("Refresh"));
            compare(button.ToolTip.text, "<span>Refresh</span>");
        }

        // The tooltip guesses its text format, and names in it can come from a flake.
        function test_markupInTheTextIsEscapedInTheTooltip(): void {
            let button = createTemporaryObject(iconButtonComponent, root, {
                text: "Check <img src='x'> again"
            });
            verify(button.ToolTip.text.indexOf("<img") < 0, button.ToolTip.text);
            compare(button.Accessible.name, "Check <img src='x'> again");
        }

        function test_tooltipWaitsForTheThemeDelay(): void {
            let button = createTemporaryObject(iconButtonComponent, root);
            verify(!!button, "Component exists");
            compare(button.ToolTip.delay, Kirigami.Units.toolTipDelay);
            verify(button.ToolTip.delay > 0);
        }

        function test_focusRingOnlyWithKeyboardFocus(): void {
            let button = createTemporaryObject(iconButtonComponent, root);
            verify(!!button, "Component exists");
            verify(!button.background.visible);
            button.forceActiveFocus(Qt.TabFocusReason);
            tryCompare(button.background, "visible", true);
            button.focus = false;
            tryCompare(button.background, "visible", false);
            button.forceActiveFocus(Qt.MouseFocusReason);
            verify(!button.background.visible);
        }

        function test_iconNameRoutesToIcon(): void {
            let button = createTemporaryObject(iconButtonComponent, root);
            verify(!!button, "Component exists");
            button.icon.name = "list-add";
            compare(button.contentItem.source, "list-add");
        }

        function test_disabledDimsIcon(): void {
            let button = createTemporaryObject(iconButtonComponent, root);
            verify(!!button, "Component exists");
            button.enabled = false;
            compare(button.contentItem.opacity, 0.55);
        }

        function test_hoverHighlightsIcon(): void {
            let button = createTemporaryObject(iconButtonComponent, root);
            verify(!!button, "Component exists");
            button.hoverEnabled = true;
            mouseMove(button, button.width / 2, button.height / 2);
            tryCompare(button.contentItem, "opacity", 1.0);
        }

        function test_aSmallIconStillHasATargetOf24Pixels(): void {
            const button = createTemporaryObject(plainComponent, root);
            compare(button.icon.width, 12);
            verify(button.width >= 24 && button.height >= 24, button.width + "x" + button.height);
            compare(button.contentItem.width, 12);
        }

        function test_theTooltipShowsOnKeyboardFocus(): void {
            const button = createTemporaryObject(plainComponent, root, {
                x: 200,
                text: "Refresh"
            });
            button.forceActiveFocus(Qt.TabFocusReason);
            tryVerify(() => button.ToolTip.visible);
            button.focus = false;
            tryVerify(() => !button.ToolTip.visible);
        }

        name: "IconButtonTests"
        when: windowShown
    }
}
