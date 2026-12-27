import QtQuick
import org.kde.kirigami as Kirigami

// drakeflake-lint: allow(no-bare-component) This is the wrapper.
Kirigami.InlineMessage {
    id: message

    // The height of Kirigami loops when the buttons move below the text, and keeps a value without their row.
    function measureAgain(): void {
        message.showCloseButton = !message.showCloseButton;
        message.showCloseButton = !message.showCloseButton;
    }

    FontMetrics {
        id: metrics

        font: message.font
    }

    // Kirigami puts the icon below the first line when the buttons move under the text.
    Binding {
        target: message.contentItem.children[0].anchors
        property: "topMargin"
        value: Math.round((metrics.height - message.contentItem.children[0].height) / 2)
    }

    Connections {
        function onAtBottomChanged(): void {
            Qt.callLater(message.measureAgain);
        }

        target: message.contentItem
    }
}
