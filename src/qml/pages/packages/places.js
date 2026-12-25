.pragma library
.import "../../main/helpers.js" as Helpers

// A place is "" for the whole system, "home:alice" or "user:alice" for a user, or the name of a specialisation.
function userOf(place) {
    return place.slice(place.indexOf(":") + 1 || place.length);
}

function isSpecialisation(place) {
    return place.length > 0 && !place.includes(":");
}

// `wholeSystem` is false for a home on its own.
function addLabel(place, wholeSystem) {
    if (isSpecialisation(place))
        return qsTr("Add to Specialisation");

    if (place.length > 0)
        return qsTr("Add to User %1").arg(userOf(place));

    return wholeSystem ? qsTr("Add to System") : qsTr("Add to Your Home");
}

function removeLabel(place, wholeSystem) {
    if (isSpecialisation(place))
        return qsTr("Remove from Specialisation");

    if (place.length > 0)
        return qsTr("Remove from User %1").arg(userOf(place));

    return wholeSystem ? qsTr("Remove from System") : qsTr("Remove from Your Home");
}

function moveLabel(from) {
    return from.length > 0 ? qsTr("Move Here From User %1").arg(userOf(from)) : qsTr("Move Here From the System");
}

function tagLabel(place, leaves) {
    if (isSpecialisation(place))
        return leaves ? qsTr("will leave specialisation %1").arg(place) : qsTr("in specialisation %1").arg(place);

    return leaves ? qsTr("will leave user %1").arg(userOf(place)) : qsTr("for user %1").arg(userOf(place));
}

function changeKey(attr, place) {
    if (place.length === 0 || isSpecialisation(place))
        return Helpers.changeKey("package", attr, place);

    return place.replace(":", "-package:") + ":" + attr;
}

function userScopes(changes, attr) {
    return changes.package_states(attr).filter(scope => scope.state.length > 0 && !isSpecialisation(scope.name));
}

// A specialisation starts from the system.
function isInstalled(info, place) {
    return (info.installedIn ?? []).includes(isSpecialisation(place) ? "" : place);
}
