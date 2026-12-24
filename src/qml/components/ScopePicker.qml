pragma ComponentBehavior: Bound

import QtQuick

FilterPicker {
    id: picker

    required property var changes
    required property string specialisation
    // The choices outside of a specialisation, with the value of the current one.
    required property var general
    required property string generalValue
    property bool specialisationsAllowed: true
    readonly property string prefix: "specialisation:"
    readonly property var known: {
        void picker.changes.revision;

        const names = picker.specialisationsAllowed ? picker.changes.specialisations() : [];
        return picker.specialisation.length > 0 && !names.includes(picker.specialisation) ? names.concat([picker.specialisation]) : names;
    }
    readonly property alias dialog: nameDialog

    signal generalPicked(string value)
    signal specialisationPicked(string name)

    options: {
        const named = picker.known.map(name => ({
                    value: picker.prefix + name,
                    label: qsTr("Specialisation %1").arg(name)
                }));
        const create = {
            value: "new:",
            label: qsTr("New Specialisation…")
        };
        return picker.general.concat(named, picker.specialisationsAllowed ? [create] : []);
    }
    currentValue: picker.specialisation.length > 0 ? picker.prefix + picker.specialisation : picker.generalValue

    onPicked: value => {
        if (value === "new:")
            nameDialog.show();
        else if (value.startsWith(picker.prefix))
            picker.specialisationPicked(value.slice(picker.prefix.length));
        else
            picker.generalPicked(value);
    }

    SpecialisationDialog {
        id: nameDialog

        changes: picker.changes

        onNamed: name => picker.specialisationPicked(name)
    }
}
