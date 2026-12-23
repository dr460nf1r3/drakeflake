import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages/fleet"

Item {
    id: root

    width: 800
    height: 600

    Component {
        id: headerComponent

        FleetHeader {
            width: 600
        }
    }

    SignalSpy {
        id: clearedSpy

        signalName: "tagCleared"
    }

    SignalSpy {
        id: dismissedSpy

        signalName: "resultsDismissed"
    }

    TestCase {
        // The toolbars of the messages create their buttons a moment after the header.
        function cleanup(): void {
            wait(50);
        }

        function headerWith(overrides: var): var {
            const header = createTemporaryObject(headerComponent, root, Object.assign({
                problem: "",
                message: "",
                version: "0.6.0",
                tag: "",
                nodeCount: 3,
                shownCount: 3
            }, overrides || {}));
            verify(!!header, "FleetHeader exists");
            return header;
        }

        function test_summaryStartsAtTheEdgeOfTheSearchField(): void {
            const summary = findChild(headerWith(), "fleetSummary");
            tryVerify(() => summary.width > 0);
            compare(summary.x, 0);
        }

        function test_summaryCountsNodesAndNamesColmena(): void {
            compare(findChild(headerWith(), "fleetSummary").text, "3 nodes · colmena 0.6.0");
            compare(findChild(headerWith({
                shownCount: 1
            }), "fleetSummary").text, "1 of 3 nodes · colmena 0.6.0");
        }

        function test_outdatedColmenaShowsItsMessageAndNoFilter(): void {
            const header = headerWith({
                problem: "outdated",
                message: "DrakeFlake needs colmena 0.6.0 or newer, found 0.5.0-pre.",
                version: "",
                nodeCount: 0,
                shownCount: 0
            });

            const banner = findChild(header, "fleetProblem");
            verify(banner.visible);
            verify(banner.text.indexOf("found 0.5.0-pre") >= 0);
            verify(!findChild(header, "fleetSearch").visible);
            verify(!findChild(header, "fleetSummary").visible);
        }

        function test_problemTextIsEscaped(): void {
            const banner = findChild(headerWith({
                problem: "colmena",
                message: "<b>x</b> <nixpkgs>"
            }), "fleetProblem");

            verify(banner.text.indexOf("<b>") < 0);
            verify(banner.text.indexOf("&lt;b&gt;") >= 0);
        }

        function test_compareProblemShowsEscaped(): void {
            verify(!findChild(headerWith(), "fleetCompareProblem").visible);

            const banner = findChild(headerWith({
                compareMessage: "<b>x</b> isn't compatible"
            }), "fleetCompareProblem");

            verify(banner.visible);
            verify(banner.text.indexOf("<b>") < 0);
            verify(banner.text.indexOf("&lt;b&gt;") >= 0);
        }

        function test_onlyAFinishedResultCanBeClosed(): void {
            dismissedSpy.clear();
            const header = headerWith({
                deploying: true
            });
            dismissedSpy.target = header;
            const banner = findChild(header, "fleetDeployResult");
            verify(!banner.actions[0].visible);
            header.deploying = false;
            header.deployResult = "failed";
            verify(banner.visible && banner.actions[0].visible);
            banner.actions[0].trigger();
            compare(dismissedSpy.count, 1);
        }

        function test_chosenTagShowsAndClears(): void {
            const header = headerWith({
                tag: "web"
            });
            clearedSpy.target = header;
            clearedSpy.clear();

            compare(findChild(header, "fleetTag").text, "web");
            findChild(header, "fleetTagClear").clicked();
            compare(clearedSpy.count, 1);
        }

        function test_aReadOfTheHiveShowsAboveExistingRows(): void {
            verify(!findChild(headerWith(), "fleetReading").visible);
            verify(findChild(headerWith({
                loading: true
            }), "fleetReading").visible);
            verify(!findChild(headerWith({
                loading: true,
                nodeCount: 0,
                shownCount: 0
            }), "fleetReading").visible);
        }

        function test_unhealthyNodesTurnASucceededDeployIntoAWarning(): void {
            const banner = findChild(headerWith({
                deployResult: "succeeded",
                unhealthyCount: 1
            }), "fleetDeployResult");

            compare(banner.type, Kirigami.MessageType.Warning);
            verify(banner.text.indexOf("1 node is not healthy") > 0);
        }

        function test_rollbackResultShowsEscaped(): void {
            verify(!findChild(headerWith(), "fleetRollbackResult").visible);

            const running = findChild(headerWith({
                rollback: {
                    node: "alpha",
                    running: true,
                    result: "",
                    detail: ""
                }
            }), "fleetRollbackResult");
            verify(running.visible);
            compare(running.type, Kirigami.MessageType.Information);

            compare(findChild(headerWith({
                rollback: {
                    node: "alpha",
                    running: false,
                    result: "succeeded",
                    detail: ""
                }
            }), "fleetRollbackResult").type, Kirigami.MessageType.Positive);

            const gone = findChild(headerWith({
                rollback: {
                    node: "<b>x</b>",
                    running: false,
                    result: "system_gone",
                    detail: ""
                }
            }), "fleetRollbackResult");
            compare(gone.type, Kirigami.MessageType.Error);
            verify(gone.text.indexOf("no longer on the node") > 0);
            verify(gone.text.indexOf("<b>") < 0);
            verify(gone.text.indexOf("&lt;b&gt;") >= 0);
        }

        function test_bootstrapResultNamesTheHardwareConfigEscaped(): void {
            verify(!findChild(headerWith(), "fleetBootstrapResult").visible);

            const running = findChild(headerWith({
                bootstrap: {
                    node: "alpha",
                    running: true,
                    result: "",
                    hardware: ""
                }
            }), "fleetBootstrapResult");
            compare(running.type, Kirigami.MessageType.Information);
            verify(running.text.indexOf("Installing NixOS on alpha") > 0);

            const done = findChild(headerWith({
                bootstrap: {
                    node: "<b>x</b>",
                    running: false,
                    result: "succeeded",
                    hardware: "/flake/hosts/x/facter.json"
                }
            }), "fleetBootstrapResult");
            compare(done.type, Kirigami.MessageType.Positive);
            verify(done.text.indexOf("/flake/hosts/x/facter.json") > 0);
            verify(done.text.indexOf("<b>") < 0);

            compare(findChild(headerWith({
                bootstrap: {
                    node: "alpha",
                    running: false,
                    result: "not_started",
                    hardware: ""
                }
            }), "fleetBootstrapResult").type, Kirigami.MessageType.Error);

            const refused = findChild(headerWith({
                bootstrap: {
                    node: "alpha",
                    running: false,
                    result: "not_started",
                    detail: "The hardware config <b>/tmp/x</b> is outside the flake folder.",
                    hardware: ""
                }
            }), "fleetBootstrapResult");
            verify(refused.text.indexOf("outside the flake folder") > 0);
            verify(refused.text.indexOf("<b>") < 0);
        }

        function test_deployResultSaysHowTheRunEnded(): void {
            verify(!findChild(headerWith(), "fleetDeployResult").visible);

            const running = findChild(headerWith({
                deploying: true
            }), "fleetDeployResult");
            verify(running.visible);
            compare(running.type, Kirigami.MessageType.Information);

            const failed = findChild(headerWith({
                deployResult: "failed"
            }), "fleetDeployResult");
            compare(failed.type, Kirigami.MessageType.Error);
            verify(failed.text.indexOf("failed") > 0);

            compare(findChild(headerWith({
                deployResult: "succeeded"
            }), "fleetDeployResult").type, Kirigami.MessageType.Positive);
            verify(findChild(headerWith({
                deployResult: "cancelled"
            }), "fleetDeployResult").text.indexOf("half switched") > 0);
        }

        name: "FleetHeader"
        when: windowShown
    }
}
