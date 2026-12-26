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
    readonly property bool supported: page.app.systemModel.kind !== "darwin"
    readonly property var shown: {
        const found = (page.recipes.list ?? []).filter(recipe => Words.matches(recipe, page.query));
        const name = recipe => Words.category(recipe.category);
        return found.sort((a, b) => name(a).localeCompare(name(b)));
    }

    function focusSearch(): void {
        searchField.forceActiveFocus();
    }

    function show(id: string): void {
        Helpers.popTo(page.app.pageStack, page);
        Helpers.push(page.app.pageStack, page.app.createPage(recipePage, {
            recipe: id
        }));
    }

    title: qsTr("Recipes")

    header: SearchHeader {
        clear: page.app.vibrancy

        DebouncedSearchField {
            id: searchField

            objectName: "recipeSearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search recipes, for example games or battery")

            onQueryCommitted: query => page.query = query.trim()
        }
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
        model: page.shown
        currentIndex: -1

        delegate: RecipeRow {
            id: row

            onClicked: page.show(row.modelData.id)
        }

        section {
            property: "modelData.category"

            delegate: Kirigami.ListSectionHeader {
                required property string section

                width: ListView.view.width
                text: Words.category(section)
            }
        }

        ClearSelection {
            view: list
        }

        LoadingMessage {
            objectName: "recipePlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0 && !noSystem.visible
            busy: page.supported && page.recipes.list === null
            icon.name: busy ? "" : "search"
            text: {
                if (!page.supported)
                    return qsTr("No recipes for nix-darwin yet");

                return page.recipes.list === null ? qsTr("Loading options…") : qsTr("No matching recipe");
            }
        }

        NoSystemMessage {
            id: noSystem

            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            app: page.app
        }
    }
}
