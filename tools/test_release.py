"""Tests of the release decisions: tools/release_fingerprint.py and the dev
host updater's release selection (deploy/rs09-update).

    python tools/test_release.py

Needs git and cargo (`cargo metadata` and `cargo tree` of this checkout).
The change cases edit the inputs the fingerprint is computed from (blob ids,
dependency lines, toolchain), not the checkout.
"""
import importlib.machinery
import importlib.util
import pathlib
import subprocess
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import release_fingerprint as fp  # noqa: E402

BLOBS = fp.tracked_blobs()
SETUP = {
    component: (fp.metadata(spec["target"]), fp.tree(spec["package"], spec["target"]))
    for component, spec in fp.COMPONENTS.items()
}


def read(path):
    """A tracked file's text; a file the test adds is empty."""
    file = ROOT / path
    return file.read_text(encoding="utf-8", errors="replace") if file.is_file() else ""


def digest(component, blobs=BLOBS, deps=None, toolchain="1.97.0"):
    meta, tree = SETUP[component]
    lines = fp.lines_for(component, meta, tree if deps is None else deps, blobs, read, toolchain)
    return fp.parse(fp.render(lines))[0]


BASE = {component: digest(component) for component in fp.COMPONENTS}


def changed(paths=(), deps=None, toolchain="1.97.0"):
    """The components whose fingerprint differs after `paths` change (a
    path not tracked yet is added) and `deps(component, lines)` edits the
    dependency lines."""
    blobs = dict(BLOBS)
    for path in paths:
        blobs[path] = "0" * 40
    out = set()
    for component in fp.COMPONENTS:
        lines = deps(component, list(SETUP[component][1])) if deps else None
        if digest(component, blobs, lines, toolchain) != BASE[component]:
            out.add(component)
    return out


def bump(name, version):
    def edit(component, lines):
        return sorted(
            f"{name} {version}|{line.split('|', 1)[1]}" if line.split(" ")[0] == name else line
            for line in lines
        )
    return edit


