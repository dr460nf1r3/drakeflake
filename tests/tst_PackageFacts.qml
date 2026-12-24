import QtQuick
import QtTest

import "../src/qml/pages/packages"

Item {
    id: root

    width: 600
    height: 400

    Component {
        id: factsComponent

        PackageFacts {
            width: root.width
            app: null
        }
    }

    TestCase {
        function definedIn(meta: var): var {
            const facts = createTemporaryObject(factsComponent, root, {
                meta: meta
            });
            return findChild(facts, "definedIn");
        }

        function test_theLinkNamesTheLockedRevision(): void {
            const rev = "a".repeat(40);
            const position = "pkgs/by-name/he/hello/package.nix:12";
            const file = "pkgs/by-name/he/hello/package.nix#L12";
            compare(definedIn({
                position: position,
                nixpkgsRev: rev
            }).url, "https://github.com/NixOS/nixpkgs/blob/" + rev + "/" + file);
            compare(definedIn({
                position: position
            }).url, "https://github.com/NixOS/nixpkgs/blob/master/" + file);
        }

        function test_aFileOutsideOfNixpkgsIsNoLink(): void {
            const label = definedIn({
                position: "/nix/store/x-source/a<b>.nix:12"
            });
            verify(label.visible);
            compare(label.url, "");
            compare(label.text, "/nix/store/x-source/a&lt;b&gt;.nix:12");
        }

        name: "PackageFacts"
        when: windowShown
    }
}
