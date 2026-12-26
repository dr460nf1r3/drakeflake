import QtQuick
import org.kde.kirigami as Kirigami

// The colour of a link is hard to read on the tint of the open row.
Kirigami.LinkButton {
    horizontalAlignment: Text.AlignLeft
    elide: Text.ElideMiddle
    textFormat: Text.PlainText
    color: Kirigami.Theme.textColor
    font.underline: true
}
