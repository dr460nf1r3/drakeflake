pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "entries/open.js" as Entries
import "options"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var options: page.app.optionModel
    readonly property var changes: page.app.changeModel
    readonly property var system: page.app.systemModel
    readonly property int longTypeName: 40
    readonly property bool filtered: page.app.optionQuery.trim().length > 0 || page.app.optionNamespace.length > 0 || page.app.optionOnlyUser
    readonly property var tourAnchors: ({
            search: search
        })

    function focusSearch(): void {
        search.forceActiveFocus();
    }

    function clearSearch(): void {
        page.app.optionNamespace = "";
        page.options.set_namespace("");
        page.app.optionOnlyUser = false;
        page.options.set_only_user(false);
        search.clearSearch();
    }

    title: qsTr("Options")

    actions: [
        ReloadAction {
            system: page.system
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        OptionViews {
            Layout.fillWidth: true
            app: page.app
            current: "options"
        }

        DebouncedSearchField {
            id: search

            Layout.fillWidth: true
            menuObjectName: "optionsFieldMenu"
            placeholderText: qsTr("Search options")
            text: page.app.optionQuery

            onQueryEdited: query => page.app.optionQuery = query
            onQueryCommitted: query => page.options.search(query)
        }

        OptionFilters {
            Layout.fillWidth: true
            options: page.options
            area: page.app.optionNamespace
            onlyUser: page.app.optionOnlyUser
            showTemplated: page.app.optionShowTemplated

            onAreaPicked: area => {
                page.app.optionNamespace = area;
                page.options.set_namespace(area);
            }
            onOnlyUserToggled: onlyUser => {
                page.app.optionOnlyUser = onlyUser;
                page.options.set_only_user(onlyUser);
            }
            onShowTemplatedToggled: showTemplated => {
                page.app.optionShowTemplated = showTemplated;
                page.options.set_show_templated(showTemplated);
            }
        }

        Controls.Label {
            objectName: "optionsCount"
            Layout.fillWidth: true
            visible: page.options.size > 0
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: {
                const count = Helpers.countedOptions(page.options, page.filtered || page.app.optionShowTemplated);
                return page.options.values_ready ? count : qsTr("%1 · current values are still being evaluated").arg(count);
            }
        }
    }

    ListView {
        id: list

        model: page.options
        currentIndex: -1
        reuseItems: true

        delegate: Controls.ItemDelegate {
            id: row

            required property int index
            required property string name
            required property string summary
            required property string type_name
            required property string kind
            required property string value
            required property string set_by
            required property bool read_only
            required property bool has_entries
            readonly property string stagedState: {
                void page.changes.revision;
                return page.changes.option_state(row.name);
            }

            width: ListView.view.width
            // A full highlight inverts the text colour. Mark selection subtly instead.
            highlighted: false
            Controls.ToolTip.visible: row.hovered && summaryLabel.truncated
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            Controls.ToolTip.text: Helpers.richText(row.summary)

            background: SelectionBackground {
                selected: row.ListView.isCurrentItem
                hovered: row.hovered
            }
            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    NameLabel {
                        Layout.fillWidth: true
                        name: row.name
                    }

                    Controls.Label {
                        id: summaryLabel

                        Layout.fillWidth: true
                        visible: text.length > 0
                        text: row.summary
                        textFormat: Text.PlainText
                        opacity: 0.75
                        elide: Text.ElideRight
                        maximumLineCount: 2
                        wrapMode: Text.Wrap
                    }

                    Flow {
                        Layout.fillWidth: true
                        Layout.topMargin: Kirigami.Units.smallSpacing
                        spacing: Kirigami.Units.smallSpacing

                        Tag {
                            text: row.type_name.length > page.longTypeName ? row.kind : row.type_name
                        }

                        Tag {
                            visible: row.value.length > 0
                            text: "= " + row.value
                            tone: "info"
                        }

                        Tag {
                            visible: row.set_by === "user"
                            text: qsTr("set in your configuration")
                            tone: "positive"
                        }

                        Tag {
                            visible: row.set_by === "module"
                            text: qsTr("set by a module")
                        }

                        Tag {
                            visible: row.stagedState === "managed"
                            text: qsTr("managed")
                            tone: "positive"
                        }

                        Tag {
                            visible: row.stagedState === "set" || row.stagedState === "reset"
                            text: row.stagedState === "set" ? qsTr("staged") : qsTr("staged reset")
                            tone: "warning"
                        }

                        Tag {
                            objectName: "draftTag"
                            visible: page.app.drafts.all.some(draft => draft.name === row.name)
                            text: qsTr("not staged")
                            tone: "warning"
                        }

                        Tag {
                            visible: row.read_only
                            text: qsTr("read-only")
                        }
                    }
                }

                LabelButton {
                    objectName: "rowEntries"
                    visible: row.has_entries
                    text: qsTr("Edit Entries…")
                    icon.name: "document-edit"

                    onClicked: Entries.showEntries(page.app, page.options, row.name, page)
                }

                Kirigami.Icon {
                    source: "go-next"
                    Layout.preferredWidth: Kirigami.Units.iconSizes.small
                    Layout.preferredHeight: Kirigami.Units.iconSizes.small
                    opacity: 0.5
                }
            }

            onClicked: {
                list.currentIndex = row.index;
                page.app.showOption(row.name);
            }
        }
        header: RelatedHits {
            width: list.width
            app: page.app
            options: page.options
            query: page.app.optionQuery
        }
        footer: ShowMoreFooter {
            shown: list.count
            source: page.options
        }

        Keys.onTabPressed: event => Helpers.tabIntoOption(event, page.app.pageStack)
        Keys.onReturnPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()
        Keys.onEnterPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()

        ClearSelection {
            view: list
            role: "name"
        }

        NoSystemMessage {
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            app: page.app
        }

        OptionIndexMessage {
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            app: page.app
            options: page.options
        }

        Kirigami.PlaceholderMessage {
            objectName: "optionsPlaceholder"
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: list.count === 0 && page.options.size > 0 && page.system.target_error.length === 0
            icon.name: "edit-none"
            text: qsTr("No matching options")
            explanation: page.app.optionOnlyUser && !page.options.values_ready ? qsTr("Waiting for current values to be evaluated.") : qsTr("Try fewer or different words, or another area.")

            helpfulAction: Kirigami.Action {
                text: qsTr("Clear Search and Filters")
                icon.name: "edit-clear"

                onTriggered: page.clearSearch()
            }
        }
    }
}
