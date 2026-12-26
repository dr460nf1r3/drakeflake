pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "recipes"
import "recipes/words.js" as Words

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var recipes: page.app.recipesModel
    property string query: ""
    property string category: ""
    property string selected: ""
    readonly property bool supported: page.app.systemModel.kind !== "darwin" || (page.recipes.list?.length ?? 1) > 0
    readonly property var all: page.recipes.list ?? []
    readonly property var categories: Words.categories(page.all)
    // The category of another configuration may have no recipe here.
    readonly property string shownCategory: page.categories.some(entry => entry.value === page.category) ? page.category : ""
    readonly property var shown: Words.sorted(page.all.filter(recipe => (page.shownCategory === "" || recipe.category === page.shownCategory) && Words.matches(recipe, page.query)))
    // The first visible recipe, for the way back after a reload.
    property string kept: ""

    function focusSearch(): void {
        searchField.forceActiveFocus();
    }

    // Rows stay as long as the same recipes are listed, so a stage or a new value moves nothing.
    function fill(): void {
        const same = page.shown.length === rows.count && page.shown.every((recipe, index) => rows.get(index).recipeId === recipe.id);
        if (same)
            return;

        if (rows.count > 0)
            page.kept = list.contentY > list.originY ? rows.get(Math.max(0, list.indexAt(0, list.contentY + Kirigami.Units.gridUnit * 3)))?.recipeId ?? "" : "";

        rows.clear();
        for (const recipe of page.shown)
            rows.append({
                recipeId: recipe.id,
                category: recipe.category
            });

        const top = page.shown.findIndex(recipe => recipe.id === page.kept);
        if (top >= 0)
            list.positionViewAtIndex(top, ListView.Beginning);
        page.mark();
    }

    function mark(): void {
        list.currentIndex = page.shown.findIndex(recipe => recipe.id === page.selected);
        if (list.currentIndex >= 0)
            list.positionViewAtIndex(list.currentIndex, ListView.Contain);
    }

    function filter(query: string, category: string): void {
        page.kept = "";
        list.positionViewAtBeginning();
        page.query = query;
        page.category = category;
    }

    function show(id: string): void {
        page.selected = id;
        page.mark();
        Helpers.popTo(page.app.pageStack, page);
        Helpers.push(page.app.pageStack, page.app.createPage(recipePage, {
            recipe: id
        }));
    }

    title: qsTr("Recipes")

    actions: [
        ReloadAction {
            system: page.app.systemModel
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        DebouncedSearchField {
            id: searchField

            objectName: "recipeSearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search recipes, for example games or battery")

            onQueryCommitted: query => page.filter(query.trim(), page.category)
        }

        Flow {
            Layout.fillWidth: true
            visible: page.categories.length > 1

            FilterPicker {
                objectName: "recipeCategory"
                options: [
                    {
                        value: "",
                        label: qsTr("All categories")
                    }
                ].concat(page.categories)
                currentValue: page.shownCategory
                purpose: qsTr("Category")

                onPicked: category => page.filter(page.query, category)
            }
        }
    }

    onShownChanged: page.fill()
    Component.onCompleted: page.fill()

    ListModel {
        id: rows
    }

    Component {
        id: recipePage

        RecipePage {
            app: page.app
        }
    }

    ListView {
        id: list

        objectName: "recipeList"
        model: rows
        currentIndex: -1
        reuseItems: true

        delegate: RecipeRow {
            id: row

            recipe: page.all?.find(recipe => recipe.id === row.recipeId) ?? null

            onClicked: page.show(row.recipeId)
        }

        // The page gets narrower next to an open recipe, and its rows higher.
        onWidthChanged: Qt.callLater(page.mark)

        section {
            property: "category"

            delegate: Kirigami.ListSectionHeader {
                required property string section

                objectName: "recipeSection"
                width: ListView.view.width
                text: Words.category(section)
            }
        }

        LoadingMessage {
            objectName: "recipePlaceholder"
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: rows.count === 0 && !noSystem.visible
            busy: page.supported && page.recipes.list === null
            icon.name: busy ? "" : "search"
            text: {
                if (!page.supported)
                    return qsTr("No recipes for nix-darwin yet");

                return page.recipes.list === null ? qsTr("Loading options…") : qsTr("No matching recipe");
            }
            explanation: page.supported && page.recipes.list !== null ? qsTr("Try fewer or different words.") : ""

            helpfulAction: Kirigami.Action {
                enabled: page.supported && page.recipes.list !== null
                text: qsTr("Clear Search and Filters")
                icon.name: "edit-clear"

                onTriggered: {
                    page.category = "";
                    searchField.clearSearch();
                }
            }
        }

        NoSystemMessage {
            id: noSystem

            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            app: page.app
        }
    }
}
