pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

import "helpers.js" as Helpers
import "sections.js" as Sections

KeyMenu {
    id: viewMenu

    required property var app
    required property bool generations
    readonly property alias backAction: backAction

    function offers(section: string): bool {
        return Sections.offered(section, viewMenu.app.macos, viewMenu.app.systemModel.capabilities.whole_system);
    }

    title: qsTr("View")

    SectionItem {
        app: viewMenu.app
        section: "overview"
    }

    SectionItem {
        app: viewMenu.app
        section: "changes"
    }

    SectionItem {
        app: viewMenu.app
        section: "options"
    }

    KeyMenu {
        title: qsTr("Option Views")

        SectionItem {
            app: viewMenu.app
            section: "tree"
        }

        SectionItem {
            app: viewMenu.app
            section: "configured"
        }
    }

    SectionItem {
        app: viewMenu.app
        section: "home"
        shown: viewMenu.offers("home")
    }

    SectionItem {
        app: viewMenu.app
        section: "hometree"
        shown: viewMenu.offers("hometree")
    }

    SectionItem {
        app: viewMenu.app
        section: "packages"
    }

    SectionItem {
        app: viewMenu.app
        section: "recipes"
    }

    SectionItem {
        app: viewMenu.app
        section: "functions"
    }

    SectionItem {
        app: viewMenu.app
        section: "generations"
        shown: viewMenu.generations
    }

    Controls.MenuSeparator {
    }

    KeyMenu {
        title: Sections.groups()[1]

        SectionItem {
            app: viewMenu.app
            section: "actions"
        }

        SectionItem {
            app: viewMenu.app
            section: "cleanup"
        }

        SectionItem {
            app: viewMenu.app
            section: "services"
            shown: viewMenu.offers("services")
        }

        SectionItem {
            app: viewMenu.app
            section: "installed"
        }

        SectionItem {
            app: viewMenu.app
            section: "vulnerabilities"
        }

        SectionItem {
            app: viewMenu.app
            section: "inputs"
        }

        SectionItem {
            app: viewMenu.app
            section: "caches"
            shown: viewMenu.offers("caches")
        }

        SectionItem {
            app: viewMenu.app
            section: "upgrade"
        }

        SectionItem {
            app: viewMenu.app
            section: "checkup"
        }

        SectionItem {
            app: viewMenu.app
            section: "pulls"
        }

        SectionItem {
            app: viewMenu.app
            section: "devshells"
        }

        SectionItem {
            app: viewMenu.app
            section: "fleet"
            shown: viewMenu.app.fleetModel?.available === true
        }

        SectionItem {
            app: viewMenu.app
            section: "secrets"
        }

        SectionItem {
            app: viewMenu.app
            section: "impermanence"
            shown: viewMenu.offers("impermanence")
        }

        SectionItem {
            app: viewMenu.app
            section: "history"
        }
    }

    Controls.MenuSeparator {
    }

    SectionItem {
        app: viewMenu.app
        section: "log"
    }

    SectionItem {
        app: viewMenu.app
        section: "settings"
    }

    SectionItem {
        app: viewMenu.app
        section: "docs"
    }

    SectionItem {
        app: viewMenu.app
        section: "about"
    }

    Controls.MenuSeparator {
    }

    Controls.Action {
        id: backAction

        text: qsTr("Back")
        shortcut: "Ctrl+["
        enabled: viewMenu.app.pageStack.depth > 1

        onTriggered: Helpers.goBack(viewMenu.app.pageStack)
    }
}
