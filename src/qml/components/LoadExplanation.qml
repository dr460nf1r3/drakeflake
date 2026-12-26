// Why the last load failed. The page around it already shows an error that nothing is known about.

ErrorExplanation {
    id: explanation

    readonly property var failure: explanation.app.consoleModel?.explanations.load ?? null

    explained: explanation.failure?.key === "unknown" ? null : explanation.failure
}
