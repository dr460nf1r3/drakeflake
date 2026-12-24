pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Dialogs as Dialogs

// Asks the desktop portal through the setup model because Qt Quick lacks a platform file dialog.
Item {
    id: picker

    required property var setupModel
    required property string purpose
    property string title: ""
    property bool folder: true
    // A file that exists, such as a key, instead of a file to write.
    property bool existing: false
    property string suggestedName: ""
    property string startFolder: ""
    property list<string> nameFilters: [qsTr("Nix files (*.nix)")]
    property string defaultSuffix: "nix"
    property int lastSerial: 0

    signal picked(string path)

    function open(): void {
        if (picker.folder)
            picker.setupModel.pick_folder(picker.purpose, picker.title, picker.startFolder);
        else if (picker.existing)
            picker.setupModel.pick_open_file(picker.purpose, picker.title, picker.startFolder);
        else
            picker.setupModel.pick_save_file(picker.purpose, picker.title, picker.startFolder, picker.suggestedName);
    }

    // A page test may run without a setup model.
    function answer(): var {
        return picker.setupModel ? picker.setupModel.picked : null;
    }

    function localPath(fileUrl: url): string {
        return decodeURIComponent(fileUrl.toString().replace(/^file:\/\//, ""));
    }

    // An empty folder leaves the start to the dialog.
    function folderUrl(path: string): string {
        return path.length > 0 ? "file://" + path.split("/").map(part => encodeURIComponent(part)).join("/") : "";
    }

    function askForFile(): void {
        if (!picker.existing && picker.suggestedName.length > 0)
            fileFallback.selectedFile = fileFallback.currentFolder + "/" + encodeURIComponent(picker.suggestedName);
        fileFallback.open();
    }

    function take(): void {
        const reply = picker.answer();

        if (!reply || reply.serial === picker.lastSerial || reply.purpose !== picker.purpose)
            return;

        picker.lastSerial = reply.serial;

        if (reply.error && picker.folder)
            folderFallback.open();
        else if (reply.error)
            picker.askForFile();
        else if (reply.path)
            picker.picked(reply.path);
    }

    // Answers given before this picker existed are not for it.
    Component.onCompleted: {
        const reply = picker.answer();
        picker.lastSerial = reply ? reply.serial : 0;
    }

    Connections {
        function onState_changed(): void {
            picker.take();
        }

        target: picker.setupModel ?? null
    }

    Dialogs.FolderDialog {
        id: folderFallback

        title: picker.title
        currentFolder: picker.folderUrl(picker.startFolder)

        onAccepted: picker.picked(picker.localPath(folderFallback.selectedFolder))
    }

    Dialogs.FileDialog {
        id: fileFallback

        objectName: "fileFallback"
        title: picker.title
        fileMode: picker.existing ? Dialogs.FileDialog.OpenFile : Dialogs.FileDialog.SaveFile
        nameFilters: picker.nameFilters
        defaultSuffix: picker.defaultSuffix
        currentFolder: picker.folderUrl(picker.startFolder)

        onAccepted: picker.picked(picker.localPath(fileFallback.selectedFile))
    }
}
