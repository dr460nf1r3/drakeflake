import QtQuick
import QtTest

import "../src/qml/pages/actions/formats.js" as Formats

TestCase {
    function test_diskAndIsoFormatsStart(): void {
        for (const format of ["iso", "iso-installer", "qemu", "qemu-efi", "raw", "raw-efi"])
            verify(Formats.startable(format), format);
    }

    function test_cloudFormatsDoNotStart(): void {
        verify(!Formats.startable("amazon"));
        verify(!Formats.startable(""));
    }

    function test_everyStartableFormatHasALabel(): void {
        const labels = Formats.labels();
        for (const format of ["iso", "iso-installer", "qemu", "qemu-efi", "raw", "raw-efi"])
            verify((labels[format] || "").length > 0, format);
    }

    name: "Formats"
}
