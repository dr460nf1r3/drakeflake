import QtQuick
import QtQuick.Controls as Controls

// drakeflake-lint: allow(no-bare-component) This is the wrapper.
Controls.CheckBox {
    id: box

    IndicatorFrame {
        shape: box.indicator
        when: box.checkState === Qt.Unchecked && !box.down && !box.hovered && !box.visualFocus
    }
}
