pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "helpers.js" as Helpers
import "sections.js" as Sections
import "tour.js" as Steps

Rectangle {
    id: bar

    required property var app
    // Where the pages start, right of the sidebar.
    property real pageX: 0
    readonly property var tour: bar.app.tour
    readonly property bool atEnd: bar.tour.step === "end"
    readonly property string hint: bar.tour.waiting || Steps.hint(bar.tour.step, bar.tour.view)

    implicitHeight: content.implicitHeight + Kirigami.Units.largeSpacing * 2
    color: Kirigami.Theme.backgroundColor

    // The focus of the vanished Next would go to Unstage, which then looks like a second default.
    onAtEndChanged: {
        if (bar.atEnd && nextButton.activeFocus)
            Qt.callLater(finishButton.forceActiveFocus);
    }

    Kirigami.Separator {
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
        }
    }

    ColumnLayout {
        id: content

        objectName: "tourContent"
        x: bar.pageX + (bar.width - bar.pageX - content.width) / 2
        y: Kirigami.Units.largeSpacing
        width: Math.min(bar.width - bar.pageX - Kirigami.Units.gridUnit * 2, Kirigami.Units.gridUnit * 46)
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            objectName: "tourTitle"
            Layout.fillWidth: true
            text: qsTr("%1 of %2 · %3").arg(bar.tour.position + 1, Steps.names.length, Steps.title(bar.tour.step))
            font.bold: true
            elide: Text.ElideRight
        }

        Controls.Label {
            objectName: "tourText"
            Layout.fillWidth: true
            text: Steps.text(bar.tour.step, bar.tour.view)
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
        }

        Controls.Label {
            objectName: "tourHint"
            Layout.fillWidth: true
            visible: bar.hint.length > 0
            text: bar.hint
            textFormat: Text.PlainText
            color: Kirigami.Theme.neutralTextColor
            wrapMode: Text.Wrap
        }

        Flow {
            Layout.fillWidth: true
            visible: bar.atEnd
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                text: qsTr("Read on:")
            }

            Repeater {
                model: ["packages", "inputs", "fleet"].filter(name => name !== "fleet" || bar.app.fleetModel?.available === true)

                delegate: LinkLabel {
                    id: guide

                    required property string modelData

                    url: Sections.helpTopic(guide.modelData)
                    text: Helpers.link(guide.url, Sections.title(guide.modelData))

                    onLinkActivated: bar.app.showDoc(guide.url, "")
                }
            }
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "tourSkip"
                visible: !bar.atEnd
                text: qsTr("Skip Tour")
                icon.name: "dialog-cancel"

                onClicked: bar.tour.skip()
            }

            LabelButton {
                objectName: "tourBack"
                text: qsTr("Back")
                icon.name: "go-previous"
                enabled: bar.tour.position > 0

                onClicked: bar.tour.back()
            }

            LabelButton {
                objectName: "tourPage"
                visible: bar.tour.astray && bar.tour.waiting.length === 0
                text: qsTr("Show the Page")
                icon.name: "view-visible"

                onClicked: bar.tour.open()
            }

            LabelButton {
                id: nextButton

                objectName: "tourNext"
                visible: !bar.atEnd
                text: qsTr("Next")
                icon.name: "go-next"
                highlighted: true
                enabled: bar.tour.canContinue

                onClicked: bar.tour.next()
            }

            LabelButton {
                objectName: "tourUnstage"
                visible: bar.atEnd && bar.tour.staged
                text: qsTr("Unstage")
                icon.name: "edit-undo"

                onClicked: bar.tour.unstage()
            }

            LabelButton {
                id: finishButton

                objectName: "tourFinish"
                visible: bar.atEnd
                text: bar.tour.staged ? qsTr("Keep") : qsTr("Finish")
                icon.name: "dialog-ok"
                highlighted: true

                onClicked: bar.tour.finish()
            }
        }
    }
}
