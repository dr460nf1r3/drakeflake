import QtQuick

// An option model that answers a search by its words and one by its intent.
FakeTop {
    id: index

    property var hits_by_intent: []
    property bool some_words: false

    function top(query: string, count: int): var {
        return index.like("top", {
            rows: index.hits > 0 ? index.rows : [],
            total: index.hits,
            any_word: index.some_words
        });
    }

    function related(query: string, count: int): var {
        return index.like("related", index.hits_by_intent);
    }

    helpers: ["rows", "hits", "hits_by_intent", "some_words"]
}
