.pragma library

function steps(test) {
    return [
        {
            name: "window title",
            run: () => {
                const host = test.app.systemModel.host;
                test.check(host !== "", "no host for the window title");
                test.check(test.app.title.indexOf(host) >= 0, "title misses the host: " + test.app.title);
                test.check(test.app.dirty === (test.app.changeModel.count > 0), "dirty flag misses the staged changes");
            }
        },
        {
            name: "window geometry",
            run: () => {
                test.app.settingsModel.save_window_geometry(30, 40, 800, 600);
                const saved = test.app.settingsModel.window_geometry;
                test.check(saved.x === 30, "saved x lost: " + JSON.stringify(saved));
                test.check(saved.y === 40, "saved y lost: " + JSON.stringify(saved));
                test.check(saved.width === 800, "saved width lost: " + JSON.stringify(saved));
                test.check(saved.height === 600, "saved height lost: " + JSON.stringify(saved));

                test.app.width = 500;
                test.app.height = 400;
                test.app.windowKeeper.restore();
                test.check(test.app.width === 800 && test.app.height === 600, "restore missed: " + test.app.width + "x" + test.app.height);
            }
        },
        {
            name: "accessibility flags",
            run: () => {
                test.check(typeof test.app.reduceTransparency === "boolean", "no transparency flag on the window");
                test.check(typeof test.app.reduceMotion === "boolean", "no motion flag on the window");
            }
        },
        {
            name: "window fullscreen",
            run: () => {
                test.app.menuBar.fullscreenAction.trigger();
                test.check(test.app.fullscreen, "fullscreen did not engage");
                test.app.menuBar.fullscreenAction.trigger();
                test.check(!test.app.fullscreen, "fullscreen did not leave");
            },
            then: () => test.shot(test.isDarwin ? "darwin-window" : "11-window"),
            delay: 800
        },
        {
            name: "window size restored",
            run: () => test.restoreWindowSize(),
            until: () => test.app.width === 1600 && test.app.height === 900,
            delay: 800
        },
        {
            name: "a password question shows on every page",
            run: () => {
                test.app.showSection("inputs");
                test.app.header.question.consoleModel = {
                    prompt: "[sudo] password for alice:",
                    prompt_core: "",
                    prompt_password: true
                };
            },
            until: () => test.app.header.visible,
            then: () => test.shot("09r-question"),
            delay: 800
        },
        {
            name: "the question is gone after the answer",
            run: () => {
                test.app.header.question.consoleModel = Qt.binding(() => test.app.consoleModel);
            },
            until: () => !test.app.header.visible,
            then: () => test.check(test.app.header.height === 0, "the header keeps its room without a question")
        },
        {
            name: "hide the menu bar for the drawer header",
            run: () => {
                test.app.menuBar.hiddenForShot = true;
            },
            until: () => !test.app.menuBar.visible,
            delay: 500
        },
        {
            name: "drawer header keeps its height without a menu bar",
            run: () => {
                const header = test.app.globalDrawer.header;
                const page = test.app.pageStack.items[0];
                const toolbar = page ? page.globalToolBarItem : null;
                const logo = test.findChild(header, "drawerLogo");
                test.checkHeadersAligned("hidden menu bar");
                test.check(toolbar !== null && Math.abs(header.height - toolbar.height) <= 1, "hidden menu bar: drawer header is " + header.height + " px, the page toolbar " + (toolbar ? toolbar.height : "missing"));
                test.check(logo !== null && logo.width >= test.smallIcon, "hidden menu bar: the logo is " + (logo ? logo.width : "missing") + " px wide");
                test.app.menuBar.hiddenForShot = false;
            },
            until: () => test.app.menuBar.visible,
            delay: 500
        },
        {
            name: "drawer header lines up with the page toolbar",
            run: () => {
                test.check(test.app.menuBar.visible && test.app.menuBar.height > 0, "the menu bar is hidden");
                test.check(!test.app.globalDrawer.collapsed, "the drawer is collapsed at full size");
                test.checkHeadersAligned("expanded drawer");
                test.app.width = test.app.minimumWidth;
            },
            until: () => test.app.globalDrawer.collapsed,
            delay: 800
        },
        {
            name: "collapsed drawer header lines up",
            run: () => {
                test.checkHeadersAligned("collapsed drawer");
                test.shot(test.isDarwin ? "darwin-drawer-collapsed" : "11b-drawer-collapsed");
            },
            delay: 500
        },
        {
            name: "window size restored after the drawer",
            run: () => test.restoreWindowSize(),
            until: () => test.app.width === 1600 && test.app.height === 900,
            delay: 800
        }
    ];
}
