import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages/packages"

Item {
    id: root

    // The flake check has no icon theme. Kirigami looks up a file like a name, so this one stands in for an icon that the theme has.
    readonly property string inTheme: Qt.resolvedUrl("fixtures/catalog/icons/kate.png").toString()
    readonly property string inNoTheme: "org.example.InNoTheme"
    readonly property string picture: Qt.resolvedUrl("fixtures/catalog/icons/firefox.png").toString()

    width: 200
    height: 200

    Component {
        id: iconComponent

        AppIcon {
        }
    }

    TestCase {
        function shown(icon: var): string {
            return ["appThemeIcon", "appPicture", "appFallback"].filter(name => findChild(icon, name).visible).join(", ");
        }

        function test_theThemeComesFirstThenThePictureThenThePackage_data(): var {
            return [
                {
                    tag: "in the theme",
                    themeName: root.inTheme,
                    source: root.picture,
                    expected: "appThemeIcon",
                    loaded: ""
                },
                {
                    tag: "not in the theme",
                    themeName: root.inNoTheme,
                    source: root.picture,
                    expected: "appPicture",
                    loaded: root.picture
                },
                {
                    tag: "in neither",
                    themeName: root.inNoTheme,
                    source: "",
                    expected: "appFallback",
                    loaded: ""
                },
                {
                    tag: "broken picture",
                    themeName: root.inNoTheme,
                    source: Qt.resolvedUrl("no-such.png").toString(),
                    expected: "appFallback",
                    loaded: Qt.resolvedUrl("no-such.png").toString()
                },
                {
                    tag: "refused name",
                    themeName: "",
                    source: root.picture,
                    expected: "appPicture",
                    loaded: root.picture
                }
            ];
        }

        function test_theThemeComesFirstThenThePictureThenThePackage(data: var): void {
            const icon = createTemporaryObject(iconComponent, root, {
                themeName: data.themeName,
                source: data.source
            });
            const themeIcon = findChild(icon, "appThemeIcon");
            tryVerify(() => data.themeName === "" || themeIcon.status !== Kirigami.Icon.Loading);
            tryVerify(() => shown(icon) === data.expected, 5000, shown(icon));
            compare(findChild(icon, "appPicture").source.toString(), data.loaded);
        }

        function test_anotherNameIsLookedUpAgain(): void {
            const icon = createTemporaryObject(iconComponent, root, {
                themeName: root.inNoTheme,
                source: root.picture
            });
            tryVerify(() => shown(icon) === "appPicture");
            icon.themeName = root.inTheme;
            tryVerify(() => findChild(icon, "appThemeIcon").status === Kirigami.Icon.Ready);
            compare(shown(icon), "appThemeIcon");
        }

        name: "AppIcon"
        when: windowShown
    }
}
