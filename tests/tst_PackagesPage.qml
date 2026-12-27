import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 700
    height: 700

    ListModel {
        id: fakePackages

        property FakeModel recorded: FakeModel {
            of: "PackageModel"
            fake: fakePackages
        }
        property int revision: 0
        property int size: 1
        property int total: 1
        property int installed_count: 0
        property bool has_more: false
        property bool set_loading: false
        property bool command_mode: false
        property string command_state: ""
        property string command_error: ""
        property string package_set: ""
        property string set_error: ""
        property string error: ""

        function package_sets(): var {
            return recorded.like("package_sets", []);
        }

        function problems(attr: string): var {
            return recorded.like("problems", []);
        }

        function details(attr: string): var {
            return recorded.like("details", {});
        }

        ListElement {
            attr: "krita"
            version: "5.2"
            description: "Paint"
            installed: false
        }
    }

    FakeModel {
        id: fakeCatalog

        property string state: "ready"
        property int count: 1
        property int revision: 0
        property string built: "2026-02-19T09:15:59Z"
        property bool downloading: false
        property bool newer: false
        property string error: ""
        property int loads: 0

        function load(languages: var): void {
            fakeCatalog.loads++;
        }

        function search(query: string, category: string): var {
            return fakeCatalog.like("search", [
                {
                    id: "org.Krita",
                    attr: "krita",
                    name: "Krita",
                    summary: "Paint",
                    icon: ""
                }
            ]);
        }

        of: "CatalogModel"
        helpers: ["loads"]
    }

    FakeApp {
        id: fakeApp

        catalogModel: fakeCatalog
        packageModel: fakePackages

        changeModel: FakeModel {
            property int revision: 0

            function package_state(attr: string): string {
                return "";
            }

            function package_states(attr: string): var {
                return like("package_states", []);
            }

            function customised(attr: string): string {
                return "";
            }

            of: "ChangeModel"
        }
        systemModel: FakeModel {
            property bool running: false
            property string target_error: ""
            property var capabilities: like("capabilities", {
                apps: true
            })

            of: "SystemModel"
        }
    }

    Component {
        id: pageComponent

        PackagesPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function makePage(hasApps: bool): var {
            fakeApp.systemModel.capabilities = fakeApp.systemModel.like("capabilities", {
                apps: hasApps
            });
            const page = createTemporaryObject(pageComponent, root);
            verify(waitForRendering(page));
            return page;
        }

        function init(): void {
            Object.assign(fakeApp, {
                packageView: "apps",
                packageQuery: "",
                shown: []
            });
            Object.assign(fakeCatalog, {
                state: "ready",
                loads: 0
            });
            fakeApp.systemModel.target_error = "";
        }

        function test_theAppsComeFirstAndEachViewKeepsItsQuery(): void {
            const page = makePage(true);
            const views = findChild(page, "packageViews");
            const apps = findChild(page, "appsView");
            const list = findChild(page, "packageList");
            verify(views.visible && apps.visible && !list.visible);

            apps.query = "paint";
            views.picked("packages");
            verify(!apps.visible && list.visible);
            fakeApp.packageQuery = "firefox";
            views.picked("apps");
            compare(apps.query, "paint");
            views.picked("packages");
            compare(fakeApp.packageQuery, "firefox");
        }

        function test_allPackagesOpenFirstWithoutTheListOfApps(): void {
            fakeApp.packageView = "";
            fakeCatalog.state = "absent";
            const page = makePage(true);
            verify(findChild(page, "packageList").visible && !findChild(page, "appsView").visible);
            fakeCatalog.state = "ready";
            verify(findChild(page, "appsView").visible);
        }

        function test_eachViewOpensTheDetails(): void {
            const page = makePage(true);
            tryVerify(() => findChild(page, "appGrid").itemAtIndex(0) !== null);
            findChild(page, "appGrid").itemAtIndex(0).clicked();
            fakeApp.packageView = "packages";
            tryVerify(() => findChild(page, "packageList").itemAtIndex(0) !== null);
            findChild(page, "packageList").itemAtIndex(0).clicked();
            compare(fakeApp.shown, [["app", "krita", "org.Krita"], ["package", "krita"]]);
        }

        function test_withoutTheListOnlyTheAppsWait(): void {
            const page = makePage(true);
            const full = page.header.height;
            fakeCatalog.state = "absent";
            tryVerify(() => page.header.height < full);
            verify(findChild(page, "appsPlaceholder").visible);
            findChild(page, "packageViews").picked("packages");
            verify(!findChild(page, "appsPlaceholder").visible);
            compare(findChild(page, "packageList").count, 1);
        }

        function test_theListOfAppsIsReadOnlyForItsView(): void {
            fakeCatalog.state = "loading";
            fakeApp.packageView = "packages";
            const page = makePage(true);
            compare(fakeCatalog.loads, 0);
            findChild(page, "packageViews").picked("apps");
            verify(fakeCatalog.loads > 0);
        }

        function test_aSystemWithoutAppsHasNoSwitch(): void {
            const page = makePage(false);
            verify(!findChild(page, "packageViews").visible && !findChild(page, "appsView").visible);
            verify(findChild(page, "packageList").visible);
            compare(fakeCatalog.loads, 0);
        }

        function test_aMissingSystemHidesBothPlaceholders(): void {
            fakeCatalog.state = "absent";
            fakeApp.systemModel.target_error = "no flake";
            const page = makePage(true);
            verify(findChild(page, "noSystem").visible);
            verify(!findChild(page, "appsPlaceholder").visible && !findChild(page, "packagePlaceholder").visible);
        }

        name: "PackagesPage"
        when: windowShown
    }
}
