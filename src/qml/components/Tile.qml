pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.AbstractCard {
    Layout.fillWidth: true
    Layout.preferredWidth: Kirigami.Units.gridUnit * 10
    showClickFeedback: true
}
