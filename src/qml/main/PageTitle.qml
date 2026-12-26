pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"

// Kirigami makes the title of a page from a component, so the page and its word are kept here.
QtObject {
    id: title

    required property Kirigami.Page page
    required property string term
    readonly property Component delegate: Component {
        Item {
            id: bar

            // Kirigami indents only its own title, and only when no button stands before it.
            readonly property real indent: Math.max(0, Kirigami.Units.gridUnit - Kirigami.Units.mediumSpacing - (bar.parent?.x ?? 0))

            Layout.fillWidth: true
            Layout.minimumWidth: 0
            Layout.maximumWidth: bar.implicitWidth
            implicitWidth: Math.ceil(bar.indent + heading.implicitWidth)
            implicitHeight: Math.ceil(heading.implicitHeight)

            Kirigami.Heading {
                id: heading

                objectName: "pageTitle"
                anchors.fill: parent
                anchors.leftMargin: bar.indent
                rightPadding: mark.room
                maximumLineCount: 1
                elide: Text.ElideRight
                textFormat: Text.PlainText
                text: title.page.title

                LabelTerm {
                    id: mark

                    label: heading
                    term: title.term
                }
            }
        }
    }

    // Kirigami keeps the header of a page with its own delegate also while the page is between two places, and logs errors for it.
    function attach(): void {
        const plain = title.page.titleDelegate;
        title.page.titleDelegate = Qt.binding(() => title.page.globalToolBarStyle === Kirigami.ApplicationHeaderStyle.ToolBar ? title.delegate : plain);
    }
}
