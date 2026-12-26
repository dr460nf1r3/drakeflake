import QtQuick
import QtQuick.Controls as Controls

// drakeflake-lint: allow(no-bare-component) This is the wrapper.
Controls.Switch {
    id: toggle

    // The parts of Breeze: the groove, what is filled of it and the handle.
    readonly property var parts: Array.from(toggle.indicator?.children ?? [])

    IndicatorFrame {
        shape: toggle.parts[0] ?? null
    }

    IndicatorFrame {
        shape: toggle.parts[2] ?? null
        when: !toggle.down && !toggle.hovered && !toggle.visualFocus
    }
}
