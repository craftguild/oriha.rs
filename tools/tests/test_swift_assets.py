import hashlib
import importlib.util
import io
import json
from pathlib import Path
import unittest
import zipfile

spec = importlib.util.spec_from_file_location("swift_assets", Path(__file__).parents[1] / "swift-assets.py")
assets = importlib.util.module_from_spec(spec)
spec.loader.exec_module(assets)


class SwiftAssetsTests(unittest.TestCase):
    def archive(self, commit):
        stream = io.BytesIO()
        native = b"compiled native archive"
        prefix = "OrihaNativeBridge-0.4.0"
        with zipfile.ZipFile(stream, "w") as package:
            package.writestr(f"{prefix}/manifest.json", json.dumps({
                "version": "0.4.0", "tag": "v0.4.0", "gitSha": commit, "platform": "macos",
                "nativeArchiveSha256": hashlib.sha256(native).hexdigest(),
            }))
            package.writestr(f"{prefix}/OrihaNativeBridge.xcframework/macos-arm64_x86_64/liboriha_native_bridge.a", native)
            package.writestr(f"{prefix}/generated/oriha_native_bridge.swift", "generated binding")
        return stream.getvalue()

    def test_missing_assets_require_a_build(self):
        self.assertTrue(assets.needs_build({"cli"}, "v0.4.0"))

    def test_partial_assets_stop_instead_of_overwriting(self):
        with self.assertRaisesRegex(ValueError, "incomplete"):
            assets.needs_build({assets.asset_names("v0.4.0")[0]}, "v0.4.0")

    def test_matching_assets_are_reused(self):
        self.assertFalse(assets.needs_build(set(assets.asset_names("v0.4.0")), "v0.4.0"))
        archive = self.archive("a" * 40)
        assets.verify_existing(archive, hashlib.sha256(archive).hexdigest(), "v0.4.0", "a" * 40)

    def test_wrong_checksum_or_source_stops(self):
        archive = self.archive("a" * 40)
        with self.assertRaisesRegex(ValueError, "checksum"):
            assets.verify_existing(archive, "0" * 64, "v0.4.0", "a" * 40)
        with self.assertRaisesRegex(ValueError, "source"):
            assets.verify_existing(archive, hashlib.sha256(archive).hexdigest(), "v0.4.0", "b" * 40)
