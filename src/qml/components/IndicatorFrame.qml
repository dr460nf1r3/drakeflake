import QtQuick
import org.kde.kirigami as Kirigami

// In a dark theme Breeze draws the frame of a check box so close to its fill that an empty box is hard to see.
Binding {
    id: frame

    required property var shape
    readonly property Item item: frame.shape as Item

    target: frame.shape?.border ?? null
    property: "color"
    value: frame.item ? Kirigami.ColorUtils.linearInterpolation(frame.item.Kirigami.Theme.backgroundColor, frame.item.Kirigami.Theme.textColor, 0.5) : "transparent"
}
