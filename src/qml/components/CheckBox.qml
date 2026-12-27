import QtQuick
import QtQuick.Controls as Controls

// drakeflake-lint: allow(no-bare-component) This is the wrapper.
Controls.CheckBox {
    id: box

    // Breeze would indent it against the controls around it.
    leftPadding: 0

    IndicatorFrame {
        shape: box.indicator
        when: box.checkState === Qt.Unchecked && !box.down && !box.hovered && !box.visualFocus
    }
}
