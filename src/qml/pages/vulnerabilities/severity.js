.pragma library

// The limits of the CVSS 3 rating.
const CRITICAL = 9;
const HIGH = 7;

function text(score) {
    if (score <= 0)
        return qsTr("no score");

    const value = score.toLocaleString(Qt.locale(), "f", 1);

    if (score >= CRITICAL)
        return qsTr("critical %1").arg(value);

    return score >= HIGH ? qsTr("high %1").arg(value) : value;
}

function tone(score) {
    if (score >= CRITICAL)
        return "negative";

    return score >= HIGH ? "warning" : "neutral";
}
