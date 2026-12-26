import "../packages/lists.js" as Lists

DependencyRow {
    id: row

    required property DependencyTree tree

    uses: {
        void row.tree.dependencies.revision;
        return row.current && !row.isRest ? row.tree.dependencies.uses(row.path) : null;
    }
    // The list of the selected system, which can be another one than this machine.
    removable: {
        void row.tree.app.packageModel.revision;
        return row.uses !== null && row.uses.listed && Lists.isKnown(row.tree.app.packageModel, row.name);
    }
    known: {
        void row.tree.app.packageModel.revision;
        return row.uses !== null && row.tree.app.packageModel.details(row.name).known === true;
    }
    busy: row.tree.app.systemModel.running

    onOpenToggled: {
        row.tree.view.currentIndex = row.index;
        row.tree.dependencies.toggle(row.index);
    }
    onStartRequested: {
        row.tree.dependencies.start_here(row.path);
        row.tree.reset();
    }
    onFirstRequested: row.tree.goTo(row.tree.dependencies.first_of(row.path))
    onEvidenceRequested: row.tree.dependencies.find_evidence(row.index)
    onEvidenceCancelled: row.tree.dependencies.cancel_evidence()
    onCopyRequested: row.tree.copy(row.path)
    onOptionRequested: row.tree.app.showOption(row.uses.option)
    onRemoveRequested: Lists.remove(row.tree.app, row.name)
    onDetailsRequested: row.tree.app.showPackage(row.name)
    onLogRequested: row.tree.showLog(row.path)
}