class Decisions(unittest.TestCase):
    def test_docs_and_ci_only(self):
        self.assertEqual(changed(["docs/live-world.md", "README.md", "AGENTS.md",
                                  "crates/server/README.md", ".github/workflows/compatibility.yml",
                                  "oracle/crafting-weaving/Adapter.java", "xtask/src/main.rs",
                                  "crates/headless/src/lib.rs"]), set())

    def test_tests_only(self):
        self.assertEqual(changed(["crates/server/tests/live_world.rs",
                                  "crates/client/tests/menus.rs",
                                  "crates/server/examples/npc_session.rs",
                                  "crates/client/src/part_pose_tests.rs",
                                  "crates/client/src/ui/state_button_tests.rs",
                                  "fixtures/players/parts.json"]), set())

    def test_server_only(self):
        self.assertEqual(changed(["crates/server/src/world/live/talk.rs"]), {"server"})
        self.assertEqual(changed(["crates/server/src/world/live/new_module.rs"]), {"server"})
        self.assertEqual(changed(["deploy/rs09-update"]), {"server"})

    def test_client_only(self):
        self.assertEqual(changed(["crates/client/src/main.rs"]), {"client"})
        self.assertEqual(changed(["crates/audio/src/lib.rs"]), {"client"})
        self.assertEqual(changed(["vendor/macroquad/src/text.rs"]), {"client"})
        self.assertEqual(changed(["deploy/client/play.ps1"]), {"client"})
        # Compiled into the client by include_str!.
        self.assertEqual(changed(["fixtures/npc-spawns/npc_spawns.json"]), {"client"})

    def test_shared(self):
        self.assertEqual(changed(["crates/protocol/src/lib.rs"]), {"server", "client"})
        self.assertEqual(changed(["crates/cache/src/lib.rs"]), {"server", "client"})
        # Compiled into the protocol crate by include_bytes!.
        self.assertEqual(changed(["fixtures/public-chat/huffman.bin"]), {"server", "client"})
        self.assertEqual(changed([fp.WORKFLOW]), {"server", "client"})
        self.assertEqual(changed(toolchain="1.98.0"), {"server", "client"})

    def test_lockfile_only(self):
        # Cargo.lock is not a file input: a lock change that leaves both
        # trees alone (a dev-dependency, xtask) publishes nothing.
        self.assertEqual(changed(["Cargo.lock"]), set())
        server_names = {line.split(" ")[0] for line in SETUP["server"][1]}
        client_names = {line.split(" ")[0] for line in SETUP["client"][1]}
        self.assertIn("rusqlite", server_names - client_names)
        self.assertIn("fontdue", client_names - server_names)
        self.assertIn("serde", server_names & client_names)
        self.assertEqual(changed(deps=bump("rusqlite", "v9.9.9")), {"server"})
        self.assertEqual(changed(deps=bump("fontdue", "v9.9.9")), {"client"})
        self.assertEqual(changed(deps=bump("serde", "v9.9.9")), {"server", "client"})

    def test_trees_hold_only_their_binary(self):
        server = {line.split(" ")[0] for line in SETUP["server"][1]}
        client = {line.split(" ")[0] for line in SETUP["client"][1]}
        self.assertNotIn("macroquad", server)
        self.assertNotIn("rs09-server", client)
        for names in (server, client):
            self.assertNotIn("xtask", names)
            self.assertNotIn("rs09-headless", names)

    def test_test_only_needs_a_cfg_test_declaration(self):
        path = pathlib.PurePosixPath("crates/x/src/a_tests.rs")
        self.assertTrue(fp.test_only(path, {"lib.rs": "#[cfg(test)]\nmod a_tests;\n"}))
        self.assertTrue(fp.test_only(path, {"lib.rs": '#[cfg(test)]\n#[path = "a_tests.rs"]\nmod tests;\n'}))
        self.assertFalse(fp.test_only(path, {"lib.rs": "mod a_tests;\n"}))
        self.assertFalse(fp.test_only(path, {"lib.rs": "pub fn f() {}\n"}))

    def test_dependency_lines_drop_paths_and_repeats(self):
        rows = [
            r"macroquad v0.4.16 (G:\work\vendor\macroquad)|audio,default",
            "macroquad v0.4.16 (/home/runner/work/vendor/macroquad)|audio,default (*)",
            "macroquad_macro v0.1.8 (proc-macro)|",
            "serde v1.0.0|derive (*)",
            "serde v1.0.0|derive",
        ]
        self.assertEqual(
            fp.dependency_lines(rows),
            ["macroquad v0.4.16|audio,default", "macroquad_macro v0.1.8 (proc-macro)|", "serde v1.0.0|derive"],
        )

    def test_decision(self):
        new = ("b" * 64, "c" * 40, [])
        same = ("b" * 64, "a" * 40, [])
        other = ("d" * 64, "a" * 40, [])
        self.assertEqual(fp.decision(None, new, False, False), (True, "no fingerprint on the last release"))
        self.assertEqual(fp.decision(same, new, False, False), (False, "skipped: inputs unchanged"))
        self.assertEqual(fp.decision(other, new, False, False), (True, "inputs changed"))
        self.assertFalse(fp.decision(other, new, True, False)[0])
        self.assertEqual(fp.decision(same, new, True, True), (True, "forced"))

    def test_parse_round_trip(self):
        text = fp.render(["component server", "file a b"], "f" * 40)
        digest_, commit, body = fp.parse(text)
        self.assertEqual((commit, body), ("f" * 40, ["component server", "file a b"]))
        self.assertEqual(digest_, fp.parse(fp.render(["component server", "file a b"]))[0])
        self.assertIsNone(fp.parse("something else\n"))


SERVER_ASSETS = ("rs09-server-linux-x86_64.tar.gz", "rs09-server-linux-x86_64.tar.gz.sha256")
CLIENT_ASSETS = ("rs09-client-windows-x86_64.zip", "rs09-client-windows-x86_64.zip.sha256", "fingerprint.txt")


def release(tag, published, assets=SERVER_ASSETS, draft=False, prerelease=False):
    return {
        "tag_name": tag, "published_at": published, "draft": draft, "prerelease": prerelease,
        "assets": [{"name": n, "browser_download_url": f"https://example.invalid/{tag}/{n}"} for n in assets],
    }


