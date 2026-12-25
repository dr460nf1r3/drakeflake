import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages"

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 900
    height: 700

    FakeModel {
        id: fakeSystem

        property bool target_ready: true
        property bool running: false
        property bool busy: false
        property string target_error: ""
        property string flake: "/flake"
        property string host: "alpha"
        property string kind: "nixos"
        property string home_user: ""
        property var home_users: []
        property var hosts: ["alpha", "beta"].map(name => ({
                    name: name,
                    kind: "nixos"
                }))
        property var capabilities: fakeSystem.like("capabilities", {
            images: true
        })

        of: "SystemModel"
    }

    FakeModel {
        id: fakePersistence

        property int loads: 0
        property bool loaded: false
        property bool loading: false
        property bool available: false
        property string error: ""
        property string scan_error: ""
        property string storage: ""
        property var storages: []
        property var persisted: []
        property var ephemeral: []
        property var ephemeral_total: fakePersistence.like("ephemeral_total", {
            size: 0,
            files: 0
        })
        property bool scanned: false
        property bool scanning: false
        property bool snapshot_offered: false
        property bool compared: false
        property string file_system: ""
        property string scope: "system"
        property string home: ""

        function load(): void {
            fakePersistence.loads++;
            fakePersistence.loaded = true;
        }

        of: "PersistenceModel"
        helpers: ["loads"]
    }

    FakeModel {
        id: fakeImages

        property var asked: []
        property var formats: []
        property string error: ""
        property string file: ""
        property string format: ""
        property bool loading: false
        property bool saving: false

        function load_formats(host: string): void {
            fakeImages.asked = fakeImages.asked.concat([host]);
            fakeImages.formats = ["iso"];
        }

        of: "ImagesModel"
        helpers: ["asked"]
    }

    FakeApp {
        id: fakeApp

        systemModel: fakeSystem
        persistenceModel: fakePersistence
        imagesModel: fakeImages

        changeModel: FakeModel {
            property int revision: 0

            of: "ChangeModel"
        }
        optionModel: FakeOptions {
        }
        homeModel: FakeOptions {
        }
        treeModel: FakeTree {
        }
        homeTreeModel: FakeTree {
        }
        setupModel: FakeModel {
            property var picked: null

            signal state_changed

            of: "SetupModel"
        }
        generationsModel: FakeModel {
            property var generations: []

            function load_generations(): void {
            }

            of: "GenerationsModel"
        }
        inputsModel: FakeModel {
            property var inputs: []

            function load(force: bool): void {
            }

            of: "InputsModel"
        }
        pinsModel: FakePins {
            function load_hardware(): void {
            }
        }
        targetsModel: FakeTargets {
        }
    }

    Component {
        id: impermanence

        ImpermanencePage {
            app: fakeApp
            anchors.fill: parent
        }
    }

    Component {
        id: actionsPage

        ActionsPage {
            app: fakeApp
            anchors.fill: parent
        }
    }

    Component {
        id: treePage

        TreePage {
            app: fakeApp
            anchors.fill: parent
        }
    }

    TestCase {
        function init(): void {
            fakeSystem.target_ready = true;
            fakeSystem.host = "alpha";
            fakeSystem.home_users = [];
            fakePersistence.loads = 0;
            fakePersistence.loaded = false;
            fakePersistence.error = "";
            fakeImages.asked = [];
            fakeImages.formats = [];
        }

        function test_impermanenceLoadsForEachTarget(): void {
            fakeSystem.target_ready = false;
            const page = createTemporaryObject(impermanence, root);
            verify(page !== null);
            compare(fakePersistence.loads, 0);

            fakeSystem.target_ready = true;
            tryCompare(fakePersistence, "loads", 1);

            // A reload of the same target keeps what is loaded.
            fakeSystem.target_ready = false;
            fakeSystem.target_ready = true;
            wait(0);
            compare(fakePersistence.loads, 1);

            fakeSystem.target_ready = false;
            fakePersistence.loaded = false;
            fakeSystem.target_ready = true;
            tryCompare(fakePersistence, "loads", 2);
        }

        function test_imagesForgetTheHostOfTheOldTarget(): void {
            const page = createTemporaryObject(actionsPage, root);
            verify(page !== null);
            compare(fakeImages.asked, [""]);
            page.imageHost = "beta";

            fakeSystem.target_ready = false;
            fakeSystem.host = "gamma";
            fakeImages.formats = [];
            compare(fakeImages.asked, [""]);

            fakeSystem.target_ready = true;
            tryVerify(() => fakeImages.asked.length === 2);
            compare(fakeImages.asked[1], "");
            compare(page.shownHost, "gamma");
        }

        function test_theTreeLeavesHomeManagerWithTheUsers(): void {
            fakeSystem.home_users = ["alice"];
            const page = createTemporaryObject(treePage, root);
            verify(page !== null);
            page.scope = "home";
            compare(page.options, fakeApp.homeModel);

            fakeSystem.home_users = [];
            compare(page.options, fakeApp.optionModel);
            compare(page.treeModel, fakeApp.treeModel);

            fakeSystem.home_users = ["alice"];
            compare(page.options, fakeApp.homeModel);
        }

        name: "TargetChange"
        when: windowShown
    }

    component FakeOptions: FakeModel {
        property int size: 0
        property int revision: 0
        property bool values_ready: false
        property string error: ""

        signal state_changed

        of: "OptionModel"
    }
    component FakeTree: ListModel {
        id: tree

        property FakeModel recorded: FakeModel {
            of: "OptionModel"
            fake: tree
        }
        property bool all_open: false
        property bool tree_building: false

        function open_tree(): void {
        }
    }
}
