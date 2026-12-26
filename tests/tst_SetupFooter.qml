import QtQuick
import QtTest

import "../src/qml/pages/setup"

Item {
    id: root

    width: 800
    height: 100

    Component {
        id: footerComponent

        SetupFooter {
            width: 800
            step: 0
            canContinue: false
            canUseFlake: false
            imported: false
            canCancel: false
        }
    }

    SignalSpy {
        id: spy
    }

    TestCase {
        function footerAt(step: int, properties: var): var {
            let footer = createTemporaryObject(footerComponent, root, Object.assign({
                step: step
            }, properties || {}));
            verify(!!footer, "Component exists");
            return footer;
        }

        function pressed(footer: var, signalName: string): bool {
            spy.target = footer;
            spy.signalName = signalName;
            spy.clear();
            const done = footer.activate();
            return done && spy.count === 1;
        }

        function test_firstStepGoesNext(): void {
            verify(pressed(footerAt(0), "next"));
        }

        function test_unloadedFlakeIsUsedFirst(): void {
            verify(pressed(footerAt(1, {
                canUseFlake: true,
                canContinue: true
            }), "useFlake"));
        }

        function test_nextTakesThePlaceOfUseThisFlake(): void {
            const footer = footerAt(1, {
                canUseFlake: true,
                canCancel: true
            });
            verify(waitForRendering(footer));
            const cancel = findChild(footer, "setupCancel");
            const next = findChild(footer, "setupNext");
            const before = cancel.mapToItem(footer, 0, 0).x;
            verify(!next.visible);

            spy.target = footer;
            spy.signalName = "next";
            spy.clear();
            findChild(footer, "setupUseFlake").clicked();
            footer.canUseFlake = false;
            footer.canContinue = true;
            verify(next.visible);
            wait(50);
            compare(cancel.mapToItem(footer, 0, 0).x, before);
            next.clicked();
            compare(spy.count, 0, "a double click went on to the next step");
            wait(Application.styleHints.mouseDoubleClickInterval);
            // The timer of the button can run late on a busy machine.
            tryVerify(() => {
                if (spy.count === 0)
                    next.clicked();
                return spy.count > 0;
            });
            compare(spy.count, 1);
        }

        function test_nothingToPressWhileBlocked(): void {
            const footer = footerAt(1);
            compare(footer.activate(), false);
        }

        function test_finishOnlyOnceImported(): void {
            compare(footerAt(2).activate(), false);
            verify(pressed(footerAt(2, {
                imported: true
            }), "finish"));
        }

        function test_cancelNeedsASystemToGoBackTo(): void {
            verify(!findChild(footerAt(0), "setupCancel").visible);
            const footer = footerAt(1, {
                canCancel: true
            });
            spy.target = footer;
            spy.signalName = "cancel";
            spy.clear();
            verify(findChild(footer, "setupCancel").visible);
            findChild(footer, "setupCancel").clicked();
            compare(spy.count, 1);
        }

        name: "SetupFooterTests"
        when: windowShown
    }
}
