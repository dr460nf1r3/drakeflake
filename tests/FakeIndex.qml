import QtQuick

QtObject {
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

    function is_known(name: string): bool {
        return index.names.includes(name);
    }

    function details(name: string): var {
        return index.is_known(name) ? {
            name: name
        } : {};
    }

    function search(text: string): void {
        index.searched = text;
    }
}
