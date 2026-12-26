.pragma library

function steps(test) {
    const tour = () => test.app.tour;
    const top = () => test.app.pageStack.items[test.app.pageStack.depth - 1];
    const button = name => test.findChild(test.app.footer, name);
    const shot = name => test.shot((test.isDarwin ? "darwin-" : "") + "tour-" + name);
    const before = {};

    const press = name => {
        const found = button(name);
        test.check(found !== null && found.visible && found.enabled, name + " cannot be pressed at " + tour().step);
        found.clicked();
    };

    const checkFrame = () => {
        const frame = tour().frame;
        test.check(frame.visible && frame.width > 0 && frame.height > 0, "no frame at " + tour().step);
        test.check(!tour().astray, "the page of " + tour().step + " is not open");
    };

    return [
        {
            name: "tour: the card",
            run: () => {
                before.count = test.app.changeModel.count;
                before.preview = test.app.changeModel.preview();
                before.commit = test.app.systemModel.last_commit;
                test.check(!tour().active, "the tour opened by itself");
                test.app.showSection("overview");
            },
            until: () => test.findChild(test.app.sectionPages.overview, "takeTour").visible,
            delay: 500
        },
        {
            name: "tour: take it",
            run: () => {
                shot("card");
                test.findChild(test.app.sectionPages.overview, "takeTour").clicked();
            },
            timeout: 900000,
            until: () => tour().active && tour().canContinue,
            then: () => test.check(!tour().offered, "the card stays next to the running tour"),
            delay: 500
        },
        {
            name: "tour: find",
            run: () => {
                shot("welcome");
                press("tourNext");
            },
            until: () => tour().step === "find" && tour().frame.visible,
            then: () => {
                const found = tour().suggestion;
                const wanted = test.isDarwin ? undefined : test.app.systemModel.home_users.length > 0 ? "home-manager.users.alice.programs.btop.enable" : "programs.htop.enable";
                test.check(found?.name === wanted, "the tour suggests " + found?.name);
                test.check(!button("tourNext").enabled, "Next works without an option");
                checkFrame();
            },
            delay: 1000
        },
        {
            name: "tour: the suggested row",
            run: () => shot("find"),
            delay: 500
        },
        {
            name: "tour: open an option",
            run: () => {
                const found = tour().suggestion;
                const model = found?.section === "home" ? test.app.homeModel : test.app.optionModel;
                test.check(!found || model.total > 0, "the suggested search finds nothing");
                before.option = found?.name ?? "programs.zsh.enable";
                test.app.showOption(before.option, model);
            },
            timeout: 600000,
            until: () => tour().step === "read" && tour().frame.visible && ["ready", "error"].includes(top().info.valueState),
            then: checkFrame,
            delay: 800
        },
        {
            name: "tour: stage a value",
            run: () => {
                shot("read");
                press("tourNext");
                test.check(!button("tourNext").enabled, "Next works before anything is staged");
                top().edit(top().editText === "true" ? "false" : "true");
            },
            until: () => tour().anchorKey === "stage" && test.findChild(top(), "stageChange").enabled,
            delay: 800
        },
        {
            name: "tour: the change is staged",
            run: () => {
                checkFrame();
                shot("stage");
                test.findChild(top(), "stageChange").clicked();
            },
            until: () => tour().staged && button("tourNext").enabled,
            then: () => test.check(test.app.changeModel.count === before.count + 1, "staged " + test.app.changeModel.count + " after " + before.count)
        },
        {
            name: "tour: skip",
            run: () => {
                press("tourSkip");
                test.app.showSection("overview");
                test.check(!tour().active && !tour().offered, "a skipped tour is offered again");
                test.check(test.app.changeModel.count === before.count + 1, "skipping changed what is staged");
                test.app.showSettings("system");
            },
            delay: 500
        },
        {
            name: "tour: go on from the settings",
            run: () => test.findChild(test.app.sectionPages.settings, "settingsTour").clicked(),
            until: () => tour().step === "stage" && top().optionName === before.option,
            then: () => {
                test.check(tour().staged, "the tour forgot what was staged");
                test.check(!tour().astray, "the tour looks for a button that is off");
            }
        },
        {
            name: "tour: review",
            run: () => press("tourNext"),
            until: () => tour().step === "review" && test.app.section === "changes" && tour().frame.visible,
            then: checkFrame,
            delay: 800
        },
        {
            name: "tour: open the preview",
            run: () => {
                shot("review");
                test.app.sectionPages.changes.tourAnchors.preview.trigger();
            },
            until: () => tour().previewed && tour().frame.visible,
            then: () => test.check(top().text !== before.preview, "the preview misses the staged value"),
            delay: 800
        },
        {
            name: "tour: where to apply",
            run: () => {
                shot("preview");
                press("tourNext");
            },
            until: () => tour().step === "apply" && tour().frame.visible,
            then: checkFrame,
            delay: 800
        },
        {
            name: "tour: the smallest window",
            run: () => {
                shot("apply");
                test.app.width = test.app.minimumWidth;
                test.app.height = test.app.minimumHeight;
            },
            until: () => test.app.width === test.app.minimumWidth && tour().frame.visible && !tour().overflowed && button("tourNext").mapToItem(null, 0, 0).y < test.app.minimumHeight,
            then: () => {
                for (const name of ["tourText", "tourSkip", "tourNext"]) {
                    const item = button(name);
                    const end = item.mapToItem(null, item.width, item.height);
                    test.check(end.x <= test.app.width && end.y <= test.app.height, name + " ends at " + end.x + ", " + end.y);
                }
                checkFrame();
            },
            delay: 800
        },
        {
            name: "tour: the smallest window, settled",
            run: () => shot("narrow"),
            delay: 500
        },
        {
            name: "tour: the end",
            run: () => {
                test.restoreWindowSize();
                press("tourNext");
            },
            until: () => tour().step === "end" && test.app.width === 1600,
            delay: 800
        },
        {
            name: "tour: the last step",
            run: () => shot("end"),
            delay: 500
        },
        {
            name: "tour: nothing is left",
            run: () => {
                test.check(!button("tourSkip").visible, "the last step still offers to skip");
                press("tourUnstage");
                test.check(!tour().active && !tour().offered, "the tour did not end");
                test.check(test.app.changeModel.count === before.count, "the tour left " + test.app.changeModel.count + " changes, there were " + before.count);
                test.check(test.app.changeModel.preview() === before.preview, "the tour changed the files to write");
                test.check(test.app.systemModel.last_commit === before.commit && !test.app.systemModel.running, "the tour wrote to the flake");
            }
        }
    ];
}
