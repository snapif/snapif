#!/usr/bin/env python3
"""cargo-dist's Windows zip still extracts when unzip is not installed."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

from bash_path import bash_path, share_with_bash

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "install-dist.sh"


def _interpreter_path(path: Path) -> str:
    text = str(path.resolve())
    if os.name == "nt":
        return text.replace("\\", "/")
    return text


def _tool_path(*names: str) -> str:
    bindir = Path(tempfile.mkdtemp(prefix="snapif-dist-path-"))
    bash = shutil.which("bash")
    if not bash:
        raise RuntimeError("bash is missing")
    os.symlink(bash, bindir / "bash")
    for name in names:
        if name == "python3":
            os.symlink(sys.executable, bindir / name)
            continue
        if name == "python":
            os.symlink(sys.executable, bindir / name)
            continue
        found = shutil.which(name)
        if not found:
            raise RuntimeError(f"{name} is missing")
        os.symlink(found, bindir / name)
    return str(bindir)


class InstallDistExtractTests(unittest.TestCase):
    def _extract(self, path: str) -> None:
        with tempfile.TemporaryDirectory(prefix="snapif-dist-zip-") as tmp:
            root = Path(tmp)
            archive = root / "cargo-dist.zip"
            with zipfile.ZipFile(archive, "w") as zf:
                zf.writestr("dist.exe", b"dist-bytes")
            dest = root / "out"
            dest.mkdir()
            env = share_with_bash({**os.environ, "PATH": path}, "PATH")
            # bash opens the script. The python on PATH is this
            # interpreter, so the zip and the output directory stay
            # paths that interpreter can open. WSL bash_path() would
            # hand it /mnt/<drive>/..., which Windows CPython cannot.
            result = subprocess.run(
                [
                    "bash",
                    bash_path(SCRIPT),
                    "--extract-zip",
                    _interpreter_path(archive),
                    _interpreter_path(dest),
                ],
                check=False,
                capture_output=True,
                text=True,
                env=env,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            extracted = dest / "dist.exe"
            self.assertEqual(extracted.read_bytes(), b"dist-bytes")

    def test_zip_extracts_with_python3_when_unzip_is_missing(self) -> None:
        self._extract(_tool_path("python3"))

    def test_zip_extracts_with_python_when_python3_is_missing(self) -> None:
        self._extract(_tool_path("python"))


if __name__ == "__main__":
    unittest.main()
