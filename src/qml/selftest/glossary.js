.pragma library
.import "../main/glossary.js" as Glossary

const option = "services.openssh.enable";

function top(test) {
    return test.app.pageStack.items[test.app.pageStack.depth - 1];
}

function mark(test, name) {
    return test.findChild(top(test), "term-" + name);
}

function isInWindow(test, popup) {
    const start = popup.contentItem.mapToItem(null, 0, 0);
    return start.x >= 0 && start.y >= 0 && start.x + popup.contentItem.width <= test.app.width && start.y + popup.contentItem.height <= test.app.height;
}

function steps(test) {
    return [
        {
            name: "glossary: page title",
            run: () => test.app.showSection("inputs"),
            until: () => test.findChild(top(test).globalToolBarItem, "term-input") !== null,
            delay: 500,
            then: () => {
                const word = test.findChild(top(test).globalToolBarItem, "term-input");
                test.check(word.visible, "the page title shows no question mark");
                word.clicked();
            }
        },
        {
            name: "glossary: page title explained",
            until: () => test.findChild(top(test).globalToolBarItem, "term-input").popup.opened,
            then: () => test.shot("10k-glossary-title"),
            delay: 500
        },
        {
            name: "glossary: option",
            run: () => {
                test.findChild(top(test).globalToolBarItem, "term-input").popup.close();
                test.app.showOption(option);
            },
            until: () => mark(test, "priority") !== null && mark(test, "priority").visible,
            delay: 800,
            then: () => mark(test, "priority").clicked()
        },
        {
            name: "glossary: word explained",
            until: () => mark(test, "priority").popup.opened,
            then: () => {
                const popup = mark(test, "priority").popup;
                const text = test.findChild(popup.contentItem, "explanation");
                test.check(text.text === Glossary.text("priority", test.app.systemModel.kind), "the popup says " + text.text);
                test.check(isInWindow(test, popup), "the popup leaves the window");
                test.shot("10k-glossary-priority");
            },
            delay: 500
        },
        {
            name: "glossary: narrow window",
            run: () => test.app.width = test.app.minimumWidth,
            until: () => test.app.globalDrawer.collapsed,
            delay: 800
        },
        {
            name: "glossary: word explained in the narrow window",
            run: () => {
                const popup = mark(test, "priority").popup;
                test.check(popup.opened && isInWindow(test, popup), "the popup leaves the narrow window");
                test.shot("10k-glossary-narrow");
            }
        },
        {
            name: "glossary: more in the guide",
            run: () => {
                test.restoreWindowSize();
                mark(test, "priority").popup.link.follow();
            },
            until: () => top(test).isGuide && top(test).file === "options.md" && !top(test).settling,
            delay: 500,
            then: () => test.check(top(test).anchor === "priority", "the link opened " + top(test).anchor)
        },
        {
            name: "glossary: full list",
            run: () => test.app.showDoc("glossary.md", "derivation"),
            until: () => top(test).isGuide && top(test).file === "glossary.md" && !top(test).settling,
            delay: 800,
            then: () => {
                test.check(top(test).guide.error === "" && top(test).guide.blocks.some(block => block.anchor === "derivation"), "the guide does not explain derivation");
                const heading = test.findChild(top(test), "guideBlocks").headingItem("derivation");
                const place = heading.mapToItem(top(test), 0, 0).y;
                test.check(place >= 0 && place < test.app.height / 2, "the guide shows another word, derivation is at " + place);
                test.shot("10k-glossary-guide");
            }
        },
        {
            name: "glossary: turned off",
            run: () => {
                test.app.showSettings("app");
                const box = test.findChild(test.app.sectionPages.settings, "showTerms");
                test.check(box !== null && box.checked, "Explain terms is not on at first");
                box.toggle();
                box.toggled();
                test.check(!test.app.settingsModel.show_terms, "the box did not turn the setting off");
                test.app.showOption(option);
            },
            until: () => mark(test, "priority") !== null,
            delay: 500,
            then: () => {
                test.check(!mark(test, "priority").visible, "the question mark is still there");
                test.app.settingsModel.set_show_terms(true);
                test.check(mark(test, "priority").visible, "the question mark did not come back");
            }
        },
        {
            name: "glossary: settings",
            run: () => test.app.showSettings("app"),
            delay: 800,
            then: () => test.shot("10k-glossary-settings")
        },
        {
            name: "glossary: back",
            run: () => {
                test.app.showSettings("system");
                test.app.showSection("overview");
            },
            delay: 500
        }
    ];
}
