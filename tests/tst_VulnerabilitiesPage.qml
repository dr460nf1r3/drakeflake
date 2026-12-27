import QtQuick
import QtTest

import "../src/qml/pages"
import "../src/qml/pages/vulnerabilities/severity.js" as Severity

Item {
    id: root

    width: 800
    height: 600

    FakeModel {
        id: fakeModel

        property bool scanning: false
        property int scanned_at: 0
        property bool outdated: false
        property string error: ""
        property var hiding: []
        property int scans: 0
        property int loads: 0
        property int cancels: 0
        readonly property var rows: [row("openssl", 9.8), row("zlib", 0)]

        function row(name: string, score: real): var {
            return {
                key: name + " 1.0",
                name: name,
                version: "1.0",
                worst: score,
                findings: [
                    {
                        cve: "CVE-2026-0001",
                        score: score,
                        description: "<b>text</b>",
                        hidden: false
                    }
                ]
            };
        }

        function load(): void {
            fakeModel.loads++;
        }

        function scan(): void {
            fakeModel.scans++;
        }

        function cancel(): void {
            fakeModel.cancels++;
        }

        function dismiss_error(): void {
            fakeModel.error = "";
        }

        function set_hidden(name: string, cve: string, hide: bool): void {
            fakeModel.hiding = [name, cve, hide];
        }

        function search(query: string, high: bool, hidden: bool): var {
            const rows = fakeModel.scanned_at === 0 ? [] : fakeModel.rows.filter(entry => entry.name.includes(query) && (!high || entry.worst >= 7));
            return fakeModel.like("search", {
                hidden: 1,
                findings: rows.length,
                rows: rows
            });
        }

        of: "VulnerabilityModel"
        helpers: ["hiding", "scans", "loads", "cancels", "rows", "row"]
    }

    FakeApp {
        id: fakeApp

        vulnerabilityModel: fakeModel

        systemModel: FakeModel {
            property bool target_ready: true
            property var capabilities: like("capabilities", {
                whole_system: true
            })

            of: "SystemModel"
        }
    }

    Component {
        id: pageComponent

        VulnerabilitiesPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        property var page: null

        function init(): void {
            fakeModel.scanning = false;
            fakeModel.scanned_at = 0;
            fakeModel.error = "";
            page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
        }

        function list(): var {
            return findChild(page, "vulnerabilityList");
        }

        function placeholder(): var {
            return findChild(page, "vulnerabilityPlaceholder");
        }

        function test_nothingIsScannedUntilTheButtonIsUsed(): void {
            verify(placeholder().visible);
            verify(placeholder().explanation.includes("nvd.nist.gov"));
            compare(fakeModel.scans, 0);
            verify(!page.actions[0].visible);
            page.actions[0].trigger();
            placeholder().helpfulAction.trigger();
            compare(fakeModel.scans, 2);
            fakeModel.scanning = true;
            verify(!placeholder().helpfulAction.enabled);
            page.actions[0].trigger();
            compare(fakeModel.scans, 2);
            compare(fakeModel.cancels, 1);
        }

        function test_aHomeIsNamed(): void {
            verify(placeholder().explanation.includes("running system"));
            fakeApp.systemModel.capabilities = {
                whole_system: false
            };
            verify(placeholder().explanation.includes("your home"));
            fakeApp.systemModel.capabilities = {
                whole_system: true
            };
        }

        function test_theSummaryCountsInWords(): void {
            fakeModel.scanned_at = 7;
            const summary = findChild(page, "vulnerabilitySummary");
            verify(summary.text.includes("2 packages"), summary.text);
            page.query = "openssl";
            verify(summary.text.includes("1 package ·"), summary.text);
        }

        function test_aFailedFirstScanShowsItsReason(): void {
            fakeModel.error = "no <b>route</b>";
            verify(placeholder().visible);
            verify(placeholder().explanation.includes("&lt;b&gt;"));
        }

        function test_anOpenRowLinksAndHides(): void {
            fakeModel.scanned_at = 7;
            tryCompare(list(), "count", 2);
            tryVerify(() => list().itemAtIndex(0) !== null);
            const row = list().itemAtIndex(0);
            verify(findChild(row, "findingId") === null);
            mouseClick(row, 40, 10);
            tryVerify(() => findChild(row, "findingId") !== null);
            findChild(row, "findingLink").clicked();
            compare(fakeApp.shownOf("url"), ["https://nvd.nist.gov/vuln/detail/CVE-2026-0001"]);
            findChild(row, "findingHide").clicked();
            compare(fakeModel.hiding, ["openssl", "CVE-2026-0001", true]);
        }

        function test_enterOnAButtonKeepsTheRowOpen(): void {
            fakeModel.scanned_at = 7;
            tryCompare(list(), "count", 2);
            list().forceActiveFocus();
            list().currentIndex = 0;
            keyClick(Qt.Key_Return);
            compare(page.openKey, "openssl 1.0");
            const row = list().itemAtIndex(0);
            tryVerify(() => findChild(row, "findingHide") !== null);
            findChild(row, "findingHide").forceActiveFocus();
            keyClick(Qt.Key_Return);
            compare(page.openKey, "openssl 1.0");
        }

        function test_theHighFilterReachesTheModel(): void {
            fakeModel.scanned_at = 7;
            tryCompare(list(), "count", 2);
            page.onlyHigh = true;
            tryCompare(list(), "count", 1);
        }

        function test_theReportOfAnotherTargetIsRead(): void {
            const page = createTemporaryObject(pageComponent, root);
            fakeApp.systemModel.target_ready = false;
            wait(0);
            const loads = fakeModel.loads;
            fakeApp.systemModel.target_ready = true;
            tryVerify(() => fakeModel.loads > loads);
            page.destroy();
        }

        function test_severityLimits_data(): var {
            return [
                {
                    tag: "none",
                    score: 0,
                    tone: "neutral",
                    word: "no score"
                },
                {
                    tag: "medium",
                    score: 6.9,
                    tone: "neutral",
                    word: "6"
                },
                {
                    tag: "high",
                    score: 7,
                    tone: "warning",
                    word: "high"
                },
                {
                    tag: "critical",
                    score: 9,
                    tone: "negative",
                    word: "critical"
                }
            ];
        }

        function test_severityLimits(data: var): void {
            compare(Severity.tone(data.score), data.tone);
            verify(Severity.text(data.score).startsWith(data.word));
        }

        name: "VulnerabilitiesPage"
        when: windowShown
    }
}
