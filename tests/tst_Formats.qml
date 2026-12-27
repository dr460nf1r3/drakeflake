import QtQuick
import QtTest

import "../src/qml/pages/actions/formats.js" as Formats

TestCase {
    function test_onlyWhatQemuReadsStartsInAVm(): void {
        for (const file of ["/nix/store/x/nixos.iso", "/x/nixos.qcow2", "/x/nixos.img", "/x/disk.vmdk", "/x/disk.vhd"])
            verify(Formats.startable(file), file);
        for (const file of ["", "/x/nixos.qcow2.gz", "/x/image.tar.gz", "/x/nixos.img.zst"])
            verify(!Formats.startable(file), file);
    }

    name: "Formats"
}
