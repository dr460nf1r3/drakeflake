pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"

// With less padding all buttons of a generation fit one line of the smallest window.
LabelButton {
    id: button

    required property bool tight

    Binding on leftPadding {
        when: button.tight
        value: Kirigami.Units.largeSpacing
    }
    Binding on rightPadding {
        when: button.tight
        value: Kirigami.Units.largeSpacing
    }
}
