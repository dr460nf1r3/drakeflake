import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers

// The version that was built by hand is in nixpkgs by now, or an older one stays behind it.
PackagesNotice {
    id: notice

    required property var app
    // Only about this package. Empty for all.
    property string attr: ""
    readonly property var found: {
        void notice.app.customiseModel?.revision;
        void notice.app.changeModel?.revision;
        return notice.app.customiseModel?.caught_up() ?? {};
    }

    function describe(attr: string): string {
        const versions = notice.found[attr];
        return Helpers.fill(qsTr("nixpkgs has %1 %2 now. Your customisation still builds version %3."), attr, versions.nixpkgs, versions.own);
    }

    objectName: "caughtUpNotice"
    Layout.fillWidth: true
    names: Object.keys(notice.found).filter(attr => notice.attr.length === 0 || notice.attr === attr)
    label: attr => notice.names.length === 1 ? qsTr("Use the One of nixpkgs") : qsTr("Use %1 of nixpkgs").arg(attr)
    iconName: "edit-undo"
    type: Kirigami.MessageType.Information
    text: Helpers.richLines(notice.names.map(attr => notice.describe(attr)))

    onPicked: attr => notice.app.customiseModel.use_nixpkgs_version(attr)
}
