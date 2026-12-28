pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var contents: page.app.docsModel.contents()
    property string currentFile: ""
    property string query: ""
    readonly property var filtered: {
        const searched = page.query.trim().toLowerCase();

        if (searched === "")
            return page.contents.entries;

        const inText = page.app.docsModel.matches(searched);
        const named = entry => entry.title.toLowerCase().includes(searched) || entry.part.toLowerCase().includes(searched);
        return page.contents.entries.filter(named).concat(page.contents.entries.filter(entry => !named(entry) && inText.includes(entry.file)));
    }
    // The list has no width during the first layout.
    readonly property real scrollBarLimit: Kirigami.Units.gridUnit * 4
    readonly property real scrollBarWidth: Math.max(0, Math.min(page.scrollBarLimit, page.width - list.x - list.width))
    readonly property real textInset: Kirigami.Units.largeSpacing + Kirigami.Units.smallSpacing * 2

    function focusSearch(): void {
        search.forceActiveFocus();
    }

    function openCurrent(): void {
        const entry = page.filtered[list.currentIndex];

        if (entry)
            page.app.showDoc(entry.file, "");
    }

    title: qsTr("Documentation")

    actions: [
        Kirigami.Action {
            text: qsTr("Open Online")
            icon.name: "internet-services"
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Open the documentation in the web browser")

            onTriggered: page.app.openExternal(Helpers.handbookUrl())
        }
    ]
    header: Controls.Control {
        padding: Kirigami.Units.largeSpacing
        topPadding: Kirigami.Units.smallSpacing
        bottomPadding: Kirigami.Units.smallSpacing
        rightPadding: Kirigami.Units.largeSpacing + page.scrollBarWidth

        background: SearchHeaderBackground {
            clear: page.app.vibrancy
        }
        contentItem: ColumnLayout {
            spacing: Kirigami.Units.smallSpacing

            SearchField {
                id: search

                objectName: "docsSearch"
                Layout.fillWidth: true
                placeholderText: qsTr("Search the documentation")

                onTextEdited: page.query = search.text
                // The clear button empties the text without textEdited.
                onAccepted: page.query = search.text
            }

            InlineMessage {
                objectName: "docsError"
                visible: page.contents.error !== ""
                Layout.fillWidth: true
                position: Kirigami.InlineMessage.Position.Header
                type: Kirigami.MessageType.Error
                text: Helpers.richText(qsTr("The documentation could not be read: %1").arg(page.contents.error))
            }
        }
    }

    ListView {
        id: list

        objectName: "docsContents"
        model: page.filtered
        currentIndex: -1

        delegate: Column {
            id: row

            required property var modelData
            required property int index
            readonly property var before: page.filtered[row.index - 1]
            readonly property bool firstOfPart: row.modelData.part !== "" && (!row.before || row.before.part !== row.modelData.part)

            width: ListView.view.width

            RowLayout {
                id: sectionHeader

                width: search.width + Kirigami.Units.largeSpacing
                visible: row.firstOfPart
                spacing: Kirigami.Units.smallSpacing
                Accessible.role: Accessible.Heading
                Accessible.name: row.modelData.part

                Kirigami.Heading {
                    Layout.alignment: Qt.AlignVCenter
                    Layout.leftMargin: page.textInset
                    Layout.topMargin: row.index === 0 ? Kirigami.Units.smallSpacing : Kirigami.Units.largeSpacing
                    Layout.bottomMargin: Kirigami.Units.smallSpacing
                    Layout.maximumWidth: sectionHeader.width
                    opacity: 0.75
                    level: 5
                    type: Kirigami.Heading.Primary
                    textFormat: Text.PlainText
                    text: row.modelData.part
                    elide: Text.ElideRight
                    font.weight: Font.Bold
                    Accessible.ignored: true
                }

                Kirigami.Separator {
                    Layout.fillWidth: true
                    Layout.alignment: Qt.AlignVCenter
                    Accessible.ignored: true
                }

                // Never grabbed: a flick starting on a header still scrolls.
                TapHandler {
                    grabPermissions: PointerHandler.TakeOverForbidden

                    onTapped: list.forceActiveFocus()
                }
            }

            Controls.ItemDelegate {
                id: chapter

                // The keyboard moves the mark away from the open chapter.
                readonly property bool marked: list.activeFocus && list.currentIndex >= 0 ? row.ListView.isCurrentItem : row.modelData.file === page.currentFile

                width: row.width
                leftPadding: page.textInset
                text: row.modelData.title
                highlighted: chapter.marked
                leftInset: Kirigami.Units.smallSpacing
                rightInset: Kirigami.Units.smallSpacing
                topInset: Kirigami.Units.smallSpacing / 2
                bottomInset: Kirigami.Units.smallSpacing / 2

                // The background of the style is solid, also on a translucent page.
                background: Rectangle {
                    radius: Kirigami.Units.cornerRadius
                    color: chapter.highlighted || chapter.down ? Kirigami.Theme.highlightColor : Qt.alpha(Kirigami.Theme.highlightColor, chapter.hovered ? 0.07 : 0)
                }

                onClicked: {
                    list.currentIndex = row.index;
                    page.app.showDoc(row.modelData.file, "");
                }
            }
        }

        Keys.onReturnPressed: page.openCurrent()
        Keys.onEnterPressed: page.openCurrent()

        ClearSelection {
            view: list
        }

        Kirigami.PlaceholderMessage {
            objectName: "docsPlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0 && page.contents.error === ""
            icon.name: "edit-none"
            text: qsTr("No page found")
            explanation: qsTr("Try fewer or different words.")
        }
    }
}
