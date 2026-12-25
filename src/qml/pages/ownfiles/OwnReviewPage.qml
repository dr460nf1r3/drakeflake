import org.kde.kirigami as Kirigami

import "../review"

ReviewPage {
    id: page

    readonly property var ownFiles: page.app.ownFilesModel
    readonly property var own: page.ownFiles.view

    title: qsTr("Review File Changes")
    plan: page.own.plan
    busy: page.own.planning
    refused: page.plan.length === 0 && !page.detailed
    refusal: page.own.error
    problem: page.plan.length > 0 ? page.own.error : ""
    notes: page.own.notes
    noteType: Kirigami.MessageType.Warning
    commitNote: page.own.moves ? qsTr("Either all of these files change, or none. An automatic commit holds all of them.") : qsTr("The changes are not committed.")
    detailed: page.own.outcome.state.length > 0

    onConfirmed: page.ownFiles.apply_plan()
    onClosed: {
        page.ownFiles.drop_plan();

        if (outcome.settled)
            page.ownFiles.dismiss();

        page.app.pageStack.removePage(page);
    }

    OutcomeMessage {
        id: outcome

        app: page.app
    }
}
