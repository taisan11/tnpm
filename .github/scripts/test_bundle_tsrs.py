import contextlib
import subprocess
import tarfile
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import bundle_tsrs


class NpmLauncherTests(unittest.TestCase):
    def test_missing_npm_reports_how_to_install_it(self):
        with patch.object(bundle_tsrs.shutil, "which", return_value=None):
            with self.assertRaisesRegex(RuntimeError, "npm was not found on PATH; install Node.js"):
                bundle_tsrs.main()

    def test_resolved_windows_launcher_is_used(self):
        npm = r"C:\Program Files\nodejs\npm.cmd"
        failure = subprocess.CalledProcessError(1, [npm])
        with patch.object(bundle_tsrs.shutil, "which", return_value=npm) as which:
            with patch.object(bundle_tsrs.subprocess, "run", side_effect=failure) as run:
                with self.assertRaises(subprocess.CalledProcessError):
                    bundle_tsrs.main()
        which.assert_called_once_with("npm")
        self.assertEqual(run.call_args.args[0][0], npm)
        self.assertTrue(run.call_args.kwargs["check"])

    def test_successful_install_bundles_native_files(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            native = root / "node_modules" / "@tsrs" / "native"
            native.mkdir(parents=True)
            (native / ("tsrs.exe" if bundle_tsrs.os.name == "nt" else "tsrs")).write_bytes(b"binary")
            (native / "lib.d.ts").write_text("declare const value: string;")
            github_env = root / "github-env"
            with patch.object(bundle_tsrs.shutil, "which", return_value="/bin/npm"):
                with patch.object(bundle_tsrs.tempfile, "TemporaryDirectory") as temporary:
                    temporary.return_value.__enter__.return_value = directory
                    with (
                        patch.object(bundle_tsrs.subprocess, "run"),
                        patch.dict(bundle_tsrs.os.environ, {"GITHUB_ENV": str(github_env)}),
                        contextlib.chdir(root),
                    ):
                        bundle_tsrs.main()
            bundle = root / "target/tsrs-bundle.tar.xz"
            self.assertEqual(github_env.read_text(), f"TNPM_TSRS_BUNDLE={bundle}\n")
            with tarfile.open(bundle, "r:xz") as archive:
                executable = "tsrs.exe" if bundle_tsrs.os.name == "nt" else "tsrs"
                self.assertEqual(sorted(archive.getnames()), sorted([executable, "lib.d.ts"]))
                self.assertEqual(archive.extractfile(executable).read(), b"binary")


if __name__ == "__main__":
    unittest.main()
