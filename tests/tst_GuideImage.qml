import QtQuick
import QtTest

import "../src/qml/pages/docs"

Item {
    id: root

    width: 600
    height: 600

    Component {
        id: missingComponent

        GuideImage {
            width: 500
            source: Qt.resolvedUrl("no-such-picture.png")
            alt: "<b>Options</b> page"
            preferredWidth: 0
            naturalWidth: 800
            naturalHeight: 600
        }
    }

    TestCase {
        function test_aMissingPictureShowsItsAltText(): void {
            ignoreWarning(/Cannot open: .*no-such-picture\.png/);
            const image = createTemporaryObject(missingComponent, root);
            verify(!!image);
            const picture = findChild(image, "guidePicture");
            tryCompare(picture, "status", Image.Error);
            const missing = findChild(image, "guidePictureMissing");
            verify(!!missing);
            verify(missing.visible);
            compare(missing.textFormat, Text.PlainText);
            verify(missing.text.indexOf("<b>Options</b> page") >= 0, missing.text);
            compare(picture.height, 0);
            compare(image.implicitHeight, missing.implicitHeight);
        }

        name: "GuideImageTests"
    }
}
