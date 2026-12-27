pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "../../main/recipes.js" as Recipes
import "results.js" as Results

ColumnLayout {
    id: search

    required property var app
    property string query: ""
    property var groups: []
    property var rows: []
    property int current: -1
    property string shownQuery: ""
    property bool picked: false
    // Results that arrive late must not reopen a list the user closed.
    property bool dismissed: false
    property string message: ""
    property var unfolded: []
    // The function index may arrive after the query was typed.
    readonly property bool functionsReady: search.app.functionModel.state === Kinds.functionsReady
    readonly property bool typing: field.activeFocus
    readonly property alias popup: dropdown

    function refresh(): void {
        const query = field.text.trim();

        if (query !== search.query)
            search.unfolded = [];

        search.query = query;
        search.message = "";
        search.dismissed = false;
        search.app.packageModel.find_overview_command(search.query);
        search.app.searchModel.search_flake(search.query);
        search.update();
    }

    function searchFor(text: string): void {
        field.text = text;
        search.refresh();
    }

    function update(): void {
        if (search.query.length === 0) {
            search.groups = [];
            search.rows = [];
            search.current = -1;
            search.shownQuery = "";
            dropdown.close();
            return;
        }

        // A new query, or one whose selection the user never moved, starts at its first result.
        const kept = search.picked && search.shownQuery === search.query;
        const before = kept ? search.rows : [];
        search.picked = kept;
        search.groups = Results.groups(search.app, search.query, search.unfolded);
        search.rows = Results.rows(search.groups);
        search.current = Results.keptIndex(before, search.current, search.rows);
        search.shownQuery = search.query;

        if (search.rows.length === 0)
            dropdown.close();
        else if (!search.dismissed)
            dropdown.open();
    }

    function move(step: int): void {
        if (!dropdown.visible) {
            if (search.rows.length > 0)
                dropdown.open();
            return;
        }

        let next = search.current;

        do
            next += step;
        while (next >= 0 && next < search.rows.length && !Results.selectable(search.rows[next]))

        if (next >= 0 && next < search.rows.length) {
            search.current = next;
            search.picked = true;
            results.positionViewAtIndex(next, ListView.Contain);
        }
    }

    function open(target: var): void {
        if (!target)
            return;

        if (target.kind === "unfold") {
            search.unfolded = search.unfolded.concat([target.group]);
            search.update();
            return;
        }

        const app = search.app;
        dropdown.close();

        switch (target.kind) {
        case "section":
            app.showSection(target.section);
            break;
        case "settings":
            app.showSettings(target.tab);
            break;
        case "option":
            app.revealOption("options", target.name, app.optionModel, search.query);
            break;
        case "configured":
            app.revealOption("configured", target.name, app.configuredModel, search.query);
            break;
        case "home":
            app.revealOption("home", target.name, app.homeModel, search.query);
            break;
        case "related":
            if (target.home)
                app.revealOption("home", target.hit.target, app.homeModel, target.hit.label);
            else
                app.revealOption("options", target.hit.target, app.optionModel, target.hit.target);
            break;
        case "package":
            app.showPackage(target.attr);
            break;
        case "recipe":
            Recipes.show(app, target.id);
            break;
        case "function":
            app.showFunction(target.path);
            break;
        case "source":
            app.searchModel.open_hit(target.file, target.line);
            break;
        case "search":
            search.showSearch(target.section, target.query);
            break;
        case "rebuild":
            search.started(app.systemModel.rebuild(target.mode));
            break;
        case "update-inputs":
            search.started(app.systemModel.update_lock([]));
            break;
        case "setup":
            app.setupOpen = true;
            break;
        case "tour":
            app.tour.start();
            break;
        }
    }

    function showSearch(section: string, query: string): void {
        const app = search.app;

        if (section === "options") {
            app.optionQuery = query;
            app.optionModel.search(query);
        } else if (section === "configured") {
            app.configuredQuery = query;
            app.configuredModel.search(query);
        } else if (section === "home") {
            app.homeQuery = query;
            app.homeModel.search(query);
        } else if (section === "packages") {
            app.packageQuery = query;
            app.packageView = "packages";
            app.packageModel.search(query);
        } else if (section === "functions") {
            app.functionQuery = query;
            app.functionModel.reset();
            app.functionModel.search(query);
        }
        app.showSection(section);
    }

    function started(error: string): void {
        search.message = error;

        if (error.length === 0)
            search.app.showSection("log");
    }

    function focusSearch(): void {
        field.forceActiveFocus();
    }

    spacing: Kirigami.Units.smallSpacing

    onFunctionsReadyChanged: {
        if (search.functionsReady && search.query.length > 0)
            search.update();
    }

    SearchField {
        id: field

        Layout.fillWidth: true
        placeholderText: qsTr("Search options, packages, recipes and more")
        Accessible.name: qsTr("Search everything")

        onTextEdited: debounce.restart()
        onAccepted: {
            debounce.stop();

            if (dropdown.opened && search.current >= 0 && field.text.trim() === search.query)
                search.open(Results.targetOf(search.rows[search.current]));
            else
                search.refresh();
        }
        // The shortcut of the window would take the key.
        Keys.onShortcutOverride: event => event.accepted = event.key === Qt.Key_Escape && dropdown.opened
        Keys.onDownPressed: search.move(1)
        Keys.onUpPressed: search.move(-1)
        Keys.onEscapePressed: event => {
            if (dropdown.opened) {
                dropdown.close();
                event.accepted = true;
            } else {
                event.accepted = false;
            }
        }

        FieldMenu {
            target: field
        }

        Timer {
            id: debounce

            interval: 200

            onTriggered: search.refresh()
        }

        Controls.Popup {
            id: dropdown

            y: field.height + Kirigami.Units.smallSpacing
            width: field.width
            padding: 1
            // The field keeps the focus: typing goes on while it is open.
            focus: false
            closePolicy: Controls.Popup.CloseOnPressOutsideParent
            Kirigami.Theme.colorSet: Kirigami.Theme.View
            Kirigami.Theme.inherit: false

            background: Kirigami.ShadowedRectangle {
                color: Kirigami.Theme.backgroundColor
                radius: Kirigami.Units.cornerRadius
                border.width: 1
                border.color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.25)

                shadow {
                    size: Kirigami.Units.largeSpacing * 2
                    yOffset: Kirigami.Units.smallSpacing / 2
                    color: Qt.rgba(0, 0, 0, 0.18)
                }
            }
            contentItem: ListView {
                id: results

                implicitHeight: Math.min(results.contentHeight, Kirigami.Units.gridUnit * 24)
                clip: true
                model: search.rows
                boundsBehavior: Flickable.StopAtBounds

                delegate: ResultRow {
                    id: resultRow

                    current: resultRow.index === search.current
                    scrollInset: scrollBar.size < 1 ? scrollBar.width : 0

                    onChosen: target => search.open(target)
                }
                Controls.ScrollBar.vertical: Controls.ScrollBar {
                    id: scrollBar
                }

                // A plain ListView jumps a whole step per wheel notch.
                Kirigami.WheelHandler {
                    target: results
                    filterMouseEvents: true
                }
            }

            onAboutToShow: search.dismissed = false
            onAboutToHide: search.dismissed = search.rows.length > 0
        }
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: search.query.length > 0 && search.rows.length === 0
        text: qsTr("Nothing found for “%1”.").arg(search.query)
        textFormat: Text.PlainText
        horizontalAlignment: Text.AlignHCenter
        opacity: 0.75
    }

    InlineMessage {
        Layout.fillWidth: true
        visible: search.message.length > 0
        type: Kirigami.MessageType.Error
        text: Helpers.richText(search.message)
    }

    Connections {
        function onState_changed(): void {
            const commands = search.app.packageModel.overview_commands;

            if (search.query.length > 0 && commands.command === search.query && commands.attrs.length > 0 && !search.groups.some(found => found.key === "commands"))
                search.update();
        }

        target: search.app.packageModel
    }

    Connections {
        function onState_changed(): void {
            if (search.query.length > 0 && search.app.searchModel.flake_hits.query === search.query)
                search.update();
        }

        target: search.app.searchModel
    }
}
