import QtQuick
import QtTest

import "../src/qml/pages/devshells"

Item {
    id: root

    property var choices: []
    property var edited: []

    width: 1000
    height: 900

    FakeDevShells {
        id: fakeModel
    }

    FakeApp {
        id: fakeApp

        devShellsModel: fakeModel

        optionModel: FakeModel {
            function open_in_editor(file: string, line: int): void {
                root.edited = root.edited.concat([file]);
            }

            of: "OptionModel"
        }
        packageModel: FakeTop {
            of: "PackageModel"
        }
    }

    Component {
        id: sheetComponent

        NewShellSheet {
            app: fakeApp

            onReviewRequested: choice => root.choices = root.choices.concat([choice])
        }
    }

    TestCase {
        function init(): void {
            fakeModel.given = {};
            root.choices = [];
            root.edited = [];
        }

        function opened(given: var): var {
            fakeModel.given = given;
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.show();
            tryCompare(sheet, "opened", true);
            return sheet;
        }

        function part(sheet: var, name: string): var {
            return findChild(sheet.contentItem, name);
        }

        function test_anEmptyFolderGetsARepositoryAndNoDirenv(): void {
            const sheet = opened({});
            verify(part(sheet, "createRepository").checked);
            verify(!part(sheet, "noRepository").visible);
            verify(!part(sheet, "allowDirenv").checked);
            sheet.template = "go";
            compare(part(sheet, "templatePackages").text, "go, gopls");
            sheet.add("jq");
            sheet.add("jq");
            sheet.review();
            compare(root.choices, [
                {
                    template: "go",
                    packages: ["jq"],
                    repository: true,
                    allow: false
                }
            ]);
        }

        function test_aFolderWithFilesIsWarnedAboutNoGit(): void {
            const sheet = opened({
                contents: "files"
            });
            verify(!part(sheet, "createRepository").checked);
            verify(part(sheet, "noRepository").visible);
        }

        function test_aRepositoryIsNotCreatedTwice(): void {
            const sheet = opened({
                repository: true
            });
            verify(!part(sheet, "createRepository").visible);
            verify(!part(sheet, "noRepository").visible);
            sheet.review();
            compare(root.choices[0].repository, false);
        }

        function test_anEnvrcOfTheUserIsShownAndNeverAllowed(): void {
            const sheet = opened({
                envrc: "<b>use nix</b>"
            });
            verify(!part(sheet, "allowDirenv").visible);
            verify(part(sheet, "existingEnvrc").visible);
            compare(part(sheet, "existingEnvrc").text, "<b>use nix</b>");
            sheet.review();
            compare(root.choices[0].allow, false);
        }

        function test_aFlakeGetsLinesToPaste(): void {
            const sheet = opened({
                contents: "flake"
            });
            sheet.template = "go";
            sheet.add("jq");
            verify(part(sheet, "shellLines").visible);
            compare(part(sheet, "shellLines").lines, "go:jq");
            verify(!part(sheet, "createRepository").visible);
            const open = sheet.customFooterActions[0];
            compare(open.text, "Open flake.nix");
            open.trigger();
            compare(root.edited, [fakeModel.view.folder + "/flake.nix"]);
            compare(root.choices, []);
        }

        name: "NewShellSheet"
        when: windowShown
    }
}
