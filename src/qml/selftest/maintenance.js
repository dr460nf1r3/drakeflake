.pragma library
.import "../main/kinds.js" as Kinds
.import "../pages/actions/formats.js" as Formats

function steps(test) {
    const keeper = (kind, end) => test.app.generationsModel.keepers.rows.find(row => row.kind === kind && row.path.endsWith(end));
    const generation = {
        id: 41,
        date: 1766480000,
        version: "26.05.20261220.abcdef1",
        kernel: "6.18.2"
    };

    return [
        {
            name: "recommendations",
            run: () => test.app.showSection("actions"),
            timeout: 120000,
            until: () => {
                const page = test.app.pageStack.items[0];
                return !!page.recommendations && page.recommendations.some(item => item.key === "optimise");
            },
            delay: 800
        },
        {
            name: "recommendations listed",
            timeout: 120000,
            until: () => {
                const keys = test.app.pageStack.items[0].recommendations.map(item => item.key);
                return keys.indexOf("nh") >= 0 && keys.indexOf("optimise") >= 0;
            },
            then: () => {
                const keys = test.app.pageStack.items[0].recommendations.map(item => item.key);
                test.log("recommendations: " + keys.join(", "));
                const optimise = test.details("nix.settings.auto-optimise-store");
                test.log("auto-optimise-store: " + JSON.stringify({
                    state: optimise.valueState,
                    display: optimise.valueDisplay,
                    name: optimise.name
                }));
                test.check(keys.indexOf("nh") >= 0 && keys.indexOf("optimise") >= 0, "expected nh and store deduplication recommendations");
                test.check(keys.indexOf("clean") < 0, "nh's cleaner recommended without nh");
                test.shot("09k-recommendations");
            },
            delay: 500
        },
        {
            name: "generations page",
            run: () => {
                test.app.showSection("generations");
                test.app.generationsModel.load_generations();
            },
            until: () => !test.app.generationsModel.generations_loading,
            then: () => test.log("generations: " + test.app.generationsModel.generations.length),
            delay: 800
        },
        {
            name: "screenshot generations",
            run: () => test.shot("09g-generations")
        },
        {
            name: "actions page",
            run: () => test.app.showSection("actions"),
            timeout: 300000,
            until: () => !test.app.imagesModel.loading && (test.app.systemModel.capabilities.images ? (test.app.imagesModel.formats.length > 0 || test.app.imagesModel.error !== "") : true),
            then: () => {
                if (test.app.systemModel.capabilities.images) {
                    const formats = test.app.imagesModel.formats;
                    test.log("image formats: " + formats.length);
                    test.check(formats.indexOf("iso") >= 0, "no iso image format");
                } else {
                    test.check(test.app.imagesModel.formats.length === 0, "formats listed without images");
                }
            },
            delay: 800
        },
        {
            name: "a VM is offered where the system can be built",
            run: () => {
                const start = test.findChild(test.app.pageStack.items[0], "vmStart");
                const modes = test.app.systemModel.capabilities.rebuild;
                test.check(start.visible === modes.includes("vm"), "the VM button does not fit the modes " + modes.join());
            }
        },
        {
            name: "screenshot actions",
            run: () => test.shot("09j-actions")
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
            }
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
        },
        {
            name: "back to the actions page",
            run: () => test.app.showSection("actions"),
            delay: 500
        },
        {
            name: "a recommendation that cannot be staged says why",
            run: () => {
                const page = test.app.pageStack.items[0];
                const staged = test.app.changeModel.count;
                page.follow({
                    option: "services.openssh.ports",
                    input: "22 <b>nope</b>",
                    also: {
                        option: "services.openssh.enable",
                        type: "boolean",
                        input: "maybe"
                    }
                });
                const message = test.findChild(page, "recommendationError");
                test.check(test.app.section === "actions", "a failed recommendation left the actions page for " + test.app.section);
                test.check(test.app.changeModel.count === staged, "a failed recommendation staged " + (test.app.changeModel.count - staged) + " changes");
                test.check(message !== null && message.visible, "a failed recommendation shows no error");
                test.check(message.text.indexOf("services.openssh.ports") >= 0 && message.text.indexOf("services.openssh.enable") >= 0, "the error misses an option: " + message.text);
                test.check(message.text.indexOf("<b>") < 0, "the error shows markup: " + message.text);
            },
            delay: 800
        },
        {
            name: "screenshot actions error",
            run: () => test.shot("09j-actions-error")
        },
        {
            name: "the next recommendation clears the error",
            run: () => {
                const page = test.app.pageStack.items[0];
                page.follow({
                    section: "actions"
                });
                test.check(!test.findChild(page, "recommendationError").visible, "the error stayed after the next recommendation");
            }
        },
        {
            name: "cleanup page",
            run: () => {
                test.app.showSection("cleanup");
                test.app.generationsModel.load_cleanup_info();
            },
            until: () => !test.app.generationsModel.cleanup_loading,
            then: () => test.check(test.app.generationsModel.cleanup_info.total > 0, "no disk usage"),
            delay: 800
        },
        {
            name: "the cleanup page lists what keeps space in use",
            until: () => !test.app.generationsModel.keepers_loading,
            then: () => {
                const keepers = test.app.generationsModel.keepers;
                const shell = keeper("shell", "/site");
                test.check(keepers.error === "", "the store could not be read: " + keepers.error);
                test.check(shell.freed > 6 * 1024 ** 3 && shell.removable, "the dev shell is wrong: " + JSON.stringify(shell));
                test.check(keeper("profile", "/profile").count === 2, "the profile lacks a generation");
                test.check(keepers.rows[0].kind !== "pin", "a kept path has a row of its own");
            },
            delay: 400
        },
        {
            name: "screenshot cleanup",
            run: () => test.shot("09h-cleanup")
        },
        {
            name: "the cleanup preview follows its settings",
            run: () => {
                const page = test.app.pageStack.items[0];
                const nh = test.app.generationsModel.keepers.nh;
                const count = kind => page.preview.parts.filter(part => part.kind === kind).length;
                const summary = test.findChild(page, "cleanupSummary");
                const all = page.preview.freed;
                test.check(count("shell") === (nh ? 1 : 0), "only the old dev shell goes with nh, got " + count("shell"));
                test.check(count("result") === (nh ? 1 : 0), "only the old build result goes with nh, got " + count("result"));
                test.check(summary.text.indexOf("up to") > 0, "no preview is shown: " + summary.text);
                test.check(page.preview.keep >= 5, "only " + page.preview.keep + " generations stay");
                test.findChild(page, "cleanupKeepShells").checked = true;
                test.check(count("shell") === 0, "a dev shell to keep would go");
                test.check(nh ? page.preview.freed < all : page.preview.freed === all, "keeping the shells frees " + page.preview.freed + " of " + all);
                test.findChild(page, "cleanupKeepShells").checked = false;

                // Only the plain suite replaces nh.
                if (test.isPlain)
                    test.findChild(page, "cleanupStart").clicked();
                else
                    page.previewSheet.open();
            },
            until: () => test.app.pageStack.items[0].previewSheet.opened,
            delay: 600
        },
        {
            name: "screenshot cleanup preview",
            run: () => {
                test.shot("09h-cleanup-preview");
                test.check(!test.app.systemModel.running, "the preview alone started a cleanup");
            }
        },
        {
            name: "a kept build result survives a cleanup",
            run: () => {
                test.app.pageStack.items[0].previewSheet.close();
                test.app.generationsModel.change_keeper(keeper("result", "/site/result").id, "keep");
            },
            until: () => !test.app.generationsModel.keepers_loading,
            then: () => test.check(keeper("result", "/site/result").kept, "the build result is not kept"),
            delay: 400
        },
        {
            name: "a removed dev shell is gone from the list",
            run: () => test.app.generationsModel.change_keeper(keeper("shell", "/site").id, "remove"),
            until: () => !test.app.generationsModel.keepers_loading,
            then: () => {
                test.check(keeper("shell", "/site") === undefined, "the dev shell is still listed");
        {
            name: "booting a generation makes it the default",
            run: () => {
                const sheet = test.app.pageStack.currentItem.switchSheet;
                sheet.close();
                sheet.show(generation, "boot");
                test.check(sheet.customFooterActions[0].text === "Make Default", "the button says " + sheet.customFooterActions[0].text);
            },
            until: () => test.app.pageStack.currentItem.switchSheet.opened,
            then: () => test.shot("09g-boot-dialog"),
            delay: 600
        },
                test.check(keeper("shell", "/tools") !== undefined, "another dev shell went with it");
            },
            delay: 400
        },
        {
            name: "screenshot cleanup keepers",
            run: () => {
                const page = test.app.pageStack.items[0];
                page.flickable.contentY = Math.max(0, page.flickable.contentHeight - page.flickable.height);
            },
            then: () => test.shot("09h-cleanup-keepers"),
            delay: 400
        },
        {
            name: "switching to a generation asks first",
            run: () => {
                test.app.showSection("generations");
                const page = test.app.pageStack.currentItem;
                page.switchSheet.show(generation, "switch");
            },
            until: () => test.app.pageStack.currentItem.switchSheet.opened,
            then: () => test.shot("09g-switch-dialog"),
            delay: 600
        },
        {
            name: "testing a generation asks first",
            run: () => {
                const sheet = test.app.pageStack.currentItem.switchSheet;
                sheet.close();
                sheet.show(generation, "test");
            },
            until: () => test.app.pageStack.currentItem.switchSheet.opened,
            then: () => test.shot("09g-test-dialog"),
            delay: 600
        },
        {
            name: "cancelling the switch runs nothing",
            run: () => {
                test.app.pageStack.currentItem.switchSheet.close();
                test.check(!test.app.systemModel.running, "the dialog alone started a switch");
            },
            delay: 400
        },
        {
            name: "switching the specialisation asks first",
            run: () => test.app.pageStack.currentItem.specialisationSheet.show({
                    id: 41,
                    specialisations: ["gaming", "on-battery"],
                    running_specialisation: "gaming"
                }, "on-battery"),
            until: () => test.app.pageStack.currentItem.specialisationSheet.opened,
            then: () => test.shot("09g-specialisation-dialog"),
            delay: 600
        },
        {
            name: "a specialisation that is gone is refused",
            run: () => {
                test.app.pageStack.currentItem.specialisationSheet.close();
                test.app.pageStack.currentItem.askSpecialisation("no-such-name");
            },
            timeout: 60000,
            until: () => test.app.pageStack.currentItem.wanted === null && !test.app.generationsModel.generations_loading,
            then: () => {
                test.check(!test.app.pageStack.currentItem.specialisationSheet.opened, "a dialog for an unknown specialisation");
                test.check(!test.app.systemModel.running, "the dialog alone switched the specialisation");
            },
            delay: 400
        },
        {
            name: "deleting a generation asks first",
            run: () => test.app.pageStack.currentItem.deleteSheet.show({
                    id: 41,
                    date: 1766480000
                }),
            until: () => test.app.pageStack.currentItem.deleteSheet.opened,
            then: () => test.shot("09g-delete-dialog"),
            delay: 600
        },
        {
            name: "cancelling the deletion runs nothing",
            run: () => {
                test.app.pageStack.currentItem.deleteSheet.close();
                test.check(!test.app.systemModel.running, "the dialog alone deleted a generation");
            },
            delay: 400
        },
        {
            name: "a package is searched in every generation",
            // A build sandbox has no generations.
            skip: () => test.app.generationsModel.generations.length === 0,
            run: () => {
                const page = test.app.pageStack.items[0];
                page.actions.find(action => action.objectName === "packageHistory").trigger();
            },
            timeout: 120000,
            until: () => !test.app.generationsModel.timeline_loading,
            then: () => {
                const page = test.app.pageStack.items[test.app.pageStack.depth - 1];
                page.query = "systemd";
                test.check(test.app.generationsModel.timeline_error === "", "history: " + test.app.generationsModel.timeline_error);
                test.check(page.found.rows.length > 0 && page.found.rows[0].name === "systemd", "systemd is not the first hit");
                test.check(page.found.rows[0].steps.length > 0, "systemd has no history");
            },
            delay: 600
        },
        {
            name: "screenshot package history",
            skip: () => test.app.generationsModel.generations.length === 0,
            run: () => test.shot("09g-package-history"),
            delay: 400
        },
        {
            name: "back to the generations",
            run: () => test.app.showSection("generations"),
            delay: 400
        },
        {
            name: "compare a generation",
            run: () => {
                const generations = test.app.generationsModel.generations;
                const other = generations.find(generation => !generation.running);
                if (other)
                    test.app.systemModel.generation_action(other.id, "compare");
            },
            timeout: 120000,
            until: () => !test.app.systemModel.running,
            delay: 1000
        },
        {
            name: "show console",
            run: () => test.app.showSection("log"),
            delay: 800
        },
        {
            name: "console shows the whole output and its end",
            run: () => {
                const list = test.app.pageStack.items[0].flickable;

                // A machine without a second generation has nothing to compare.
                if (list.count === 0)
                    return;

                const newest = list.itemAtIndex(0);
                test.check(newest !== null && Math.abs(newest.mapToItem(list, 0, 0).y + newest.height - list.height) < 1, "the newest line is not at the bottom");
                test.check(test.findChild(list, "consoleScrollBar").visible === list.contentHeight > list.height, "the scroll bar does not match the length of the output");
            }
        },
        {
            name: "screenshot console",
            run: () => test.shot("09i-console-compare")
        }
    ];
}
