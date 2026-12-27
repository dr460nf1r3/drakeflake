pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "words.js" as Words

Kirigami.ScrollablePage {
    id: page

    required property var app
    property string recipe: ""
    readonly property var recipes: page.app.recipesModel
    // The model still holds the recipe before this one while the page is made.
    readonly property var info: page.recipes.current?.id === page.recipe ? page.recipes.current : null
    readonly property var questions: page.info?.questions.filter(question => !question.rare) ?? []
    readonly property var rare: page.info?.questions.filter(question => question.rare) ?? []
    readonly property string blocker: page.recipes.error.length === 0 ? Words.blocker(page.info) : ""
    readonly property bool works: page.info !== null && page.info.missing === null

    title: page.info ? Words.translate(page.info.title) : qsTr("Recipe")

    actions: [
        Kirigami.Action {
            id: stageAction

            objectName: "recipeStage"
            text: qsTr("Stage")
            icon.name: "list-add"
            enabled: page.info?.stageable === true && page.app.changeModel.ready
            tooltip: page.blocker.length > 0 ? page.blocker : qsTr("Add the settings to the changes, all of them or none")

            onTriggered: page.recipes.stage()
        },
        Kirigami.Action {
            objectName: "recipeRemove"
            text: qsTr("Remove")
            icon.name: "edit-delete"
            visible: page.info?.used === true
            enabled: page.app.changeModel.ready
            tooltip: qsTr("Take out what this recipe set, except what you changed since and what another recipe uses")

            onTriggered: page.recipes.remove()
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    // Deferred: `recipe` is assigned while the page is still being created.
    onRecipeChanged: Qt.callLater(() => page.recipes.open(page.recipe))
    Component.onDestruction: {
        // Another page may have opened its recipe by now.
        if (page.recipes.current?.id === page.recipe)
            page.recipes.close();
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            objectName: "recipeSummary"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: page.info ? Words.translate(page.info.summary) : ""
        }

        InlineMessage {
            objectName: "recipeMissing"
            Layout.fillWidth: true
            visible: page.info !== null && !page.works
            type: Kirigami.MessageType.Warning
            text: page.info?.missing ? Helpers.richText(Words.reason(page.info.missing)) : ""
        }

        Controls.Label {
            objectName: "recipeBlocker"
            Layout.fillWidth: true
            visible: page.blocker.length > 0
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            color: Kirigami.Theme.neutralTextColor
            text: page.blocker.length > 0 ? Helpers.fill(qsTr("Not ready to stage. %1"), page.blocker) : ""
        }

        ErrorMessage {
            objectName: "recipeError"
            Layout.fillWidth: true
            problem: page.recipes.error

            actions: [
                Kirigami.Action {
                    text: qsTr("Try Again")
                    icon.name: "view-refresh"
                    enabled: !page.recipes.looking

                    onTriggered: page.recipes.retry()
                }
            ]
        }

        Questions {
            asked: page.questions
        }

        FieldLabel {
            visible: userPicker.visible
            text: qsTr("For which user?")
        }

        FilterPicker {
            id: userPicker

            objectName: "recipeUser"
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 24
            visible: page.info?.needs_user === true && page.info.users.length > 1
            purpose: qsTr("For which user?")
            currentValue: page.info?.user ?? ""
            displayText: page.info?.user ?? qsTr("Choose a user")
            options: (page.info?.users ?? []).map(user => ({
                        value: user,
                        label: user
                    }))

            onPicked: value => page.recipes.choose_user(value)
        }

        LabelButton {
            id: more

            property bool open: false

            objectName: "recipeMore"
            visible: page.works && page.rare.length > 0
            text: more.open ? qsTr("Fewer Questions") : qsTr("More Questions")
            icon.name: more.open ? "go-up" : "go-down"

            onClicked: more.open = !more.open
        }

        Questions {
            visible: more.open && page.works
            asked: page.rare
        }

        RecipeNotices {
            objectName: "recipeNotices"
            Layout.fillWidth: true
            visible: page.works
            app: page.app
            info: page.info
        }

        SectionHeading {
            visible: page.works
            text: qsTr("Result")
        }

        Controls.BusyIndicator {
            Layout.alignment: Qt.AlignHCenter
            visible: page.works && page.recipes.looking && !page.info.known
            running: visible
        }

        InlineMessage {
            objectName: "recipeDone"
            Layout.fillWidth: true
            visible: page.info?.done === true
            type: Kirigami.MessageType.Positive
            text: page.app.changeModel.count > 0 ? qsTr("Nothing left to stage. Review and apply the changes next.") : qsTr("Nothing to do. Everything is set already.")

            actions: [
                Kirigami.Action {
                    text: qsTr("Show Changes")
                    icon.name: "document-edit"
                    visible: page.app.changeModel.count > 0

                    onTriggered: page.app.showSection("changes")
                }
            ]
        }

        Repeater {
            // The count, so that an answer does not make all cards again and take the focus.
            model: page.works ? page.info.rows?.length ?? 0 : 0

            delegate: RecipeResult {
                id: result

                required property int index

                Layout.fillWidth: true
                setting: page.info?.rows?.[result.index] ?? {
                    kind: "option",
                    name: "",
                    now: "",
                    then: "",
                    state: "fits",
                    files: [],
                    keepable: false
                }

                onKept: on => page.recipes.keep(result.setting.name, on)
            }
        }

        SectionHeading {
            visible: before.visible
            text: qsTr("Before Applying")
        }

        Checklist {
            id: before

            Layout.fillWidth: true
            visible: page.works && before.steps.length > 0
            steps: page.info?.steps.filter(step => step.before) ?? []

            onTicked: id => page.recipes.tick(id)
        }

        // The boxes above can unlock it far below the toolbar.
        LabelButton {
            visible: before.visible && page.info?.done !== true
            enabled: stageAction.enabled
            text: stageAction.text
            icon.name: stageAction.icon.name

            onClicked: stageAction.trigger()
        }

        SectionHeading {
            visible: effect.visible || after.visible
            text: qsTr("After Applying")
        }

        Controls.Label {
            id: effect

            objectName: "recipeEffect"
            Layout.fillWidth: true
            visible: page.works && page.info.effect !== null
            wrapMode: Text.Wrap
            text: page.info?.effect ? Words.effect(page.info.effect) : ""
        }

        Checklist {
            id: after

            objectName: "recipeChecklist"
            Layout.fillWidth: true
            visible: page.works && after.steps.length > 0
            steps: page.info?.steps.filter(step => !step.before) ?? []

            onTicked: id => page.recipes.tick(id)
        }
    }

    component Questions: ColumnLayout {
        id: form

        required property var asked

        Layout.fillWidth: true
        visible: page.works
        spacing: Kirigami.Units.largeSpacing

        Repeater {
            // The count, so that an answer does not make all questions again and take the focus.
            model: form.asked.length

            delegate: RecipeQuestion {
                id: item

                required property int index

                Layout.fillWidth: true
                home: page.info?.home ?? ""
                question: form.asked[item.index] ?? {
                    id: "",
                    kind: "choice",
                    text: "",
                    help: "",
                    answer: "",
                    detected: false,
                    example: "",
                    optional: false,
                    problem: null,
                    choices: []
                }

                onAnswered: value => page.recipes.answer(item.question.id, value)
            }
        }
    }
}
