import QtQuick
import QtTest

import "../src/qml/pages/packages"

Item {
    id: root

    width: 600
    height: 400

    Component {
        id: placeholderComponent

        PackagePlaceholder {
            query: "rg"
            onlyInstalled: false
        }
    }

    TestCase {
        function shown(state: var, onlyInstalled: bool): var {
            const packages = Object.assign({
                error: "",
                size: 10,
                package_set: "",
                set_loading: false,
                set_error: "",
                command_mode: true,
                command_state: ""
            }, state);
            return createTemporaryObject(placeholderComponent, root, {
                packages: packages,
                onlyInstalled: onlyInstalled
            });
        }

        function test_aSetThatFailsStopsTheSpinner(): void {
            const message = shown({
                size: 0,
                package_set: "haskellPackages",
                set_error: "no <set>",
                command_mode: false
            }, false);
            verify(!message.busy);
            compare(message.icon.name, "data-error");
            compare(message.text, "Could not index haskellPackages");
            verify(message.explanation.includes("&lt;set&gt;"), message.explanation);
        }

        function test_theIndexOfAllPackagesCanFail(): void {
            const message = shown({
                size: 0,
                error: "broken",
                command_mode: false
            }, false);
            verify(!message.busy);
            compare(message.text, "Could not index packages");
        }

        function test_nothingFoundIsOnlySaidAfterASearch_data(): var {
            return [
                {
                    tag: "no index",
                    state: {
                        command_state: "missing-index"
                    },
                    text: "The command index is not downloaded yet"
                },
                {
                    tag: "error",
                    state: {
                        command_state: "error"
                    },
                    text: "Could not look up the command"
                },
                {
                    tag: "all",
                    state: {},
                    text: "No package has a program named rg"
                },
                {
                    tag: "installed",
                    state: {},
                    installed: true,
                    text: "No installed package has a program named rg"
                },
                {
                    tag: "set",
                    state: {
                        package_set: "perlPackages"
                    },
                    text: "No package in perlPackages has a program named rg"
                },
                {
                    tag: "installed in a set",
                    state: {
                        package_set: "perlPackages"
                    },
                    installed: true,
                    text: "No installed package in perlPackages has a program named rg"
                }
            ];
        }

        function test_nothingFoundIsOnlySaidAfterASearch(data: var): void {
            const message = shown(data.state, data.installed === true);
            verify(!message.busy);
            compare(message.text.replace(/<[^>]+>/g, ""), data.text);
        }

        name: "PackagePlaceholder"
        when: windowShown
    }
}
