pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

ColumnLayout {
    id: advice

    required property var details

    Layout.fillWidth: true
    // `visible` of a child is false while its parent is hidden, so it cannot show the parent again.
    visible: hint.found.length > 0 || notice.problem !== null
    spacing: Kirigami.Units.largeSpacing

    ModuleHint {
        id: hint

        Layout.fillWidth: true
        details: advice.details
    }

    PolicyNotice {
        id: notice

        Layout.fillWidth: true
        packages: advice.details.packages
        changes: advice.details.changes
        attr: advice.details.attr
    }
}
