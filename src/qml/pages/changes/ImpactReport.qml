pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../inputs"
import "../installed/dependencies.js" as Dependencies
import "impact.js" as Impact

ColumnLayout {
    id: report

    required property var impact
    // Without it the packages do not lead to their dependencies.
    property var app: null
    property var settings: []
    property bool allPackages: false
    // An update can change thousands, and each row takes time to draw.
    readonly property int few: 100
    readonly property var packages: report.differs ? report.impact.packages : []
    readonly property bool differs: !!report.impact && !report.impact.same
    readonly property var problems: report.impact ? Impact.problems(report.impact) : []

    visible: !!report.impact
    spacing: Kirigami.Units.smallSpacing

    Controls.Label {
        objectName: "impactSame"
        Layout.fillWidth: true
        visible: !!report.impact && report.impact.same
        wrapMode: Text.Wrap
        text: qsTr("This system already runs. Nothing changes.")
    }

    SectionHeading {
        visible: report.differs || report.problems.length > 0
        text: qsTr("Watch Out For")
    }

    Repeater {
        model: report.problems

        delegate: Line {
            objectName: "impactProblem"
        }
    }

    Controls.Label {
        objectName: "impactNoProblem"
        Layout.fillWidth: true
        visible: report.differs && report.problems.length === 0
        wrapMode: Text.Wrap
        text: qsTr("Nothing stands out.")
    }

    SectionHeading {
        visible: report.differs
        text: qsTr("Units (Estimate)")
    }

    Repeater {
        model: report.differs ? Impact.units(report.impact) : []

        delegate: Line {
            objectName: "impactUnits"
        }
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: report.differs
        wrapMode: Text.Wrap
        opacity: 0.75
        font: Kirigami.Theme.smallFont
        text: qsTr("Estimated from the unit files of both systems. The units of your own user session are not compared.")
    }

    SectionHeading {
        visible: report.differs
        text: qsTr("Packages (%1)").arg(report.packages.length)
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: report.differs
        wrapMode: Text.Wrap
        text: report.differs ? qsTr("The system takes %1 (%2).").arg(Helpers.size(report.impact.new_size)).arg(Impact.growth(report.impact.old_size, report.impact.new_size)) : ""
    }

    Repeater {
        model: report.allPackages ? report.packages : report.packages.slice(0, report.few)

        delegate: ChangeRow {
            id: changed

            required property var modelData

            objectName: "impactPackage"
            name: modelData.name
            from: ""
            to: Impact.packageText(modelData)

            LabelButton {
                objectName: "impactWhy"
                visible: report.app !== null && changed.modelData.new.length > 0
                text: qsTr("Show Why")
                icon.name: "view-list-tree"
                Accessible.name: qsTr("Show why %1 is here").arg(changed.modelData.name)

                onClicked: Dependencies.showStaged(report.app, changed.modelData)
            }
        }
    }

    LabelButton {
        objectName: "impactAllPackages"
        visible: report.packages.length > report.few
        text: report.allPackages ? qsTr("Show Fewer") : qsTr("Show All (%1)").arg(report.packages.length)
        icon.name: report.allPackages ? "go-up" : "go-down"

        onClicked: report.allPackages = !report.allPackages
    }

    SectionHeading {
        visible: report.settings.length > 0
        text: qsTr("Settings (%1)").arg(report.settings.length)
    }

    Repeater {
        model: report.settings

        delegate: ChangeRow {
            required property var modelData

            objectName: "impactSetting"
            name: modelData.name
            from: ""
            to: Impact.settingText(modelData)
        }
    }

    component Line: Controls.Label {
        required property var modelData

        Layout.fillWidth: true
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        text: modelData.text
        color: modelData.tone === "negative" ? Kirigami.Theme.negativeTextColor : modelData.tone === "neutral" ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.textColor
    }
}
