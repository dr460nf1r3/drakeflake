import QtQuick

// Records the calls of the pages in place of `pinsModel`.
FakeModel {
    id: pins

    property string job: ""
    property string error: ""
    property string failed: ""
    property var found: null
    property var newest: ({})
    property string current: ""
    property var hardware: null
    property var modules: null
    property var calls: []

    function note(call: string): void {
        pins.calls = pins.calls.concat([call]);
    }

    function reset(): void {
        pins.job = "";
        pins.error = "";
        pins.failed = "";
        pins.found = null;
        pins.newest = {};
        pins.current = "";
        pins.hardware = null;
        pins.modules = null;
        pins.calls = [];
    }

    function look_up(attr: string, source: string): void {
        pins.note("look_up " + attr + " " + source);
        pins.job = "look-up";
    }

    function take(text: string): void {
        pins.note("take " + text);
        pins.found = null;
    }

    function forget(): void {
        pins.found = null;
        pins.error = "";
    }

    function check(): void {
        pins.note("check");
    }

    function update(source: string): void {
        pins.note("update " + source);
    }

    function find_modules(): void {
        pins.note("find_modules");
    }

    function cancel(): void {
        pins.note("cancel");
    }

    function dismiss(): void {
        pins.error = "";
        pins.current = "";
    }

    of: "PinsModel"
    helpers: ["calls", "note", "reset"]
}
