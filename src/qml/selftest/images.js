.pragma library
.import "../main/kinds.js" as Kinds
.import "../pages/actions/formats.js" as Formats

// The actions page is open.
function steps(test) {
    return [
        {
            name: "an image that cannot be built is named on the page",
            skip: () => !test.app.systemModel.capabilities.images,
            run: () => test.app.systemModel.build_image("", "nonsense"),
            timeout: 300000,
            until: () => !test.app.systemModel.running && test.app.systemModel.last_result !== "",
            then: () => {
                const message = test.findChild(test.app.pageStack.items[0], "imageFailed");
                test.check(message.visible, "nothing on the page about the failed image");
                test.check(message.text.includes("nonsense") && message.text.includes(test.app.systemModel.host), "the message says " + message.text);
                test.app.pageStack.items[0].flickable.contentY = Math.max(0, message.mapToItem(test.app.pageStack.items[0].flickable.contentItem, 0, 0).y - 200);
            },
            delay: 800
        },
        {
            name: "screenshot of a failed image",
            skip: () => !test.app.systemModel.capabilities.images,
            run: () => test.shot("09j-image-failed"),
            delay: 400
        },
        {
            name: "an image is built without the disks of the host",
            skip: () => !test.app.systemModel.capabilities.images,
            run: () => {
                const labels = Formats.labels();
                const nameless = test.app.imagesModel.formats.filter(format => !labels[format]);
                test.check(nameless.length === 0, "formats without a name: " + nameless.join());
                test.app.systemModel.build_image("", "iso");
            },
            timeout: 300000,
            until: () => !test.app.systemModel.running && test.app.systemModel.last_result !== "",
            then: () => {
                test.check(test.app.systemModel.last_result === Kinds.outcomeOk, "the image build failed:\n" + test.app.consoleModel.log_text());
                test.check(test.app.imagesModel.file.endsWith("/iso/nixos.iso"), "the image is " + test.app.imagesModel.file);
                const page = test.app.pageStack.items[0];
                const ready = test.findChild(page, "imageReady");
                test.check(ready.visible && ready.text.includes(test.app.systemModel.host), "the message says " + ready.text);
                test.check(!test.findChild(page, "imageFailed").visible, "the old failure is still shown");
            }
        },
        {
            name: "screenshot of an image that is ready",
            skip: () => !test.app.systemModel.capabilities.images,
            run: () => test.shot("09j-image-ready"),
            delay: 400
        },
        {
            name: "a VM that fails at the start says why",
            skip: () => !test.app.systemModel.capabilities.images,
            run: () => {
                test.app.systemModel.start_vm("");
                test.app.showSection("log");
            },
            timeout: 120000,
            until: () => !test.app.systemModel.running && test.app.systemModel.last_result !== "",
            then: () => {
                const text = test.app.consoleModel.log_text();
                test.check(test.app.systemModel.last_result === Kinds.outcomeFailed, "the VM ended with " + test.app.systemModel.last_result);
                test.check(text.includes("qemu: recorded") && text.includes("Could not start the VM"), "the reason is missing:\n" + text);
            },
            delay: 800
        },
        {
            name: "screenshot of a VM that failed",
            run: () => test.shot("09j-vm-failed")
        }
    ];
}
