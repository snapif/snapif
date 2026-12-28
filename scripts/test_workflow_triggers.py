#!/usr/bin/env python3
"""Lock Recipe A: ci.yml compiles on PR and merge_group only."""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from bash_path import bash_path, share_with_bash

ROOT = Path(__file__).resolve().parents[1]
WORKFLOWS = ROOT / ".github" / "workflows"


def _on_block(text: str) -> str:
    start = text.index("\non:")
    rest = text[start + 1 :]
    end = rest.index("\njobs:")
    block = rest[:end]
    lines = []
    for line in block.splitlines():
        stripped = line.split("#", 1)[0].rstrip()
        if stripped:
            lines.append(stripped)
    return "\n".join(lines)


class WorkflowTriggerTests(unittest.TestCase):
    def test_ci_has_no_push_compile(self) -> None:
        on_block = _on_block((WORKFLOWS / "ci.yml").read_text(encoding="utf-8"))
        self.assertIn("pull_request:", on_block)
        self.assertIn("workflow_dispatch:", on_block)
        self.assertIn("merge_group:", on_block)
        self.assertNotIn("push:", on_block)
        self.assertNotIn("tags:", on_block)
        self.assertNotIn("branches:", on_block)

    def test_actionlint_is_not_an_install_action_tool(self) -> None:
        text = (WORKFLOWS / "ci.yml").read_text(encoding="utf-8")
        self.assertNotIn("tool: actionlint@", text)
        self.assertIn("rhysd/actionlint@", text)

    def test_dco_is_workflow_not_probot(self) -> None:
        text = (WORKFLOWS / "dco.yml").read_text(encoding="utf-8")
        on_block = _on_block(text)
        self.assertIn("pull_request:", on_block)
        self.assertIn("merge_group:", on_block)
        self.assertIn("workflow_dispatch:", on_block)
        self.assertNotIn("branches:", on_block)
        self.assertIn("Signed-off-by:", text)
        self.assertIn("anthropic\\.com", text)
        self.assertIn("Claude-Session:", text)

    def test_gitleaks_gates_ci_and_is_not_an_install_action_tool(self) -> None:
        text = (WORKFLOWS / "ci.yml").read_text(encoding="utf-8")
        self.assertIn("name: Gitleaks", text)
        self.assertIn(
            "needs: [stealth, lint, workflows, test, gitleaks, fuzz, publish-dry-run, semver-checks]",
            text,
        )
        self.assertIn('test "$PUBLISH" = success', text)
        self.assertIn('test "$SEMVER" = success', text)
        self.assertIn("cargo publish --dry-run --locked", text)
        self.assertIn("cargo-semver-checks@0.50.0", text)
        self.assertIn("max_total_time=10", text)
        self.assertIn("cargo-fuzz@0.13.2", text)
        self.assertIn("RUSTUP_TOOLCHAIN: nightly", text)
        self.assertIn("--target x86_64-unknown-linux-gnu", text)
        self.assertIn('test "$GITLEAKS" = success', text)
        self.assertIn('test "$FUZZ" = success', text)
        self.assertNotIn("tool: gitleaks@", text)
        self.assertIn("gitleaks_8.30.1_linux_x64.tar.gz", text)

    def test_public_scanners_are_live(self) -> None:
        text = (WORKFLOWS / "security.yml").read_text(encoding="utf-8")
        live = "\n".join(
            line for line in text.splitlines() if not line.lstrip().startswith("#")
        )
        for needle in (
            "codeql-action",
            "dependency-review-action",
            "scorecard-action",
            "fossa-action",
            "FOSSA_API_KEY",
        ):
            self.assertIn(needle, live)
        on_block = _on_block(text)
        self.assertIn("pull_request:", on_block)
        self.assertIn("workflow_dispatch:", on_block)
        self.assertNotIn("push:", on_block)

    def test_release_please_runs_on_main_and_does_not_test(self) -> None:
        text = (WORKFLOWS / "release-please.yml").read_text(encoding="utf-8")
        on_block = _on_block(text)
        self.assertIn("push:", on_block)
        self.assertIn("branches: [main]", on_block)
        self.assertIn("workflow_dispatch:", on_block)
        self.assertNotIn("pull_request:", on_block)
        self.assertNotIn("cargo test", text)
        self.assertIn("bash publisher/scripts/publish-crate.sh", text)
        self.assertIn("CARGO_REGISTRY_TOKEN", text)
        self.assertIn("git tag -s -f", text)
        self.assertIn("allow-loopback-pinentry", text)
        self.assertIn("passphrase-fd 3", text)
        self.assertIn("gpg.program", text)
        self.assertIn("GPG_PRIVATE_KEY", text)
        self.assertIn("actions: write", text)
        self.assertIn('gh workflow run Release --ref main --repo "$REPO" -f tag="$TAG"', text)
        self.assertIn(
            "github.event_name == 'workflow_dispatch' && inputs.tag != ''",
            text,
        )
        publish = (ROOT / "scripts" / "publish-crate.sh").read_text(encoding="utf-8")
        self.assertIn("cargo publish --locked", publish)
        self.assertIn("snapif-release", publish)
        release = (WORKFLOWS / "release.yml").read_text(encoding="utf-8")
        release_on = _on_block(release)
        self.assertIn("workflow_dispatch:", release_on)
        self.assertIn("push:", release_on)
        self.assertIn('tags:', release_on)
        self.assertIn('"snapif-v[0-9]+.[0-9]+.[0-9]+"', release)
        self.assertNotIn("pull_request:", release_on)
        for needle in (
            "bash scripts/install-dist.sh",
            'git show "FETCH_HEAD:scripts/install-dist.sh"',
            "actions/attest-build-provenance@",
            "sigstore/cosign-installer@",
            "cargo-cyclonedx@0.5.9",
            "HOMEBREW_TAP_TOKEN",
            "snapif-sbom.cdx.json",
            "bash scripts/attach-release-signatures.sh",
            'toolchain: "1.95"',
            "publishing=false",
            "plan-dist-manifest.json",
        ):
            self.assertIn(needle, release)
        for banned in (
            "cargo-dist-installer.sh",
            "cargo-dist-installer.ps1",
            "sh.rustup.rs",
            "publish-scoop",
            "winget",
            "chocolatey",
            "npm-package",
        ):
            self.assertNotIn(banned, release)
        config = (ROOT / "release-please-config.json").read_text(encoding="utf-8")
        self.assertNotIn("release-as", config)
        self.assertIn('"release-type": "rust"', config)
        approve = (WORKFLOWS / "auto-approve.yml").read_text(encoding="utf-8")
        self.assertIn("startsWith(github.head_ref, 'release-please')", approve)
        after = (WORKFLOWS / "release-please-after-merge.yml").read_text(
            encoding="utf-8"
        )
        on_block = _on_block(after)
        self.assertIn("workflow_run:", on_block)
        self.assertIn("workflow_dispatch:", on_block)
        self.assertIn('workflows: ["CI", "Auto-approve"]', after)
        self.assertIn("python3 scripts/release_please_after_merge.py", after)
        self.assertIn("github.event.workflow_run.head_sha", after)
        script = (ROOT / "scripts" / "release_please_after_merge.py").read_text(
            encoding="utf-8"
        )
        self.assertIn('"Release Please"', script)
        self.assertIn("github-actions[bot]", script)
        self.assertIn('head.startswith("release-please")', script)
        self.assertIn("draft pull request", script)
        self.assertIn('trigger == "Auto-approve" and attempt <= 6', script)
        self.assertIn('if trigger == "Auto-approve":\n        return 1', script)

    def test_composite_action_does_not_interpolate_inputs_in_run(self) -> None:
        text = (ROOT / ".github" / "actions" / "snapif" / "action.yml").read_text(
            encoding="utf-8"
        )
        run = text.split("run:", 1)[1]
        self.assertNotIn("${{", run)
        for name in (
            "SNAPIF_ACTION_PATH",
            "SNAPIF_MODE",
            "SNAPIF_CALL",
            "SNAPIF_STATE",
            "SNAPIF_POLICY",
            "SNAPIF_QUESTION",
            "SNAPIF_DENY_LABEL",
            "SNAPIF_VERSION",
        ):
            self.assertIn(f"{name}:", text)
            self.assertIn(f"${name}", run)

    def test_ci_light_path_is_the_release_bot(self) -> None:
        text = (WORKFLOWS / "ci.yml").read_text(encoding="utf-8")
        needle = "run: cargo check --locked --all-targets"
        bot = "github.event.pull_request.user.login == 'github-actions[bot]'"
        self.assertEqual(text.count(needle), 2)
        start = 0
        for _ in range(2):
            at = text.index(needle, start)
            window = text[max(0, at - 500) : at]
            self.assertIn(bot, window)
            self.assertIn("startsWith(github.head_ref, 'release-please')", window)
            start = at + len(needle)
        self.assertEqual(
            text.count("github.event.pull_request.user.login != 'github-actions[bot]'"),
            4,
        )

    def test_signature_script_rejects_a_plain_version_tag(self) -> None:
        script = ROOT / "scripts" / "attach-release-signatures.sh"
        with tempfile.TemporaryDirectory() as tmp:
            asset = Path(tmp) / "snapif.tar.xz"
            asset.write_text("not a real archive\n", encoding="utf-8")
            env = os.environ.copy()
            env.update(
                {
                    "DRY_RUN": "1",
                    "TAG": "snapif-v0.2.0",
                    "REPO": "snapif/snapif",
                    "ARTIFACTS": bash_path(tmp),
                }
            )
            env = share_with_bash(env, "DRY_RUN", "TAG", "REPO", "ARTIFACTS")
            ok = subprocess.run(
                ["bash", bash_path(script)],
                check=False,
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(ok.returncode, 0, ok.stderr)
            self.assertIn("SUBJECT: snapif.tar.xz", ok.stdout)
            env["TAG"] = "v0.2.0"
            bad = subprocess.run(
                ["bash", bash_path(script)],
                check=False,
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(bad.returncode, 1)
            self.assertIn("snapif-vX.Y.Z", bad.stderr)

    def test_make_scans_fuzz_manifest(self) -> None:
        text = (ROOT / "Makefile").read_text(encoding="utf-8")
        deny = "cargo deny --manifest-path fuzz/Cargo.toml check"
        forbid = "bash scripts/forbid-deps.sh fuzz/Cargo.toml"
        self.assertEqual(text.count(deny), 3)
        self.assertEqual(text.count(forbid), 3)

    def test_dependabot_pin_plus_patch_can_auto_merge(self) -> None:
        module = _automerge()
        pin = "02cb101ec7c40f2c49e1d9714d64511d8e1b74de"
        pin_and_patch = [
            {
                "dependencyName": "dtolnay/rust-toolchain",
                "updateType": "version-update:semver-major",
                "prevVersion": pin,
            },
            {
                "dependencyName": "taiki-e/install-action",
                "updateType": "version-update:semver-patch",
                "prevVersion": "2.87.20",
            },
        ]
        self.assertEqual(
            module.decision("version-update:semver-major", pin, pin_and_patch),
            "merge",
        )
        self.assertEqual(
            module.decision(
                "version-update:semver-major",
                pin,
                [
                    pin_and_patch[0],
                    {
                        "dependencyName": "actions/checkout",
                        "updateType": "version-update:semver-major",
                        "prevVersion": "4",
                    },
                ],
            ),
            "skip",
        )
        self.assertEqual(
            module.decision("version-update:semver-patch", "1.2.3", None),
            "merge",
        )
        self.assertEqual(
            module.decision("version-update:semver-minor", "1.2.3", []),
            "merge",
        )
        self.assertEqual(
            module.decision("version-update:semver-major", "1.2.3", None),
            "skip",
        )
        self.assertEqual(
            module.decision("version-update:semver-major", pin, []),
            "merge",
        )
        self.assertEqual(module.decision("", "", None), "skip")
        self.assertEqual(
            module.decision(
                "version-update:semver-major",
                "1.2.3",
                [{"updateType": "version-update:semver-patch"}],
            ),
            "merge",
        )
        text = (WORKFLOWS / "dependabot-auto-merge.yml").read_text(encoding="utf-8")
        self.assertIn("pull_request_target:", text)
        self.assertIn("workflow_dispatch:", text)
        self.assertIn("dependabot[bot]", text)
        self.assertIn("github.event.pull_request.base.sha", text)
        self.assertIn("persist-credentials: false", text)
        self.assertIn("gh pr merge --auto --squash", text)
        self.assertIn("dependabot/fetch-metadata@", text)
        self.assertNotIn("head.sha", text)
        self.assertNotIn("head.ref", text)
        approve = (WORKFLOWS / "auto-approve.yml").read_text(encoding="utf-8")
        self.assertNotIn("dependabot", approve)

    def test_dependabot_automerge_script_fails_closed(self) -> None:
        script = ROOT / "scripts" / "dependabot_automerge_ok.py"
        env = os.environ.copy()
        env["UPDATE_TYPE"] = "version-update:semver-major"
        env["PREV"] = "1.0.0"
        env["DEPS"] = "not-json"
        bad = subprocess.run(
            ["python3", str(script)],
            check=False,
            env=env,
            capture_output=True,
            text=True,
        )
        self.assertEqual(bad.returncode, 0, bad.stderr)
        self.assertEqual(bad.stdout.strip(), "decision=skip")

    def test_stealth_does_not_claim_an_unread_readme(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "scripts").mkdir()
            script = root / "scripts" / "assert-stealth.sh"
            script.write_text(
                (ROOT / "scripts" / "assert-stealth.sh").read_text(encoding="utf-8"),
                encoding="utf-8",
            )
            script.chmod(0o755)
            readme = root / "README.md"
            readme.write_text(
                "[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/15006/badge)]"
                "(https://www.bestpractices.dev/en/projects/15006)\n",
                encoding="utf-8",
            )
            (root / "Cargo.toml").write_text(
                'keywords = ["cli"]\ncategories = ["command-line-utilities"]\n',
                encoding="utf-8",
            )
            bin_dir = root / "bin"
            bin_dir.mkdir()
            gh = bin_dir / "gh"
            gh.write_text(
                "#!/bin/sh\n"
                'if [ "$1" = "repo" ]; then\n'
                "  printf '%s\\n' "
                '\'{"description":"Snapif","homepageUrl":"","repositoryTopics":'
                '[{"name":"rust"}],"isPrivate":false}\'\n'
                "  exit 0\n"
                "fi\n"
                "exit 1\n",
                encoding="utf-8",
            )
            gh.chmod(0o755)
            subprocess.run(["git", "init", "-q", "-b", "main"], cwd=root, check=True)
            subprocess.run(
                [
                    "git",
                    "remote",
                    "add",
                    "origin",
                    "https://github.com/snapif/snapif.git",
                ],
                cwd=root,
                check=True,
            )
            env = os.environ.copy()
            env["PATH"] = f"{bin_dir}{os.pathsep}{env.get('PATH', '')}"
            result = subprocess.run(
                ["bash", bash_path(script), "snapif/snapif"],
                cwd=root,
                check=False,
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertNotIn("FAIL:", result.stdout)
            self.assertNotIn("README badges match live signals", result.stdout)

    def test_stealth_uses_gh_exe_when_gh_is_absent(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "scripts").mkdir()
            script = root / "scripts" / "assert-stealth.sh"
            script.write_text(
                (ROOT / "scripts" / "assert-stealth.sh").read_text(encoding="utf-8"),
                encoding="utf-8",
            )
            script.chmod(0o755)
            (root / "Cargo.toml").write_text(
                'keywords = ["cli"]\ncategories = ["command-line-utilities"]\n',
                encoding="utf-8",
            )
            bin_dir = root / "bin"
            bin_dir.mkdir()
            for name in ("python3", "git", "grep", "dirname"):
                wrapper = bin_dir / name
                wrapper.write_text(
                    f"#!/bin/sh\nexec /usr/bin/{name} \"$@\"\n",
                    encoding="utf-8",
                )
                wrapper.chmod(0o755)
            gh_exe = bin_dir / "gh.exe"
            gh_exe.write_text(
                "#!/bin/sh\n"
                'if [ "$1" = "repo" ]; then\n'
                "  printf '%s\\n' "
                '\'{"description":"Snapif","homepageUrl":"","repositoryTopics":'
                '[{"name":"rust"}],"isPrivate":false}\'\n'
                "  exit 0\n"
                "fi\n"
                "exit 1\n",
                encoding="utf-8",
            )
            gh_exe.chmod(0o755)
            subprocess.run(["git", "init", "-q", "-b", "main"], cwd=root, check=True)
            subprocess.run(
                [
                    "git",
                    "remote",
                    "add",
                    "origin",
                    "https://github.com/snapif/snapif.git",
                ],
                cwd=root,
                check=True,
            )
            bash = shutil.which("bash")
            self.assertIsNotNone(bash)
            env = os.environ.copy()
            # Only the fake gh.exe is named gh. An absolute bash keeps
            # Linux CI from losing the shell when PATH is that directory.
            env["PATH"] = str(bin_dir)
            result = subprocess.run(
                [bash, bash_path(script), "snapif/snapif"],
                cwd=root,
                check=False,
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertNotIn("FAIL:", result.stdout)
            self.assertIn("OK: description is set", result.stdout)


class ScheduledFailureTests(unittest.TestCase):
    def test_scheduled_workflows_call_the_planner(self) -> None:
        for name in ("security.yml", "stale.yml"):
            text = (WORKFLOWS / name).read_text(encoding="utf-8")
            self.assertNotIn("--search", text)
            self.assertNotIn("gh issue comment", text)
            job = _job(text, "report-schedule")
            self.assertIn("python3 scripts/report_scheduled_failure.py", job)
            self.assertIn("persist-credentials: false", job)
            self.assertIn("issues: write", job)
            self.assertIn("contents: read", job)
            self.assertIn("vars.NIGHTLY_FAILURE_ASSIGNEE", job)
            self.assertIn("always() && github.event_name == 'schedule'", job)
        security = _job(
            (WORKFLOWS / "security.yml").read_text(encoding="utf-8"),
            "report-schedule",
        )
        self.assertIn("REPORT_WORKFLOW: security", security)
        self.assertIn(
            'REPORT_PREFIX: "nightly: Security scheduled run failed"',
            security,
        )
        stale = _job(
            (WORKFLOWS / "stale.yml").read_text(encoding="utf-8"),
            "report-schedule",
        )
        self.assertIn("REPORT_WORKFLOW: stale", stale)
        self.assertIn('REPORT_PREFIX: "nightly: Stale workflow failed"', stale)
        self.assertIn("needs: [stale]", stale)
        source = (ROOT / "scripts" / "report_scheduled_failure.py").read_text(
            encoding="utf-8"
        )
        self.assertNotIn("--search", source)
        self.assertNotIn("issue comment", source)

    def test_first_red_opens_an_assigned_issue(self) -> None:
        actions = _plan([], today="2026-10-18", run_id="99")
        self.assertEqual(len(actions), 1)
        created = actions[0]
        self.assertEqual(created["op"], "create")
        self.assertEqual(
            created["title"],
            "nightly: Security scheduled run failed: CodeQL (1 consecutive day)",
        )
        self.assertEqual(created["assignee"], "SebTardif")
        self.assertEqual(created["labels"], ["nightly-failure", "ready"])
        for needle in (
            "Failed jobs: CodeQL.",
            "This is day 1.",
            "https://github.com/snapif/snapif/actions/runs/99",
            '"workflow":"security"',
            '"first_failed_on":"2026-10-18"',
            '"signature":"CodeQL"',
            '"run_id":"99"',
        ):
            self.assertIn(needle, created["body"])
        self.assertNotIn("\u2014", created["body"])
        named = _plan([], today="2026-10-18", run_id="99", assignee="Ada")
        self.assertEqual(named[0]["assignee"], "Ada")

    def test_same_day_updates_and_later_day_replaces(self) -> None:
        current = _open(
            4,
            "2026-10-18",
            "2026-10-18",
            "CodeQL",
            "1",
        )
        updated = _plan([current], today="2026-10-18", run_id="2")
        self.assertEqual([item["op"] for item in updated], ["update"])
        self.assertEqual(updated[0]["number"], 4)
        self.assertNotIn("assignee", updated[0])
        self.assertEqual(updated[0]["labels"], ["nightly-failure", "ready"])
        self.assertIn('"run_id":"2"', updated[0]["body"])
        self.assertIn("(1 consecutive day)", updated[0]["title"])

        older = _open(4, "2026-10-17", "2026-10-17", "CodeQL", "1")
        replaced = _plan([older], today="2026-10-18", run_id="8")
        self.assertEqual([item["op"] for item in replaced], ["create", "close"])
        self.assertIn("(2 consecutive days)", replaced[0]["title"])
        self.assertIn('"first_failed_on":"2026-10-17"', replaced[0]["body"])
        self.assertEqual(replaced[1]["number"], 4)
        self.assertEqual(replaced[1]["comment"], "Superseded by #{created}.")

    def test_new_signature_replaces_even_on_the_same_day(self) -> None:
        current = _open(4, "2026-10-18", "2026-10-18", "CodeQL", "1")
        actions = _plan(
            [current],
            today="2026-10-18",
            run_id="8",
            results=[("CodeQL", "failure"), ("Scorecard", "failure")],
        )
        self.assertEqual([item["op"] for item in actions], ["create", "close"])
        self.assertIn("CodeQL, Scorecard", actions[0]["title"])
        self.assertIn("(1 consecutive day)", actions[0]["title"])
        self.assertIn('"first_failed_on":"2026-10-18"', actions[0]["body"])

    def test_same_run_is_a_noop_and_still_closes_a_duplicate(self) -> None:
        current = _open(8, "2026-10-18", "2026-10-18", "CodeQL", "99")
        self.assertEqual(
            _plan([current], today="2026-10-18", run_id="99"),
            [],
        )
        older = _open(3, "2026-10-17", "2026-10-17", "CodeQL", "1")
        actions = _plan([older, current], today="2026-10-18", run_id="99")
        self.assertEqual(
            actions,
            [
                {
                    "op": "close",
                    "number": 3,
                    "comment": "Superseded by #8.",
                }
            ],
        )

    def test_green_closes_prefix_matches_and_ignores_other_workflows(self) -> None:
        security = _open(4, "2026-10-17", "2026-10-17", "CodeQL", "1")
        legacy = {
            "number": 2,
            "title": "nightly: Security scheduled run failed",
            "body": "old",
            "created_on": "2026-10-16",
            "labels": [],
        }
        other = {
            "number": 9,
            "title": "nightly: Stale workflow failed: Stale (1 consecutive day)",
            "body": _report().state_comment("stale", "2026-10-18", "Stale", "3"),
            "created_on": "2026-10-18",
            "labels": ["nightly-failure"],
        }
        actions = _plan(
            [other, legacy, security],
            today="2026-10-18",
            run_id="10",
            results=[("CodeQL", "success"), ("Dependency Review", "skipped")],
        )
        self.assertEqual([item["op"] for item in actions], ["close", "close"])
        self.assertEqual({item["number"] for item in actions}, {2, 4})
        self.assertIn(
            "https://github.com/snapif/snapif/actions/runs/10",
            actions[0]["comment"],
        )

    def test_cancelled_and_empty_do_not_close(self) -> None:
        current = _open(4, "2026-10-17", "2026-10-17", "CodeQL", "1")
        self.assertEqual(
            _plan(
                [current],
                today="2026-10-18",
                run_id="10",
                results=[("CodeQL", "cancelled"), ("Scorecard", "success")],
            ),
            [],
        )
        self.assertEqual(
            _plan([current], today="2026-10-18", run_id="10", results=[]),
            [],
        )
        self.assertEqual(
            _plan(
                [current],
                today="2026-10-18",
                run_id="10",
                results=[("CodeQL", "unknown")],
            ),
            [],
        )

    def test_legacy_issue_from_an_earlier_day_keeps_its_start(self) -> None:
        legacy = {
            "number": 6,
            "title": "nightly: Security scheduled run failed",
            "body": "comment stack",
            "created_on": "2026-10-13",
            "labels": [],
        }
        actions = _plan([legacy], today="2026-10-18", run_id="11")
        self.assertEqual(actions[0]["op"], "create")
        self.assertIn('"first_failed_on":"2026-10-13"', actions[0]["body"])
        self.assertIn("(6 consecutive days)", actions[0]["title"])
        self.assertNotIn("\u2014", actions[0]["body"])

    def test_cli_creates_without_search(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            bin_dir = Path(tmp) / "bin"
            bin_dir.mkdir()
            log = Path(tmp) / "gh.log"
            gh = bin_dir / "gh"
            gh.write_text(
                "\n".join(
                    [
                        "#!/usr/bin/env python3",
                        "import json, os, sys",
                        "from pathlib import Path",
                        "Path(os.environ['GH_LOG']).open('a', encoding='utf-8').write(",
                        "    json.dumps(sys.argv[1:]) + '\\n'",
                        ")",
                        "cmd = sys.argv[1:3]",
                        "if cmd == ['issue', 'list']:",
                        "    print('[]')",
                        "elif cmd == ['label', 'list']:",
                        '    print(\'[{"name":"ready"},{"name":"nightly-failure"}]\')',
                        "elif cmd == ['issue', 'create']:",
                        "    print('7')",
                        "else:",
                        "    raise SystemExit('unexpected ' + ' '.join(sys.argv[1:]))",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            gh.chmod(0o755)
            env = os.environ.copy()
            env["PATH"] = f"{bin_dir}{os.pathsep}{env.get('PATH', '')}"
            env["SNAPIF_GH"] = json.dumps([sys.executable, str(gh)])
            env["GH_LOG"] = str(log)
            env["REPO"] = "snapif/snapif"
            env["RUN_ID"] = "99"
            env["RUN_URL"] = "https://github.com/snapif/snapif/actions/runs/99"
            env["REPORT_WORKFLOW"] = "security"
            env["REPORT_PREFIX"] = "nightly: Security scheduled run failed"
            env["ASSIGNEE"] = " "
            env["REPORT_TODAY"] = "2026-10-18"
            env["REPORT_RESULTS"] = "CodeQL=failure\nDependency Review=skipped\n"
            result = subprocess.run(
                ["python3", str(ROOT / "scripts" / "report_scheduled_failure.py")],
                check=False,
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            calls = [json.loads(line) for line in log.read_text().splitlines()]
            listed = next(call for call in calls if call[:2] == ["issue", "list"])
            self.assertNotIn("--search", listed)
            self.assertIn("--state", listed)
            self.assertIn("open", listed)
            self.assertIn("number,title,body,labels,createdAt", listed)
            created = next(call for call in calls if call[:2] == ["issue", "create"])
            self.assertIn("SebTardif", created)
            self.assertIn("nightly-failure", created)
            self.assertIn("ready", created)
            self.assertFalse(any(call[:2] == ["issue", "comment"] for call in calls))


def _job(text: str, job_id: str) -> str:
    marker = f"\n  {job_id}:"
    start = text.index(marker) + 1
    lines = text[start:].splitlines()
    kept = [lines[0]]
    for line in lines[1:]:
        if line.startswith("  ") and not line.startswith("   ") and line.endswith(":"):
            break
        kept.append(line)
    return "\n".join(kept)


def _report():
    import importlib.util

    path = ROOT / "scripts" / "report_scheduled_failure.py"
    spec = importlib.util.spec_from_file_location("report_scheduled_failure", path)
    if spec is None or spec.loader is None:
        raise AssertionError(path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def _open(
    number: int,
    created_on: str,
    first_failed_on: str,
    signature: str,
    run_id: str,
) -> dict:
    module = _report()
    return {
        "number": number,
        "title": "nightly: Security scheduled run failed",
        "body": module.state_comment("security", first_failed_on, signature, run_id),
        "created_on": created_on,
        "labels": ["nightly-failure", "ready"],
    }


def _plan(
    issues: list,
    *,
    today: str,
    run_id: str,
    assignee: str = "",
    results: list | None = None,
) -> list:
    module = _report()
    if results is None:
        results = [("CodeQL", "failure"), ("Dependency Review", "skipped")]
    return module.plan(
        today=today,
        workflow="security",
        prefix="nightly: Security scheduled run failed",
        assignee=assignee,
        run_id=run_id,
        run_url=f"https://github.com/snapif/snapif/actions/runs/{run_id}",
        results=results,
        issues=issues,
    )


def _automerge():
    import importlib.util

    path = ROOT / "scripts" / "dependabot_automerge_ok.py"
    spec = importlib.util.spec_from_file_location("dependabot_automerge_ok", path)
    if spec is None or spec.loader is None:
        raise AssertionError(path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


if __name__ == "__main__":
    unittest.main()
