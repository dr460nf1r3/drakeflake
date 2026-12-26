pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "places.js" as Places

Kirigami.InlineMessage {
    id: hint

    required property var details
    readonly property var app: hint.details.app
    readonly property string place: hint.details.specialisation
    readonly property string specialisation: Places.isSpecialisation(hint.place) ? hint.place : ""
    readonly property bool home: hint.place.startsWith("home:")
    // The options of one user are loaded. Those of another user have the same names.
    readonly property string loadedUser: hint.home ? hint.app.systemModel.home_user : ""
    readonly property string loadedPrefix: hint.home ? "home-manager.users." + hint.loadedUser + "." : ""
    readonly property var options: hint.home ? hint.app.homeModel : hint.app.optionModel
    readonly property string found: {
        void hint.options.revision;
        return hint.home && hint.loadedUser.length === 0 ? "" : hint.options.module_for(hint.details.attr, hint.loadedPrefix);
    }
    readonly property var option: {
        void hint.options.revision;
        return hint.found.length > 0 ? hint.options.details(hint.found) : {};
    }
    readonly property string name: hint.home && hint.found.length > 0 ? "home-manager.users." + Places.userOf(hint.place) + "." + hint.found.slice(hint.loadedPrefix.length) : hint.found
    readonly property bool turnedOn: {
        void hint.details.changes.revision;
        const setting = hint.details.changes.setting(hint.name, hint.specialisation);

        if (setting.state === Kinds.stagedSet || setting.state === Kinds.stagedManaged)
            return setting.input === "true";

        return hint.name === hint.found && hint.option.valueDisplay === "true";
    }

    function useModule(): void {
        const changes = hint.details.changes;
        hint.details.stageError = changes.stage_setting(hint.name, hint.option.type, "true", {
            specialisation: hint.specialisation
        });

        if (hint.details.stageError.length === 0 && (hint.details.pkgState === Kinds.stagedAdd || hint.details.pkgState === Kinds.stagedManaged))
            hint.details.stageError = changes.stage_package_in(hint.details.attr, false, hint.place);
    }

    objectName: "moduleHint"
    visible: hint.found.length > 0
    type: Kirigami.MessageType.Information
    text: {
        const module = hint.name.replace(/\.enable$/, "");

        if (hint.turnedOn)
            return Helpers.richText(qsTr("The module %1 is turned on for this package.").arg(module));

        const about = Helpers.guideText(hint.option.description ?? "").split("\n")[0];
        return Helpers.richText(Helpers.fill(qsTr("The module %1 sets this package up and can do more than the package alone. Its description: %2"), module, about));
    }

    actions: [
        Kirigami.Action {
            text: qsTr("Show the Option")
            icon.name: "configure"

            onTriggered: Helpers.showOptionOf(hint.app, hint.name)
        },
        Kirigami.Action {
            objectName: "useModule"
            visible: !hint.turnedOn
            text: qsTr("Use the Module Instead")
            icon.name: "dialog-ok-apply"

            onTriggered: hint.useModule()
        }
    ]
}
