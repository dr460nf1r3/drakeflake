pragma ComponentBehavior: Bound

// qmllint disable import
// (`QtQuick.NativeStyle` only builds on macOS and Windows: Linux qmllint cannot resolve it)
import QtQuick
import QtQuick.Templates as T
import QtQuick.NativeStyle as NativeStyle

// qmllint disable Quick.controls-native-customize
// qmllint disable unresolved-type missing-property unqualified
// (`ScrollBar` comes from `import QtQuick.Controls.macOS`: another macOS-only module)

T.ScrollView {
    id: scrollView

    implicitWidth: Math.max(implicitBackgroundWidth + leftInset + rightInset, implicitContentWidth + leftPadding + rightPadding)
    implicitHeight: Math.max(implicitBackgroundHeight + topInset + bottomInset, implicitContentHeight + topPadding + bottomPadding)
    rightPadding: scrollView.ScrollBar.vertical.implicitWidth + scrollView.padding
    bottomPadding: scrollView.effectiveScrollBarHeight + scrollView.padding

    ScrollBar.vertical: ScrollBar {
        parent: scrollView
        x: scrollView.mirrored ? 0 : scrollView.width - width
        y: 0
        height: scrollView.height - (scrollView.ScrollBar.horizontal.visible ? scrollView.ScrollBar.horizontal.height : 0)
        active: scrollView.ScrollBar.horizontal.active

        NativeStyle.ScrollViewCorner {
            y: parent.height
            control: scrollView
            visible: scrollView.ScrollBar.horizontal.visible
            useNinePatchImage: false
        }
    }
    ScrollBar.horizontal: ScrollBar {
        parent: scrollView
        x: 0
        y: scrollView.height - height
        width: scrollView.width - (scrollView.ScrollBar.vertical.visible ? scrollView.ScrollBar.vertical.width : 0)
        active: scrollView.ScrollBar.vertical.active
    }
}
