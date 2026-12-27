pragma ComponentBehavior: Bound

import QtQuick

import "../pages"
import "sections.js" as Sections

QtObject {
    id: pages

    required property var app
    readonly property Component options: Component {
        OptionsPage {
            app: pages.app
        }
    }
    readonly property Component tree: Component {
        TreePage {
            app: pages.app
        }
    }
    readonly property Component hometree: Component {
        TreePage {
            app: pages.app
            home: true
        }
    }
    readonly property Component optionDetails: Component {
        OptionDetailsPage {
            app: pages.app
        }
    }
    readonly property Component configured: Component {
        ConfiguredPage {
            app: pages.app
        }
    }
    readonly property Component home: Component {
        HomeManagerPage {
            app: pages.app
        }
    }
    readonly property Component preview: Component {
        PreviewPage {
            app: pages.app
        }
    }
    readonly property Component packageDetails: Component {
        PackageDetailsPage {
            app: pages.app
        }
    }
    readonly property Component packages: Component {
        PackagesPage {
            app: pages.app
        }
    }
    readonly property Component functions: Component {
        FunctionsPage {
            app: pages.app
        }
    }
    readonly property Component functionDetails: Component {
        FunctionDetailsPage {
            app: pages.app
        }
    }
    readonly property Component changes: Component {
        ChangesPage {
            app: pages.app
        }
    }
    readonly property Component about: Component {
        AboutPage {
            app: pages.app
        }
    }
    readonly property Component generations: Component {
        GenerationsPage {
            app: pages.app
        }
    }
    readonly property Component actions: Component {
        ActionsPage {
            app: pages.app
        }
    }
    readonly property Component cleanup: Component {
        CleanupPage {
            app: pages.app
        }
    }
    readonly property Component installed: Component {
        InstalledPage {
            app: pages.app
        }
    }
    readonly property Component services: Component {
        ServicesPage {
            app: pages.app
        }
    }
    readonly property Component vulnerabilities: Component {
        VulnerabilitiesPage {
            app: pages.app
        }
    }
    readonly property Component inputs: Component {
        InputsPage {
            app: pages.app
        }
    }
    readonly property Component upgrade: Component {
        UpgradePage {
            app: pages.app
        }
    }
    readonly property Component checkup: Component {
        CheckupPage {
            app: pages.app
        }
    }
    readonly property Component pulls: Component {
        PullRequestsPage {
            app: pages.app
        }
    }
    readonly property Component devshells: Component {
        DevShellsPage {
            app: pages.app
        }
    }
    readonly property Component fleet: Component {
        FleetPage {
            app: pages.app
        }
    }
    readonly property Component secrets: Component {
        SecretsPage {
            app: pages.app
        }
    }
    readonly property Component impermanence: Component {
        ImpermanencePage {
            app: pages.app
        }
    }
    readonly property Component history: Component {
        HistoryPage {
            app: pages.app
        }
    }
    readonly property Component overview: Component {
        OverviewPage {
            app: pages.app
        }
    }
    readonly property Component log: Component {
        LogPage {
            app: pages.app
        }
    }
    readonly property Component docs: Component {
        DocsPage {
            app: pages.app
        }
    }
    readonly property Component guide: Component {
        GuidePage {
            app: pages.app
        }
    }
    readonly property Component pageTitle: Component {
        PageTitle {
        }
    }
    readonly property Component help: Component {
        HelpAction {
            app: pages.app
        }
    }
    readonly property Component target: Component {
        TargetAction {
            app: pages.app
        }
    }
    readonly property Component settings: Component {
        SettingsPage {
            app: pages.app
        }
    }
    readonly property Component recipes: Component {
        RecipesPage {
            app: pages.app
        }
    }
    readonly property Component caches: Component {
        CachesPage {
            app: pages.app
        }
    }

    function addHelp(page: var, section: string): void {
        const term = Sections.term(section);
        if (term !== "")
            (pages.pageTitle.createObject(page, {
                    page: page,
                    term: term
                }) as PageTitle).attach();
        if (pages.app.targetsModel !== null)
            page.actions.push(pages.target.createObject(page));
        if (Sections.helpTopic(section) !== "")
            page.actions.push(pages.help.createObject(page, {
                section: section
            }));
    }

    function forSection(name: string): Component {
        return Sections.find(name) !== null ? pages[name] : null;
    }
}
