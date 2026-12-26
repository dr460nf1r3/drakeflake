import QtQuick

FakeModel {
    id: fake

    property var state: null
    property bool active: false
    property var impact: null
    property bool comparing: false
    property string impact_error: ""
    property var review: []
    property bool reviewing: false
    property string refusal: ""
    property string problem: ""
    property bool undone: false
    property var calls: []

    function load(): void {
        fake.calls = fake.calls.concat("load");
    }

    function load_impact(): void {
        fake.calls = fake.calls.concat("impact");
    }

    function not_now(): void {
        fake.calls = fake.calls.concat("not now");
        fake.state = Object.assign({}, fake.state, {
            asked: true
        });
    }

    function start_review(everything: bool): void {
        fake.calls = fake.calls.concat("review " + everything);
    }

    function undo(): void {
        fake.calls = fake.calls.concat("undo");
    }

    function commit(subject: string): var {
        return {
            short: "2222222",
            subject: subject,
            date: 1766480000
        };
    }

    // One entry of `inDefault` for each save.
    function start(inDefault: var): void {
        fake.calls = [];
        fake.problem = "";
        fake.refusal = "";
        fake.review = [];
        fake.undone = false;
        fake.active = true;
        fake.state = fake.like("state", {
            generation: 41,
            default_generation: 42,
            saves: inDefault.map(isIn => ({
                        commit: fake.commit("<b>save</b>"),
                        body: "networking.hostName",
                        in_default: isIn
                    }))
        });
    }

    of: "RescueModel"
    helpers: ["calls", "commit", "start"]
}
