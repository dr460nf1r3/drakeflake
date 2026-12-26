pragma ComponentBehavior: Bound

import QtQuick

// Shows an option or a package that KRunner found, once the index that holds it is loaded.
Item {
    id: opener

    required property var app
    readonly property var system: opener.app.systemModel
    readonly property var model: opener.section === "packages" ? opener.app.packageModel : opener.section === "home" ? opener.app.homeModel : opener.app.optionModel
    property string section: ""
    property string name: ""
    property string user: ""
    property bool switchingUser: false

    function open(section: string, name: string, user: string): void {
        if (opener.app.setupOpen)
            return;

        opener.section = section;
        opener.name = name;
        opener.user = user;
        opener.switchingUser = false;
        opener.app.showSection(section);
        opener.settle();
    }

    function settle(): void {
        if (opener.name === "")
            return;

        // Whoever opened another page meanwhile is not taken away from it.
        if (opener.app.section !== opener.section) {
            opener.name = "";
            return;
        }

        if (opener.section === "home" && !opener.userReady())
            return;

        if (opener.known())
            opener.show();
        else if (!opener.switchingUser && (opener.model.size > 0 || opener.model.error !== ""))
            opener.search();
    }

    function userReady(): bool {
        if (opener.system.home_state !== "available")
            return false;

        if (opener.user !== opener.system.home_user && opener.system.home_users.includes(opener.user)) {
            // The options of the other user stay until the model is reset.
            opener.switchingUser = true;
            opener.system.select_home_user(opener.user);
            return false;
        }

        return true;
    }

    function known(): bool {
        if (opener.section === "packages")
            return opener.model.is_known(opener.name);
        return opener.model.details(opener.name).name !== undefined;
    }

    function show(): void {
        const name = opener.name;
        opener.name = "";

        if (opener.section === "packages")
            opener.app.showPackage(name);
        else
            opener.app.revealOption(opener.section, name, opener.model, name);
    }

    function search(): void {
        const query = {
            options: "optionQuery",
            home: "homeQuery",
            packages: "packageQuery"
        };
        opener.app[query[opener.section]] = opener.name;

        if (opener.section === "packages")
            opener.app.packageView = "packages";

        opener.model.search(opener.name);
        opener.name = "";
    }

    Connections {
        // Later, since the model that sends the signal is still busy with it.
        function onOption_requested(name: string, user: string): void {
            Qt.callLater(opener.open, user === "" ? "options" : "home", name, user);
        }

        function onPackage_requested(attr: string): void {
            Qt.callLater(opener.open, "packages", attr, "");
        }

        target: opener.app.targetsModel
    }

    Connections {
        function onState_changed(): void {
            if (opener.model.size === 0)
                opener.switchingUser = false;

            Qt.callLater(opener.settle);
        }

        target: opener.name === "" ? null : opener.model
    }

    Connections {
        function onState_changed(): void {
            Qt.callLater(opener.settle);
        }

        target: opener.section === "home" && opener.name !== "" ? opener.system : null
    }
}
