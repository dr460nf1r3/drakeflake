pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "columns.js" as Columns

ListView {
    id: table

    // The rows in the order to show, filtered and sorted by the page.
    property var rows: []
    property string sortColumn: "node"
    property bool sortDescending: false
    // Open details by node name.
    property var expanded: ({})
    property var selected: []
    property bool checking: false
    property bool loading: false
    property bool deploying: false
    property bool rollingBack: false
    property bool bootstrapping: false
    // The fleet model's `log`, and why the last log or terminal of `refusal.node` did not start.
    property var log: ({})
    property var refusal: ({})
    readonly property real cellSpacing: Kirigami.Units.largeSpacing
    readonly property real tagPadding: Kirigami.Units.largeSpacing * 1.5
    readonly property real iconWidth: Kirigami.Units.iconSizes.small + Kirigami.Units.smallSpacing
    // An IconButton pads its icon to a target of 24 pixels, so a smaller slot shrinks the icon.
    readonly property real actionSlot: Math.max(24, Kirigami.Units.iconSizes.sizeForLabels)
    readonly property real actionSpacing: Kirigami.Units.smallSpacing
    readonly property var actionButtons: Columns.actionButtons(table.rows)
    // Each column's full width, measured from its header and its widest cell.
    readonly property var measured: table.columnWidths(table.rows)
    // The row padding, the check box, the action cell and the spacing after the check box.
    readonly property real fixedWidth: Kirigami.Units.largeSpacing * 2 + table.measured.select + table.measured.actions + table.cellSpacing
    readonly property real rowWidth: table.width - (scrollBar.visible ? scrollBar.width : 0)
    readonly property var shown: Columns.fitting(table.measured, table.rowWidth - table.fixedWidth, table.cellSpacing, table.rows)
    readonly property real spare: Math.max(0, table.rowWidth - table.fixedWidth - table.shown.reduce((sum, column) => sum + table.measured[column] + table.cellSpacing, 0))
    // Node takes the spare width, so the action cell ends at the right edge.
    readonly property var widths: Object.assign({}, table.measured, {
        node: table.measured.node + table.spare
    })

    signal sortRequested(string column)
    signal toggleRequested(string name)
    signal tagChosen(string tag)
    signal selectToggled(string name, bool on)
    signal checkRequested(string name)
    signal helpRequested(string anchor)
    signal rollbackRequested(string name, var record)
    signal logRequested(string name, string unit)
    signal terminalRequested(string name)
    signal bootstrapRequested(string name)

    // A new count resets the list, so the row at the top is put back in its place.
    function takeCount(): void {
        if (table.count === table.rows.length)
            return;
        const edge = table.contentY + (table.headerItem?.height || 0);
        const index = table.indexAt(0, edge);
        const top = table.itemAtIndex(index);
        const offset = top ? edge - top.y : 0;
        table.model = table.rows.length;
        if (index <= 0 && offset === 0)
            return;
        table.positionViewAtIndex(Math.min(index, table.count - 1), ListView.Beginning);
        table.contentY += offset;
        table.returnToBounds();
    }

    // A header never elides, so its column holds the bold title and the sort arrow.
    function headerWidth(title: string): real {
        return Math.ceil(headerMetrics.advanceWidth(title)) + Kirigami.Units.iconSizes.small + Kirigami.Units.smallSpacing * 2;
    }

    // Tags use the small font, which is not the smaller one on every platform.
    function textWidth(text: string): real {
        return Math.max(metrics.advanceWidth(text), tagMetrics.advanceWidth(text));
    }

    // Each column fits its widest cell, within the limits of columns.js.
    function columnWidths(rows: var): var {
        const unit = Kirigami.Units.gridUnit;
        const result = {
            select: unit * 1.5,
            actions: Columns.actionsWidth(table.actionButtons, table.actionSlot, table.actionSpacing)
        };
        for (const column of Columns.columns()) {
            const title = table.headerWidth(column.title);
            let widest = title;
            for (const row of rows) {
                const texts = Columns.texts(column.id, row);
                const width = texts.reduce((sum, text) => sum + table.textWidth(text) + table.tagPadding, 0) + Kirigami.Units.smallSpacing * Math.max(0, texts.length - 1);
                const icon = column.id === "node" || (column.id === "online" && row.checking === true) ? table.iconWidth : 0;
                widest = Math.max(widest, width + icon);
            }
            result[column.id] = Math.max(Math.min(Math.max(widest, column.min * unit), column.max * unit), title);
        }
        return result;
    }

    objectName: "fleetTable"
    model: 0
    clip: true
    // The columns that do not fit are hidden, so the table never scrolls sideways.
    contentWidth: table.width
    flickableDirection: Flickable.VerticalFlick
    boundsBehavior: Flickable.StopAtBounds
    headerPositioning: ListView.OverlayHeader

    Controls.ScrollBar.vertical: Controls.ScrollBar {
        id: scrollBar

        // A transparent bar still takes the clicks meant for the last button of a row.
        visible: scrollBar.size < 1
    }
    header: NodeTableHeader {
        z: 2
        width: table.width
        widths: table.widths
        shown: table.shown
        cellSpacing: table.cellSpacing
        sortColumn: table.sortColumn
        sortDescending: table.sortDescending

        onSortRequested: column => table.sortRequested(column)
    }
    // The model is only the count, so a new array of rows keeps the delegates, their focus and the place.
    delegate: NodeTableRow {
        id: nodeRow

        required property int index

        modelData: table.rows[nodeRow.index] || ({
                name: "",
                target: ""
            })
        width: table.rowWidth
        tableWidth: table.rowWidth
        widths: table.widths
        shown: table.shown
        actionSlot: table.actionSlot
        actionSpacing: table.actionSpacing
        actionButtons: table.actionButtons
        cellSpacing: table.cellSpacing
        expanded: table.expanded[nodeRow.modelData.name] === true
        checking: table.checking
        loading: table.loading
        deploying: table.deploying
        rollingBack: table.rollingBack
        bootstrapping: table.bootstrapping
        selected: table.selected.includes(nodeRow.modelData.name)
        log: table.log
        refusal: table.refusal.node === nodeRow.modelData.name ? table.refusal.text : ""

        onToggleRequested: name => table.toggleRequested(name)
        onTagChosen: tag => table.tagChosen(tag)
        onSelectToggled: (name, on) => table.selectToggled(name, on)
        onCheckRequested: name => table.checkRequested(name)
        onHelpRequested: anchor => table.helpRequested(anchor)
        onRollbackRequested: (name, record) => table.rollbackRequested(name, record)
        onLogRequested: (name, unit) => table.logRequested(name, unit)
        onTerminalRequested: name => table.terminalRequested(name)
        onBootstrapRequested: name => table.bootstrapRequested(name)
    }

    onRowsChanged: table.takeCount()
    Component.onCompleted: table.takeCount()

    FontMetrics {
        id: metrics
    }

    FontMetrics {
        id: tagMetrics

        font: Kirigami.Theme.smallFont
    }

    FontMetrics {
        id: headerMetrics

        font.bold: true
    }
}
