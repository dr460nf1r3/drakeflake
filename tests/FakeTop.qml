import QtQuick

// A model that answers each search of the overview with the same rows.
FakeModel {
    id: index

    property int size: 0
    property var rows: []
    property int hits: 0

    function top(query: string, count: int): var {
        return index.like("top", {
            rows: index.hits > 0 ? index.rows : [],
            total: index.hits
        });
    }

    of: "OptionModel"
    helpers: ["rows", "hits"]
}