MIXED = [
    release("client-2026.12.03-ccccccc", "2026-12-03T10:00:00Z", CLIENT_ASSETS),
    release("server-2026.12.04-ddddddd", "2026-12-04T10:00:00Z", draft=True),
    release("server-2026.12.05-eeeeeee", "2026-12-05T10:00:00Z", prerelease=True),
    release("server-2026.12.02-bbbbbbb", "2026-12-02T10:00:00Z"),
    release("v0.1.0", "2026-11-28T17:23:11Z"),
    release("client-2026.12.01-aaaaaaa", "2026-12-01T10:00:00Z", CLIENT_ASSETS),
]


class Selection(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        loader = importlib.machinery.SourceFileLoader("rs09_update", str(ROOT / "deploy/rs09-update"))
        spec = importlib.util.spec_from_loader("rs09_update", loader)
        cls.updater = importlib.util.module_from_spec(spec)
        loader.exec_module(cls.updater)

    def test_updater_takes_the_newest_server_release(self):
        self.assertEqual(self.updater.select_release(MIXED)["tag_name"], "server-2026.12.02-bbbbbbb")

    def test_updater_keeps_v_releases(self):
        only_old = [r for r in MIXED if not r["tag_name"].startswith("server-")]
        self.assertEqual(self.updater.select_release(only_old)["tag_name"], "v0.1.0")
        newer_v = MIXED + [release("v0.2.0", "2026-12-06T00:00:00Z")]
        self.assertEqual(self.updater.select_release(newer_v)["tag_name"], "v0.2.0")

    def test_updater_never_takes_a_client_release(self):
        clients = [r for r in MIXED if r["tag_name"].startswith("client-")]
        self.assertIsNone(self.updater.select_release(clients))
        # Not even one carrying files of the server asset's names.
        odd = release("client-2026.12.09-fffffff", "2026-12-09T00:00:00Z")
        self.assertEqual(self.updater.select_release(MIXED + [odd])["tag_name"], "server-2026.12.02-bbbbbbb")

    def test_updater_passes_over_a_server_release_without_its_asset(self):
        bare = release("server-2026.12.08-0000000", "2026-12-08T00:00:00Z", ("fingerprint.txt",))
        self.assertEqual(self.updater.select_release(MIXED + [bare])["tag_name"], "server-2026.12.02-bbbbbbb")
        self.assertIsNone(self.updater.select_release([]))

    def test_workflow_finds_each_components_last_release(self):
        self.assertEqual(fp.latest_release("server", MIXED)["tag_name"], "server-2026.12.02-bbbbbbb")
        self.assertEqual(fp.latest_release("client", MIXED)["tag_name"], "client-2026.12.03-ccccccc")
        self.assertEqual(fp.latest_release("server", MIXED[4:5])["tag_name"], "v0.1.0")
        self.assertIsNone(fp.latest_release("client", MIXED[3:5]))


def has_commits(*commits):
    return all(
        subprocess.run(["git", "cat-file", "-e", c + "^{commit}"], cwd=ROOT, capture_output=True).returncode == 0
        for c in commits
    )


@unittest.skipUnless(has_commits("f231ef3", "a2b6f0c"), "the pinned merge commits are not in this clone")
class Notes(unittest.TestCase):
    """Merges #65 (server), #22 (protocol, server, headless, xtask) and #59
    (server) of CodeWithBryan/rustscape."""

    def listed(self, component):
        meta, tree = SETUP[component]
        text = fp.render(fp.lines_for(component, meta, tree, BLOBS, read, "1.97.0"), "a2b6f0c")
        out = fp.notes("f231ef3^1", fp.parse(text)[2], text, "CodeWithBryan/rustscape")
        return [line.split("]")[0][4:] for line in out.splitlines() if line.startswith("- [#")]

    def test_server_lists_every_server_merge(self):
        self.assertEqual(self.listed("server"), ["65", "22", "59"])

    def test_client_lists_only_the_protocol_merge(self):
        self.assertEqual(self.listed("client"), ["22"])

    def test_first_release(self):
        text = fp.render(["component client"], "a" * 40)
        self.assertEqual(fp.notes(None, [], text, "o/r"), "First release of this component.\n")


if __name__ == "__main__":
    unittest.main(verbosity=2)
