pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "helpers.js" as Helpers
import "tour.js" as Steps

// Watches what the user does. It never writes, builds or activates anything itself.
Item {
    id: tour

    required property var app
    readonly property var system: tour.app.systemModel
    readonly property var changes: tour.app.changeModel
    readonly property bool usable: tour.app.tourModel !== null && !tour.app.programOutdated
    readonly property var saved: tour.usable ? tour.app.tourModel.progress : ({
            status: "done",
            step: ""
        })
    readonly property bool available: tour.usable && tour.system.flake.length > 0 && tour.system.host.length > 0
    readonly property bool offered: tour.available && !tour.active && tour.system.target_error.length === 0 && (tour.saved.status === "new" || tour.saved.status === "running")
    readonly property bool homeSettled: tour.system.home_state !== "unknown" && (tour.system.home_state !== "available" || tour.app.homeModel.size > 0 || tour.app.homeModel.error.length > 0)
    readonly property bool loaded: tour.system.target_ready && tour.app.optionModel.size > 0 && tour.changes.ready && tour.homeSettled
    readonly property string waiting: Steps.waiting(tour.system, tour.loaded)
    readonly property string target: tour.app.drafts.target
    property bool active: false
    // The page of a resumed step opens once its option is known.
    property bool arriving: false
    property string step: "welcome"
    property string option: ""
    property string specialisation: ""
    property bool staged: false
    property bool stagedBefore: false
    property bool previewed: false
    property bool revealed: false
    property bool overflowed: false
    readonly property int position: Steps.names.indexOf(tour.step)
    readonly property var pages: tour.active ? Array.from(tour.app.pageStack.items) : []
    readonly property var topPage: tour.pages[tour.pages.length - 1] ?? null
    readonly property var details: tour.topPage?.isOptionDetails === true ? tour.topPage : null
    readonly property string openOption: tour.details?.optionName ?? ""
    readonly property string openScope: tour.details?.specialisation ?? ""
    readonly property bool openPreview: tour.topPage?.isPreview === true
    readonly property int revision: tour.changes?.revision ?? 0
    readonly property var suggestion: {
        void tour.app.optionModel.revision;
        void tour.app.homeModel.revision;
        return tour.active && tour.loaded ? Steps.suggestion(tour.app) : null;
    }
    readonly property var view: ({
            system: tour.system,
            suggestion: tour.suggestion,
            option: tour.option,
            staged: tour.staged,
            stagedBefore: tour.stagedBefore,
            typed: tour.details?.dirty === true,
            editable: tour.details?.editable !== false,
            previewed: tour.previewed,
            overflowed: tour.overflowed
        })
    readonly property string anchorKey: Steps.anchor(tour.step, tour.view)
    readonly property var spot: Steps.spot(tour.pages, tour.anchorKey)
    readonly property bool astray: tour.anchorKey.length > 0 && tour.spot === null
    readonly property bool canContinue: {
        if (tour.waiting.length > 0)
            return false;
        switch (tour.step) {
        case "find":
            return false;
        case "read":
            return tour.details !== null;
        case "stage":
            return tour.staged || tour.stagedBefore;
        case "review":
            return tour.previewed;
        default:
            return true;
        }
    }
    readonly property alias frame: outline

    function start(): void {
        if (!tour.available || tour.active)
            return;

        const from = Steps.resumed(tour.saved, tour.target);
        tour.option = from.option;
        tour.specialisation = from.specialisation;
        tour.staged = from.staged;
        tour.active = true;
        tour.setStep(from.step);
        tour.arriving = true;
        tour.arrive();
    }

    function arrive(): void {
        if (!tour.arriving || !(tour.loaded || tour.step === "welcome"))
            return;

        tour.arriving = false;
        tour.staged = tour.staged && tour.isStaged();
        tour.stagedBefore = !tour.staged && tour.isStaged();
        tour.open();
    }

    function skip(): void {
        tour.leave(tour.step === "end" ? "done" : "skipped");
    }

    function finish(): void {
        tour.leave("done");
    }

    function unstage(): void {
        tour.changes.unstage(Helpers.changeKey("option", tour.option, tour.specialisation));
        tour.finish();
    }

    function leave(status: string): void {
        tour.active = false;
        tour.arriving = false;
        tour.save(status);
    }

    // The answer on the card, which keeps the step of an interrupted tour.
    function decline(): void {
        tour.app.tourModel.save(Object.assign({}, tour.saved, {
            status: "skipped"
        }));
    }

    function next(): void {
        if (tour.canContinue)
            tour.move(1);
    }

    function back(): void {
        tour.move(-1);
    }

    function move(by: int): void {
        const step = Steps.names[tour.position + by];

        if (step === undefined)
            return;

        tour.setStep(step);
        tour.open();
    }

    function setStep(step: string): void {
        tour.step = step;
        tour.previewed = false;
        tour.save("running");
    }

    function save(status: string): void {
        tour.app.tourModel.save({
            status: status,
            step: tour.step,
            target: tour.target,
            option: tour.option,
            specialisation: tour.specialisation,
            staged: tour.staged
        });
    }

    function isStaged(): bool {
        return tour.option.length > 0 && ["set", "reset"].includes(tour.changes.setting(tour.option, tour.specialisation).state);
    }

    function open(): void {
        switch (tour.step) {
        case "welcome":
            tour.app.showSection("overview");
            break;
        case "find":
            tour.openSearch();
            break;
        case "read":
        case "stage":
            tour.openDetails();
            break;
        default:
            tour.app.showSection("changes");

            if (tour.step === "apply")
                tour.app.showPreview();
        }
    }

    function openSearch(): void {
        const found = tour.suggestion;

        if (found?.section === "home") {
            tour.app.homeQuery = found.query;
            tour.app.homeModel.search(found.query);
        } else if (found) {
            tour.app.optionQuery = found.query;
            tour.app.optionModel.search(found.query);
        }

        tour.app.showSection(found?.section ?? "options");
    }

    function openDetails(): void {
        const home = tour.option.startsWith("home-manager.users.");
        const model = home ? tour.app.homeModel : tour.app.optionModel;

        if (model.details(tour.option).name === undefined) {
            tour.setStep("find");
            tour.openSearch();
        } else if (tour.openOption !== tour.option) {
            tour.app.showSection(home ? "home" : "options");
            tour.app.showOption(tour.option, model, tour.specialisation);
        }
    }

    function follow(): void {
        if (!tour.active || tour.arriving)
            return;

        if (tour.openPreview && tour.step === "review")
            tour.previewed = true;

        if (!["find", "read", "stage"].includes(tour.step))
            return;

        if (tour.details === null) {
            if (tour.step !== "find")
                tour.setStep(tour.staged ? "review" : "find");
            return;
        }

        if (!tour.staged && (tour.option !== tour.openOption || tour.specialisation !== tour.openScope)) {
            tour.option = tour.openOption;
            tour.specialisation = tour.openScope;
            tour.stagedBefore = tour.isStaged();
            tour.save("running");
        }

        if (tour.step === "find")
            tour.setStep("read");
    }

    function watchStaged(): void {
        if (!tour.active || tour.arriving || !tour.changes.ready)
            return;

        const isStaged = tour.isStaged();
        const staged = isStaged && !tour.stagedBefore;
        tour.stagedBefore = tour.stagedBefore && isStaged;

        if (staged === tour.staged)
            return;

        tour.staged = staged;
        tour.save("running");
    }

    function place(): void {
        const spot = tour.spot;
        const isAction = spot !== null && typeof spot.anchor.mapToItem !== "function";
        const button = isAction ? Steps.buttonOf(spot.page.globalToolBarItem, spot.anchor) : null;
        const row = tour.step === "find" && spot !== null ? tour.suggestedRow(spot.page) : null;
        const item = row ?? (isAction ? button ?? spot.page.globalToolBarItem : spot?.anchor ?? null);
        tour.overflowed = isAction && button === null;

        if (item !== null && !tour.revealed && item.height > 0) {
            tour.revealed = true;
            tour.reveal(spot.page, item);
        }

        outline.area = item ? Steps.shownPart(item, tour) : null;
    }

    function suggestedRow(page: var): Item {
        const list = page.flickable as ListView;

        for (let index = 0; tour.suggestion !== null && index < (list?.count ?? 0); index++) {
            const row = list.itemAtIndex(index);

            // qmllint disable missing-property
            if (row?.["name"] === tour.suggestion.name)
                // qmllint enable missing-property
                return row;
        }

        return null;
    }

    function reveal(page: var, item: var): void {
        const content = page.flickable?.contentItem;

        if (typeof page.ensureVisible !== "function" || !Steps.isInside(item, content))
            return;

        const at = item.mapToItem(content, 0, 0);
        page.ensureVisible(item, at.x - item.x, at.y - item.y);
    }

    anchors.fill: parent
    z: 1

    onLoadedChanged: tour.arrive()
    onTopPageChanged: Qt.callLater(tour.follow)
    onOpenOptionChanged: Qt.callLater(tour.follow)
    onOpenScopeChanged: Qt.callLater(tour.follow)
    // Deferred: never call back into a model from inside its own signal.
    onRevisionChanged: Qt.callLater(tour.watchStaged)
    onAnchorKeyChanged: tour.revealed = false
    onTargetChanged: {
        if (!tour.active)
            return;

        tour.option = "";
        tour.specialisation = "";
        tour.staged = false;
        tour.setStep(tour.step === "welcome" ? "welcome" : "find");
        tour.arriving = true;
        Qt.callLater(tour.arrive);
    }

    Connections {
        // Each frame, so the frame follows a scrolled or resized page without a position of its own.
        function onAfterAnimating(): void {
            tour.place();
        }

        enabled: tour.active
        target: tour.Window.window
    }

    Rectangle {
        id: outline

        property var area: null
        readonly property real gap: Kirigami.Units.smallSpacing

        objectName: "tourFrame"
        visible: tour.active && outline.area !== null
        x: Math.max(0, (outline.area?.x ?? 0) - outline.gap)
        y: Math.max(0, (outline.area?.y ?? 0) - outline.gap)
        width: Math.min(tour.width, (outline.area?.x ?? 0) + (outline.area?.width ?? 0) + outline.gap) - outline.x
        height: Math.min(tour.height, (outline.area?.y ?? 0) + (outline.area?.height ?? 0) + outline.gap) - outline.y
        color: "transparent"
        radius: Kirigami.Units.cornerRadius
        border.width: 2
        border.color: Kirigami.Theme.highlightColor
    }
}
