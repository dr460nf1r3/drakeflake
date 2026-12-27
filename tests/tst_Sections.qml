import QtQuick
import QtTest

import "../src/qml/main/sections.js" as Sections

TestCase {
    function test_namesAreUnique(): void {
        const names = Sections.all().map(section => section.name);
        compare(new Set(names).size, names.length);
    }

    function test_groupsOnlyGrow(): void {
        const groups = Sections.all().map(section => section.group);
        for (let i = 1; i < groups.length; i++)
            verify(groups[i] >= groups[i - 1], "group goes back at " + i);
    }

    function test_findAndTitle(): void {
        compare(Sections.find("log").title, "Console");
        compare(Sections.find("missing"), null);
        compare(Sections.title("missing"), "");
    }

    function test_shortcutsUseCtrlWithTheKey(): void {
        compare(Sections.shortcut("overview"), "Ctrl+1");
        compare(Sections.shortcut("inputs"), "Ctrl+9");
        compare(Sections.shortcut("tree"), "");
    }

    function test_keysAreUnique(): void {
        const keys = Sections.all().filter(section => section.key !== undefined).map(section => section.key);
        compare(new Set(keys).size, keys.length);
    }

    function test_impermanenceIsLinuxOnly(): void {
        verify(Sections.offered("impermanence", false));
        verify(!Sections.offered("impermanence", true));
        verify(Sections.offered("options", true));
        verify(Sections.offered("not-a-section", true));
    }

    function test_aHomeHidesWhatOnlyASystemHas(): void {
        for (const name of ["home", "impermanence"]) {
            verify(!Sections.offered(name, false, false), name);
            verify(Sections.offered(name, false, true), name);
        }
        verify(!Sections.offered("impermanence", true, true));
        verify(Sections.offered("packages", false, false));
    }

    function test_optionSections(): void {
        for (const name of ["options", "tree", "configured", "home", "hometree"])
            verify(Sections.showsOptions(name), name);
        verify(!Sections.showsOptions("packages"));
        verify(!Sections.showsOptions("missing"));
    }

    function test_aViewMarksTheEntryItBelongsTo(): void {
        compare(Sections.sidebarEntry("tree"), "options");
        compare(Sections.sidebarEntry("configured"), "options");
        compare(Sections.sidebarEntry("home"), "home");
        compare(Sections.sidebarEntry("hometree"), "home");
        compare(Sections.sidebarEntry("caches"), "inputs");
    }

    function test_everyGroupAfterTheFirstHasATitle(): void {
        for (const section of Sections.all().filter(each => each.group > 0))
            verify(Sections.groups()[section.group].length > 0, section.name);
    }

    function test_helpTopics(): void {
        compare(Sections.helpTopic("tree"), "options.md#browse-all-options-as-a-tree");
        compare(Sections.helpTopic("docs"), "");
        compare(Sections.helpTopic("missing"), "");
    }

    name: "Sections"
}
