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
            executable = "tsrs.exe" if bundle_tsrs.os.name == "nt" else "tsrs"
            alias = executable.replace("tsrs", "tsgo")
            (native / executable).write_bytes(b"binary")
            (native / "lib.d.ts").write_text("declare const value: string;")
            (native / "LICENSE").write_text("upstream license")
            github_env = root / "env"
            with patch.object(bundle_tsrs.shutil, "which", return_value="/bin/npm"):
                with patch.object(bundle_tsrs.tempfile, "TemporaryDirectory") as temporary:
                    temporary.return_value.__enter__.return_value = directory
                    with patch.object(bundle_tsrs.subprocess, "run"):
                        with patch.dict(bundle_tsrs.os.environ, {"GITHUB_ENV": str(github_env)}, clear=True):
                            for duplicate in (True, False):
                                with self.subTest(duplicate=duplicate):
                                    (native / alias).write_bytes(b"binary" if duplicate else b"other!")
                                    bundle = root / f"{duplicate}.tar.zst"
                                    bundle_tsrs.main(bundle)
                                    with tarfile.open(bundle, "r:zst") as archive:
                                        names = {executable, "lib.d.ts", "LICENSE"}
                                        if not duplicate:
                                            names.add(alias)
                                        self.assertEqual(set(archive.getnames()), names)
                                        self.assertEqual(archive.extractfile(executable).read(), b"binary")
                                    self.assertEqual(github_env.read_text(), f"TNPM_TSRS_BUNDLE={bundle.resolve()}\n")
                                    github_env.unlink()


if __name__ == "__main__":
    unittest.main()
