pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../main/helpers.js" as Helpers

Kirigami.InlineMessage {
    id: warning

    // The option that reads the secret from a file. Empty when there is none, null when nothing is secret.
    required property var file

    objectName: "secretWarning"
    visible: typeof warning.file === "string"
    type: Kirigami.MessageType.Warning
    text: Helpers.richText(warning.file ? qsTr("The value ends in the Nix store, where every user of this machine can read it. Set %1 to a file instead.").arg(warning.file) : qsTr("The value ends in the Nix store, where every user of this machine can read it."))
}
