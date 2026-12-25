import QtQuick
import QtTest

import "../src/qml/pages/caches"

Item {
    id: root

    property var asked: null

    width: 800
    height: 700

    FakeCaches {
        id: fakeCaches
    }

    FakeApp {
        id: fakeApp

        inputsModel: FakeModel {
            readonly property var caches: fakeCaches

            function who_has(paths: var): void {
                root.asked = paths;
                fakeCaches.asking = true;
            }

            function look_up_cachix(name: string): void {
            }

            of: "InputsModel"
        }
    }

    Component {
        id: viewComponent

        WhoHasIt {
            app: fakeApp
            width: root.width
            paths: ["/nix/store/a-git-2.50"]
        }
    }

    TestCase {
        function answer(properties: var): void {
            fakeCaches.holders = Object.assign({
                error: "",
                found: {},
                asked: [],
                silent: [],
                unasked: [],
                packages: 2,
                left_out: 0
            }, properties);
            fakeCaches.asking = false;
        }

        function holder(name: string, configured: bool): var {
            return {
                address: "https://" + name + ".example.org",
                name: name,
                configured: configured,
                key: configured ? "" : name + ":key="
            };
        }

        function show(): var {
            const view = createTemporaryObject(viewComponent, root);
            verify(view !== null);
            return view;
        }

        function init(): void {
            root.asked = null;
            fakeCaches.asking = false;
            fakeCaches.enabled = true;
            answer({
                packages: 9
            });
        }

        function test_nothingIsAskedOrShownBeforeAClick(): void {
            const view = show();
            compare(root.asked, null);
            verify(!findChild(view, "whoHasItSummary").visible);

            findChild(view, "whoHasIt").clicked();
            compare(root.asked, ["/nix/store/a-git-2.50"]);
            verify(!findChild(view, "whoHasIt").enabled);
        }

        function test_packagesAreListedByCache(): void {
            const view = show();
            findChild(view, "whoHasIt").clicked();
            answer({
                found: {
                    "git 2.50": [holder("alpha", true), holder("beta", false)],
                    "vim 9.1": [holder("beta", false)]
                }
            });

            compare(view.found.map(cache => cache.packages.length), [1, 2]);
            const alpha = findChild(view, "holder");
            compare(findChild(alpha, "holderText").text, "In alpha: git 2.50");
            verify(!findChild(alpha, "addHolder").visible);

            answer({
                found: {
                    "git 2.50": [holder("beta", false)],
                    "vim 9.1": [holder("beta", false)]
                }
            });
            const beta = findChild(view, "holder");
            compare(findChild(beta, "holderText").text, "In beta: git 2.50, vim 9.1");
            findChild(beta, "addHolder").clicked();
            const sheet = findChild(view, "addCacheSheet");
            tryCompare(sheet, "opened", true);
            compare(findChild(sheet.contentItem, "newCacheKey").text, "beta:key=");
        }

        function test_gapsOfTheAnswerAreNamed(): void {
            const view = show();
            findChild(view, "whoHasIt").clicked();
            answer({
                silent: ["https://gone.example.org"],
                unasked: ["s3://mine"],
                left_out: 3
            });
            const text = findChild(view, "whoHasItSummary").text;
            verify(text.includes("No cache has"), text);
            verify(text.includes("first 2") && text.includes("gone.example.org"), text);
            verify(text.includes("s3://mine was left out"), text);
        }

        function test_aFailureIsShown(): void {
            const view = show();
            findChild(view, "whoHasIt").clicked();
            fakeCaches.holders = {
                error: "curl <missing>"
            };
            fakeCaches.asking = false;
            verify(findChild(view, "whoHasItError").text.includes("&lt;missing&gt;"));
            verify(!findChild(view, "whoHasItSummary").visible);
        }

        name: "WhoHasIt"
        when: windowShown
    }
}
