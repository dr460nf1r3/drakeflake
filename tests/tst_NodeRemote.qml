import QtQuick
import QtTest

import "../src/qml/pages/fleet"

Item {
    id: root

    width: 900
    height: 600

    Component {
        id: remoteComponent

        NodeRemote {
            width: 800
            modelData: ({
                    name: "alpha",
                    target: "root@192.0.2.11",
                    this_machine: false,
                    reach: "online",
                    failed_units: ["nginx.service"]
                })
        }
    }

    SignalSpy {
        id: logSpy

        signalName: "logRequested"
    }

    TestCase {
        function init(): void {
            logSpy.clear();
        }

        function test_eachFailedUnitAsksForItsLog(): void {
            const remote = createTemporaryObject(remoteComponent, root);
            logSpy.target = remote;

            const button = findChild(remote, "nodeShowLog_nginx.service");
            verify(button.visible);
            compare(button.icon.name, "text-x-log");
            mouseClick(button);
            compare(logSpy.count, 1);
            compare(logSpy.signalArguments[0][0], "nginx.service");
        }

        function test_theLogIsPlainTextOfItsOwnNode(): void {
            const remote = createTemporaryObject(remoteComponent, root, {
                log: {
                    node: "beta",
                    unit: "nginx.service",
                    running: false,
                    text: "other node",
                    cut: false,
                    error: ""
                }
            });
            const log = findChild(remote, "nodeLog");

            verify(!log.visible);
            remote.log = {
                node: "alpha",
                unit: "nginx.service",
                running: false,
                text: "<b>started</b>",
                cut: true,
                error: ""
            };
            tryVerify(() => log.visible);
            compare(findChild(log, "content").textFormat, TextEdit.PlainText);
            compare(log.text, "<b>started</b>");
            verify(findChild(remote, "nodeLogCut").visible);
        }

        function test_reloadAsksForTheSameUnit(): void {
            const remote = createTemporaryObject(remoteComponent, root, {
                log: {
                    node: "alpha",
                    unit: "sshd.service",
                    running: false,
                    text: "line",
                    cut: false,
                    error: ""
                }
            });
            logSpy.target = remote;

            mouseClick(findChild(remote, "nodeLogReload"));
            compare(logSpy.count, 1);
            compare(logSpy.signalArguments[0][0], "sshd.service");
        }

        function test_aRunningReadDisablesReload(): void {
            const remote = createTemporaryObject(remoteComponent, root, {
                log: {
                    node: "alpha",
                    unit: "nginx.service",
                    running: true,
                    text: "",
                    cut: false,
                    error: ""
                }
            });

            verify(!findChild(remote, "nodeLogReload").enabled);
            verify(!findChild(remote, "nodeShowLog_nginx.service").enabled);
        }

        function test_aJournalWithoutAccessSaysSo(): void {
            const remote = createTemporaryObject(remoteComponent, root, {
                log: {
                    node: "alpha",
                    unit: "nginx.service",
                    running: false,
                    text: "",
                    cut: false,
                    error: "no_access"
                }
            });
            const problem = findChild(remote, "nodeLogProblem");

            verify(problem.visible);
            verify(problem.text.includes("systemd-journal"));
            verify(!findChild(remote, "nodeLog").visible);
        }

        function test_aRefusalIsPlainText(): void {
            const remote = createTemporaryObject(remoteComponent, root, {
                refusal: "<i>no</i> terminal"
            });
            const refusal = findChild(remote, "nodeRemoteRefusal");

            verify(refusal.visible);
            compare(refusal.textFormat, Text.PlainText);
        }

        function test_offlineNodesOfferNoUnitLogs(): void {
            const remote = createTemporaryObject(remoteComponent, root, {
                modelData: {
                    name: "alpha",
                    target: "root@192.0.2.11",
                    this_machine: false,
                    reach: "offline",
                    failed_units: ["nginx.service"]
                }
            });

            compare(findChild(remote, "nodeShowLog_nginx.service"), null);
        }

        name: "NodeRemote"
        when: windowShown
    }
}
