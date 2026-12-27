import QtQuick
import QtTest

import "../src/qml/pages/fleet/status.js" as Status

TestCase {
    function test_uptimePicksTheLargestUnit(): void {
        compare(Status.uptime(-1), "");
        compare(Status.uptime(59), "up 0 minutes");
        compare(Status.uptime(60), "up 1 minute");
        compare(Status.uptime(7200), "up 2 hours");
        compare(Status.uptime(86400), "up 1 day");
        compare(Status.uptime(3 * 86400 + 5), "up 3 days");
    }

    function test_diskLeavesOutUnknownSpace(): void {
        compare(Status.disk({
            root_free: -1,
            nix_free: -1
        }), "");
        verify(Status.disk({
            root_free: 1073741824,
            nix_free: -1
        }).startsWith("/ 1"));
        verify(Status.disk({
            root_free: 1073741824,
            nix_free: 1073741824
        }).indexOf(" · /nix ") > 0);
    }

    function test_commitWords(): void {
        const commit = (word, revision) => Status.commit({
                commit: word,
                revision: revision
            });

        compare(commit("matches", "0123456789abcdef"), "matches the flake");
        compare(commit("differs", "0123456789abcdef"), "0123456789ab, differs from the flake");
        compare(commit("dirty", "0123456789abcdef-dirty"), "matches, built from uncommitted changes");
        compare(commit("not_recorded", ""), "not recorded");
        compare(commit("unknown", "0123456789abcdef"), "0123456789ab");
        compare(commit("unknown", ""), "");
    }

    function test_pendingWords(): void {
        const pending = (behind, ahead, effect) => Status.pendingText({
                behind: behind,
                ahead: ahead,
                effect: effect,
                commits: []
            });

        compare(Status.pendingText(null), "");
        compare(pending(0, 0, ""), "");
        compare(pending(1, 0, "differs"), "1 commit behind the flake. They change this node.");
        compare(pending(3, 0, "same"), "3 commits behind the flake. Nothing in this node changes with them, so it needs no deploy.");
        compare(pending(3, 0, ""), "3 commits behind the flake. Compare with Flake tells whether they change this node.");
        compare(pending(0, 2, ""), "The node runs 2 commits that are not in the checked out branch.");
    }

    function test_nixpkgsWords(): void {
        const nixpkgs = (word, revision) => Status.nixpkgs({
                nixpkgs: word,
                nixpkgs_revision: revision
            });

        compare(nixpkgs("matches", "0123456789abcdef"), "matches the lock");
        compare(nixpkgs("differs", "0123456789abcdef"), "0123456789ab, differs from the lock");
        compare(nixpkgs("unknown", ""), "");
    }

    function test_reachWords(): void {
        compare(Status.reachText("online"), "online");
        compare(Status.reachText("failed"), "check failed");
        compare(Status.reachText("unchecked"), "");
    }

    function test_deployStatesHaveTextAndTone(): void {
        compare(Status.deployText(""), "");
        compare(Status.deployText("pushing"), "copying to the node");
        compare(Status.deployText("done", "switch"), "deployed");
        compare(Status.deployText("done", "build"), "built");
        compare(Status.deployText("done", "push"), "copied to the node");
        compare(Status.deployText("done", "dry_activate"), "dry activation done");
        compare(Status.deployText("done", "upload_keys"), "keys uploaded");
        compare(Status.deployTone("done"), "positive");
        compare(Status.deployTone("failed"), "negative");
        compare(Status.deployTone("stopped"), "warning");
        compare(Status.deployTone("building"), "info");
    }

    // The column width and the details come from these texts.
    function test_theStateTextsHoldWhatTheCellShows(): void {
        const row = {
            reach: "online",
            state: "running",
            health: "",
            upkeep_chore: "collect",
            upkeep: "running"
        };
        compare(Status.stateTexts(row), ["collecting garbage", "running"]);

        row.health = "healthy";
        compare(Status.stateTexts(row), ["collecting garbage"]);

        row.upkeep = "";
        compare(Status.stateTexts(row), ["healthy after the deploy"]);
    }

    function test_aNodeWithoutNixosIsNamed(): void {
        const row = {
            reach: "online",
            state: "not_nixos"
        };
        compare(Status.nodeState(row), "not NixOS");
        compare(Status.stateTone(Status.nodeState(row)), "warning");
    }

    function test_aCancelledInstallTellsWhetherDisksWereTouched(): void {
        const ended = {
            node: "alpha",
            result: "cancelled",
            wiped: true
        };
        verify(Status.bootstrapResult(ended).includes("half written"));
        ended.wiped = false;
        verify(Status.bootstrapResult(ended).includes("before its disks were formatted"));
    }

    name: "FleetStatus"
}
