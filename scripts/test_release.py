"""Release metadata, distribution contents, and tamper detection regressions."""

from pathlib import Path
import plistlib
import tempfile
import unittest

import release


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        (self.root / "Cargo.toml").write_text(
            '[workspace]\nmembers = ["src/domain"]\n'
            '[workspace.package]\nversion = "1.2.3"\n'
            '[package]\nname = "vjay"\nversion.workspace = true\n',
            encoding="utf-8",
        )
        member = self.root / "src/domain"
        member.mkdir(parents=True)
        (member / "Cargo.toml").write_text(
            '[package]\nname = "vjay-domain"\nversion.workspace = true\n', encoding="utf-8"
        )
        (self.root / "Cargo.lock").write_text(
            '[[package]]\nname = "vjay"\nversion = "1.2.3"\n'
            '[[package]]\nname = "vjay-domain"\nversion = "1.2.3"\n', encoding="utf-8"
        )
        (self.root / "native/macos").mkdir(parents=True)
        self.plist = self.root / "native/macos/Info.plist"
        self.plist.write_bytes(plistlib.dumps({
            "CFBundleShortVersionString": "1.2.3", "CFBundleVersion": "1.2.3",
        }))

    def test_tag_must_match_stable_workspace_version(self):
        self.assertEqual(release.check_version(self.root, "v1.2.3"), "1.2.3")
        for tag in ("1.2.3", "v1.2.4", "v1.2.3-rc.1", "v01.2.3", "v1.2.3\n"):
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                release.check_version(self.root, tag)

    def test_lockfile_and_bundle_must_match(self):
        lock = self.root / "Cargo.lock"
        original = lock.read_text(encoding="utf-8")
        lock.write_text(original.replace('"1.2.3"', '"1.2.2"'), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "Cargo.lock"):
            release.check_version(self.root)
        lock.write_text(original, encoding="utf-8")
        bundle = plistlib.loads(self.plist.read_bytes())
        bundle["CFBundleVersion"] = "1.2.2"
        self.plist.write_bytes(plistlib.dumps(bundle))
        with self.assertRaisesRegex(ValueError, "CFBundleVersion"):
            release.check_version(self.root)

    def test_all_platforms_required_and_checksums_verified(self):
        output = self.root / "assets"
        output.mkdir()
        with self.assertRaisesRegex(ValueError, "Release assets differ"):
            release.checksums(self.root, "v1.2.3", output)
        for target in release.TARGETS:
            archive = output / f"{release.asset_name('v1.2.3', target)}.zip"
            archive.write_bytes(b"release fixture")
            archive.with_suffix(".zip.sha256").write_text(
                f"{release.sha256(archive)}  {archive.name}\n", encoding="utf-8"
            )
        release.checksums(self.root, "v1.2.3", output)
        self.assertEqual(len((output / "SHA256SUMS").read_text().splitlines()), 3)
        archive.write_bytes(b"tampered")
        with self.assertRaisesRegex(ValueError, "Checksum mismatch"):
            release.checksums(self.root, "v1.2.3", output)

    def test_distribution_includes_licenses_samples_and_dependencies(self):
        for name in ("LICENSE", "README.md", "requirements-web.txt"):
            (self.root / name).write_text(name, encoding="utf-8")
        for name in ("docs", "sample"):
            (self.root / name).mkdir()
            (self.root / name / "example.txt").write_text("example", encoding="utf-8")
        (self.root / "docs/THIRD_PARTY.md").write_text("Notices", encoding="utf-8")
        destination = self.root / "package"
        destination.mkdir()
        release.copy_documents(self.root, destination)
        self.assertTrue((destination / "LICENSE").is_file())
        self.assertTrue((destination / "docs/THIRD_PARTY.md").is_file())
        self.assertTrue((destination / "sample/example.txt").is_file())
        self.assertTrue((destination / "requirements-web.txt").is_file())

    def test_nested_dependency_notices_are_retained(self):
        source = self.root / "dependency"
        nested = source / "sdk"
        nested.mkdir(parents=True)
        (source / "LICENSE").write_text("binding license", encoding="utf-8")
        (nested / "LICENSE.md").write_text("SDK license", encoding="utf-8")
        (nested / "library.rs").write_text("source", encoding="utf-8")
        metadata = {
            "resolve": {"nodes": [{"id": "dependency"}]},
            "packages": [{
                "id": "dependency", "name": "dependency", "version": "1.0.0",
                "source": "registry+fixture", "license": "MIT",
                "manifest_path": str(source / "Cargo.toml"),
            }],
        }
        output = self.root / "licenses"
        release.copy_dependency_licenses(metadata, output)
        self.assertEqual((output / "dependency-1.0.0/sdk/LICENSE.md").read_text(), "SDK license")
        self.assertTrue((output / "dependency-1.0.0/LICENSE").is_file())
        self.assertFalse((output / "dependency-1.0.0/sdk/library.rs").exists())
        self.assertIn('"MIT"', (output / "dependencies.json").read_text())


if __name__ == "__main__":
    unittest.main()
