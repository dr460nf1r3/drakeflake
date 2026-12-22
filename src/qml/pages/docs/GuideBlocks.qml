pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQml.Models
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: guide

    required property var app
    required property var blocks

    signal linkActivated(string link)

    function headingItem(anchor: string): Item {
        for (let i = 0; i < repeater.count; i++) {
            const block = guide.blocks[i];

            if (block.kind === "heading" && block.anchor === anchor)
                return repeater.itemAt(i);
        }

        return null;
    }

    spacing: Kirigami.Units.largeSpacing

    Repeater {
        id: repeater

        model: guide.blocks

        delegate: DelegateChooser {
            role: "kind"

            DelegateChoice {
                roleValue: "heading"

                Kirigami.Heading {
                    id: heading

                    required property var modelData

                    Layout.fillWidth: true
                    Layout.topMargin: Kirigami.Units.largeSpacing
                    objectName: "guide-heading"
                    level: Math.min(5, heading.modelData.level)
                    text: guide.app.guideText(heading.modelData.text)
                    textFormat: Text.MarkdownText
                    wrapMode: Text.Wrap
                }
            }

            DelegateChoice {
                roleValue: "code"

                CodeBlock {
                    id: code

                    required property var modelData

                    Layout.fillWidth: true
                    objectName: "guide-code"
                    text: code.modelData.text
                    highlightNix: code.modelData.language === "nix"
                    themeName: guide.app.highlightTheme
                }
            }

            DelegateChoice {
                roleValue: "image"

                GuideImage {
                    id: image

                    required property var modelData

                    Layout.fillWidth: true
                    objectName: "guide-image"
                    source: image.modelData.source
                    alt: image.modelData.alt
                    preferredWidth: image.modelData.width ?? 0
                    naturalWidth: image.modelData.natural_width
                    naturalHeight: image.modelData.natural_height
                }
            }

            DelegateChoice {
                roleValue: "note"

                GuideNote {
                    id: note

                    required property var modelData

                    Layout.fillWidth: true
                    objectName: "guide-note"
                    warning: note.modelData.tone === "warning"
                    text: guide.app.guideText(note.modelData.text)

                    onLinkActivated: link => guide.linkActivated(link)
                }
            }

            DelegateChoice {
                GuideText {
                    id: paragraph

                    required property var modelData

                    Layout.fillWidth: true
                    objectName: "guide-text"
                    text: guide.app.guideText(paragraph.modelData.text)

                    onLinkActivated: link => guide.linkActivated(link)
                }
            }
        }
    }
}
