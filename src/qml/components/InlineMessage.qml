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

    Connections {
        function onAtBottomChanged(): void {
            Qt.callLater(message.measureAgain);
        }

        target: message.contentItem
    }
}
