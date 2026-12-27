.pragma library
.import "../main/kinds.js" as Kinds
.import "../pages/actions/formats.js" as Formats

// The actions page is open.
function steps(test) {
    const system = () => test.app.systemModel;
    const page = () => test.app.pageStack.items[0];
    const withoutImages = () => !system().capabilities.images;
    const ended = () => !system().running && system().last_result !== "";

    return [
        {
            name: "an image that cannot be built is named on the page",
            skip: withoutImages,
            run: () => system().build_image("", "nonsense"),
            timeout: 300000,
            until: ended,
            then: () => {
                const message = test.findChild(page(), "imageFailed");
                test.check(message.visible, "nothing on the page about the failed image");
                test.check(message.text.includes("nonsense") && message.text.includes(system().host), "the message says " + message.text);
                page().flickable.contentY = Math.max(0, message.mapToItem(page().flickable.contentItem, 0, 0).y - 200);
            },
            delay: 800
        },
        {
            name: "screenshot of a failed image",
            skip: withoutImages,
            run: () => test.shot("09j-image-failed"),
            delay: 400
        },
        {
            name: "an image is built without the disks of the host",
            skip: withoutImages,
            run: () => {
                const labels = Formats.labels();
                const nameless = test.app.imagesModel.formats.filter(format => !labels[format]);
                test.check(nameless.length === 0, "formats without a name: " + nameless.join());
                system().build_image("", "iso");
            },
            timeout: 300000,
            until: ended,
            then: () => {
                test.check(system().last_result === Kinds.outcomeOk, "the image build failed:\n" + test.app.consoleModel.log_text());
                test.check(test.app.imagesModel.file.endsWith("/iso/nixos.iso"), "the image is " + test.app.imagesModel.file);
                const ready = test.findChild(page(), "imageReady");
                test.check(ready.visible && ready.text.includes(system().host), "the message says " + ready.text);
                test.check(!test.findChild(page(), "imageFailed").visible, "the old failure is still shown");
            }
        },
        {
            name: "screenshot of an image that is ready",
            skip: withoutImages,
            run: () => test.shot("09j-image-ready"),
            delay: 400
        },
        {
            name: "an image that does not start is named on the page",
            skip: withoutImages,
            run: () => test.app.imagesModel.start(),
            timeout: 60000,
            until: () => test.app.imagesModel.not_started,
            then: () => {
                const message = test.findChild(page(), "imageNotStarted");
                test.check(message.visible, "nothing on the page about the image that did not start");
                test.check(test.app.consoleModel.log_text().includes("recorded: no KVM"), "the output of QEMU is missing");
                page().flickable.contentY = Math.max(0, message.mapToItem(page().flickable.contentItem, 0, 0).y - 200);
            },
            delay: 800
        },
        {
            name: "screenshot of an image that did not start",
            skip: withoutImages,
            run: () => test.shot("09j-image-not-started"),
            delay: 400
        },
        {
            name: "a VM that fails at the start says why",
            skip: withoutImages,
            run: () => {
                system().start_vm("");
                test.app.showSection("log");
            },
            timeout: 120000,
            until: ended,
            then: () => {
                const text = test.app.consoleModel.log_text();
                test.check(system().last_result === Kinds.outcomeFailed, "the VM ended with " + system().last_result);
                test.check(text.includes("qemu: recorded") && text.includes("Could not start the VM"), "the reason is missing:\n" + text);
            },
            delay: 800
        },
        {
            name: "screenshot of a VM that failed",
            skip: withoutImages,
            run: () => test.shot("09j-vm-failed")
        }
    ];
}
