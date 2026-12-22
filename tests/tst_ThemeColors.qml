import QtQuick
import QtTest

import org.kde.syntaxhighlighting

import "../src/qml/components"
import "../src/qml/components/themecache.js" as ThemeCache

Item {
    id: root

    width: 200
    height: 200

    Component {
        id: themeColorsComponent

        ThemeColors {
        }
    }

    TestCase {
        function test_defaultTransparent(): void {
            let colors = createTemporaryObject(themeColorsComponent, root);
            verify(!!colors, "Component exists");
            compare(colors.background, '#00000000');
            compare(colors.text, '#00000000');
        }

        function test_defaultUnloaded(): void {
            let colors = createTemporaryObject(themeColorsComponent, root);
            verify(!!colors, "Component exists");
            verify(!colors.loaded);
            compare(colors.ansi.length, 0);
        }

        function test_emptyThemeNameStaysUnloaded(): void {
            let colors = createTemporaryObject(themeColorsComponent, root, {
                themeName: "Breeze Dark"
            });
            verify(!!colors, "Component exists");
            tryCompare(colors, "loaded", true);
            colors.themeName = "";
            verify(!colors.loaded);
            compare(colors.ansi.length, 0);
            compare(colors.background, '#00000000');
        }

        function test_unknownThemeNameStaysUnloadedAndWarns(): void {
            let colors = createTemporaryObject(themeColorsComponent, root);
            verify(!!colors, "Component exists");
            ignoreWarning(new RegExp("theme colours not read: No Such Theme"));
            colors.themeName = "No Such Theme";
            wait(200);
            verify(!colors.loaded);
            compare(colors.background, '#00000000');
        }

        function test_twoReadersShareOneParsedTheme(): void {
            let first = createTemporaryObject(themeColorsComponent, root, {
                themeName: "Breeze Dark"
            });
            let second = createTemporaryObject(themeColorsComponent, root, {
                themeName: "Breeze Dark"
            });
            tryCompare(first, "loaded", true);
            tryCompare(second, "loaded", true);
            compare(first.ansi.length, 8);
            compare(second.background, first.background);
        }

        function test_anInstalledThemeIsReadFromItsFile(): void {
            let found = null;
            ThemeCache.colors("Custom", Qt.resolvedUrl("fixtures/themes/custom.theme").toString(), colors => found = colors);
            tryVerify(() => found !== null);
            compare(found.background, "#101010");
        }

        function test_parseReadsEditorAndTextColours(): void {
            const parsed = ThemeCache.parse(JSON.stringify({
                "editor-colors": {
                    BackgroundColor: "#101010"
                },
                "text-styles": {
                    Normal: {
                        "text-color": "#eeeeee"
                    },
                    Alert: {
                        "text-color": "#ff0000"
                    }
                }
            }));
            compare(parsed.background, "#101010");
            compare(parsed.text, "#eeeeee");
            compare(parsed.ansi.length, 8);
            compare(parsed.ansi[1], "#ff0000");
            compare(parsed.ansi[0], "#eeeeee");
        }

        function test_parseRefusesAThemeWithoutColours(): void {
            compare(ThemeCache.parse("{}"), null);
        }

        name: "ThemeColorsTests"
        when: windowShown
    }
}
