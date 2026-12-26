import QtQuick

// The names of a model that is loaded with options or packages.
FakeModel {
    id: index

    property int size: 0
    property string error: ""
    property var names: []
    property string searched: ""

    signal state_changed

    function load(names: var): void {
        index.names = names;
        index.size = names.length;
        index.state_changed();
    }

    function details(name: string): var {
        return index.like("details", index.names.includes(name) ? {
            name: name,
            userFiles: []
        } : {});
    }

    function search(text: string): void {
        index.searched = text;
    }

    helpers: ["load", "names", "searched"]
}
