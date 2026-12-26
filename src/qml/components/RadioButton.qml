import QtQuick
import QtQuick.Controls as Controls

// drakeflake-lint: allow(no-bare-component) This is the wrapper.
Controls.RadioButton {
    id: radio

    IndicatorFrame {
        shape: radio.indicator
        when: !radio.checked && !radio.down && !radio.hovered && !radio.visualFocus
    }
}
