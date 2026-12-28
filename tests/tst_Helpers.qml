import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/main/helpers.js" as Helpers

Item {
    id: root

    width: 200
    height: 200

    Component {
        id: pageComponent

        Kirigami.Page {
        }
    }

    Kirigami.PageRow {
        id: pages

        anchors.fill: parent
    }

    TestCase {
        function test_popToFirstLeavesOnlyTheFirstPage(): void {
            for (let count = 0; count < 4; count++)
                pages.push(pageComponent.createObject(pages));

            const first = pages.items[0];
            Helpers.popToFirst(pages);
            compare(pages.depth, 1);
            compare(pages.items[0], first);
            Helpers.popToFirst(pages);
            compare(pages.depth, 1);
        }

        function test_leadingNumberIgnoresTheUnit(): void {
            compare(Helpers.leadingNumber("every 45 minutes", 7), 45);
            compare(Helpers.leadingNumber("12", 7), 12);
            compare(Helpers.leadingNumber("no limit", 7), 7);
        }

        function test_docTextEmpty(): void {
            compare(Helpers.docText(""), "");
        }

        function test_docTextStripsImageToAltText(): void {
            compare(Helpers.docText("See ![logo](https://example.com/a.png) here"), "See logo here");
        }

        function test_docTextStripsReferenceImage(): void {
            compare(Helpers.docText("See ![logo][ref] here"), "See logo here");
        }

        function test_docTextRewritesMystRole(): void {
            compare(Helpers.docText("Enable {option}`services.foo` now"), "Enable `services.foo` now");
        }

        function test_docTextNamesTheTargetOfAnEmptyLink(): void {
            compare(Helpers.docText("use [](#opt-services.foo) or [](#sec-foo) or [text](#opt-bar)"), "use `services.foo` or `sec-foo` or [text](#opt-bar)");
        }

        function test_docTextRewritesAdmonitionHeader(): void {
            compare(Helpers.docText("::: {.warning}"), "**warning:**");
        }

        function test_durationPicksTheUnit(): void {
            compare(Helpers.duration(59), "59 s");
            compare(Helpers.duration(90), "2 min");
            compare(Helpers.duration(3599), "1 h 0 min");
            compare(Helpers.duration(5400), "1 h 30 min");
        }

        function test_changeKeyNamesTheSpecialisation(): void {
            compare(Helpers.changeKey("option", "a.b", ""), "option:a.b");
            compare(Helpers.changeKey("package", "git", "gaming"), "specialisation:gaming:package:git");
        }

        function test_trimSlashKeepsTheRootJoinable(): void {
            compare(Helpers.trimSlash("/") + "/", "/");
            compare(Helpers.trimSlash("/etc/nixos/") + "/", "/etc/nixos/");
            compare(Helpers.trimSlash("/etc/nixos"), "/etc/nixos");
        }

        function test_handbookUrlIsHttps(): void {
            verify(Helpers.handbookUrl().startsWith("https://"));
        }

        function test_escapeHtml(): void {
            compare(Helpers.escapeHtml('<a href="x&y">'), '&lt;a href=&quot;x&amp;y&quot;&gt;');
        }

        function test_unescapeHtml(): void {
            compare(Helpers.unescapeHtml("&lt;b&gt; &amp; &quot;q&quot;"), '<b> & "q"');
        }

        function test_richTextWrapsAndEscapes(): void {
            compare(Helpers.richText("a<b"), "<span>a&lt;b</span>");
        }

        function test_escapeMarkdownKeepsMarksLiteral(): void {
            compare(Helpers.escapeMarkdown("![x](http://a/b.png) <b>y</b> *z*"), "\\!\\[x\\]\\(http://a/b.png\\) \\<b\\>y\\</b\\> \\*z\\*");
            compare(Helpers.escapeMarkdown("plain-host"), "plain-host");
        }

        function test_escapeMarkdownRendersAsTyped(): void {
            const typed = "![x](http://a/b.png) <b>y</b> _z_ `c` #1 a&amp;b";
            const edit = Qt.createQmlObject("import QtQuick; TextEdit { textFormat: TextEdit.MarkdownText }", root);
            edit.text = "**" + Helpers.escapeMarkdown(typed) + "**";
            compare(edit.getText(0, edit.length), typed);
            edit.destroy();
        }

        function test_linkEscapesUrlAndLabel(): void {
            compare(Helpers.link("https://example.com/?a=1&b=2", 'A "B"'), '<a href="https://example.com/?a=1&amp;b=2">A &quot;B&quot;</a>');
        }

        function test_shortRevTruncates(): void {
            compare(Helpers.shortRev("abcdef1234567890"), "abcdef123456");
        }

        function test_shortRevEmpty(): void {
            compare(Helpers.shortRev(""), "");
        }

        function test_oneMatchIsSingular(): void {
            compare(Helpers.matches(1), "1 match");
            compare(Helpers.matches(0), "0 matches");
            compare(Helpers.matchingOptions(1), "1 matching option");
            compare(Helpers.matchingOptions(2), "2 matching options");
            compare(Helpers.matchingOptions(1, true), "Nothing matches every word. 1 option matches some of them");
            compare(Helpers.matchingOptions(2, true), "Nothing matches every word. 2 options match some of them");
        }

        function test_matchingThemePicksLongest(): void {
            let themes = [
                {
                    name: "Catppuccin"
                },
                {
                    name: "Catppuccin Mocha"
                }
            ];
            compare(Helpers.matchingHighlightTheme("catppuccin-mocha-mauve", themes), "Catppuccin Mocha");
        }

        function test_matchingThemeNoMatch(): void {
            let themes = [
                {
                    name: "Catppuccin Mocha"
                }
            ];
            compare(Helpers.matchingHighlightTheme("breeze dark", themes), "");
        }

        function test_ageInDaysNow(): void {
            compare(Helpers.ageInDays(Date.now() / 1000), 0);
        }

        function test_docTextPassesPlainThrough(): void {
            compare(Helpers.docText("Just some text"), "Just some text");
        }

        function test_docTextUndefined(): void {
            compare(Helpers.docText(undefined), "");
        }

        function test_externalLinkAllowsHttpAndHttps(): void {
            compare(Helpers.externalLink("https://nixos.org/manual"), "https://nixos.org/manual");
            compare(Helpers.externalLink("HTTP://example.com"), "HTTP://example.com");
        }

        function test_externalLinkRefusesOtherSchemes(): void {
            compare(Helpers.externalLink("file:///etc/passwd"), "");
            compare(Helpers.externalLink("javascript:alert(1)"), "");
            compare(Helpers.externalLink("mailto:a@example.com"), "");
            compare(Helpers.externalLink(" https://example.com"), "");
            compare(Helpers.externalLink(""), "");
        }

        function test_externalLinkUndoesLinkEscaping(): void {
            compare(Helpers.externalLink("https://example.com/?a=1&amp;b=2"), "https://example.com/?a=1&b=2");
            compare(Helpers.externalLink(Helpers.escapeHtml("file:///x?y=1&z")), "");
        }

        function test_guideLink(): void {
            compare(Helpers.guideLink("options.md", "intro.md"), {
                file: "options.md",
                anchor: ""
            });
            compare(Helpers.guideLink("#the-console", "applying.md"), {
                file: "applying.md",
                anchor: "the-console"
            });
            compare(Helpers.guideLink("maintenance.md#cleanup", ""), {
                file: "maintenance.md",
                anchor: "cleanup"
            });
            compare(Helpers.guideLink("../secret.md", ""), null);
            compare(Helpers.guideLink("https://example.com/a.md", ""), null);
            compare(Helpers.guideLink("", "intro.md"), null);
        }

        function test_dateWithAge(): void {
            const now = Date.now() / 1000;
            compare(Helpers.dateWithAge(0), "");
            compare(Helpers.dateWithAge(Date.UTC(1980, 0, 1) / 1000), "");
            verify(Helpers.dateWithAge(now).endsWith("(today)"));

            const midnight = new Date().setHours(0, 0, 0, 0) / 1000;
            verify(Helpers.dateWithAge(midnight).endsWith("(today)"));
            verify(Helpers.dateWithAge(midnight - 1).endsWith("(yesterday)"));
            verify(Helpers.dateWithAge(midnight - 5 * 86400 + 43200).endsWith("(5 days ago)"));
        }

        function test_aLongTypeIsCutAndStillReadsLikeTheType(): void {
            compare(Helpers.typeText("boolean"), "boolean");
            compare(Helpers.typeText("attribute set of (atom or list of (atom or null))"), "attribute set of (atom or list of (atom…");
        }

        function test_fillLeavesInsertedTextAlone(): void {
            compare(Helpers.fill("%1 has %3 of %2, %1", "%2", "%1 $&", 4), "%2 has 4 of %1 $&, %2");
            compare(Helpers.fill("%1% and %2", "a"), "a% and %2");
        }

        function test_canEditTextFollowsTheField(): void {
            const field = {
                canUndo: false,
                canRedo: true,
                canPaste: true,
                readOnly: false,
                selectedText: "",
                undo: () => {},
                redo: () => {},
                cut: () => {},
                copy: () => {},
                paste: () => {},
                selectAll: () => {}
            };
            verify(!Helpers.canEditText(field, "undo"));
            verify(Helpers.canEditText(field, "redo"));
            verify(!Helpers.canEditText(field, "cut"));
            verify(!Helpers.canEditText(field, "copy"));
            verify(Helpers.canEditText(field, "paste"));
            verify(Helpers.canEditText(field, "selectAll"));

            field.selectedText = "x";
            verify(Helpers.canEditText(field, "cut"));
            verify(Helpers.canEditText(field, "copy"));
            field.readOnly = true;
            verify(!Helpers.canEditText(field, "cut"));
            verify(Helpers.canEditText(field, "copy"));
        }

        function test_canEditTextNeedsTheFunction(): void {
            verify(!Helpers.canEditText(null, "copy"));
            verify(!Helpers.canEditText({
                selectedText: "x"
            }, "copy"));
        }

        name: "HelpersTests"
        when: windowShown
    }
}
