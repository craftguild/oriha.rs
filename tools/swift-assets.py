"""Inspect this SDK's existing Swift release assets before allocating a build."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import zipfile


def asset_names(tag):
    if not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        raise ValueError("A stable release tag is required")
    archive = f"OrihaNativeBridge-{tag[1:]}-macos.zip"
    return archive, archive + ".sha256"


def needs_build(names, tag):
    required = set(asset_names(tag))
    present = required.intersection(names)
    if present and present != required:
        raise ValueError("Swift release assets are incomplete; preserve them and inspect manually")
    return not present


def verify_existing(archive, checksum, tag, commit):
    digest = hashlib.sha256(archive).hexdigest()
    if checksum.split()[0] != digest:
        raise ValueError("Existing Swift archive checksum differs")
    prefix = f"OrihaNativeBridge-{tag[1:]}"
    with zipfile.ZipFile(io.BytesIO(archive)) as package:
        manifest = json.loads(package.read(f"{prefix}/manifest.json"))
        expected = {"version": tag[1:], "tag": tag, "gitSha": commit, "platform": "macos"}
        if any(manifest.get(key) != value for key, value in expected.items()):
            raise ValueError("Existing Swift archive source does not match the release tag")
        native = package.read(
            f"{prefix}/OrihaNativeBridge.xcframework/macos-arm64_x86_64/liboriha_native_bridge.a"
        )
        if hashlib.sha256(native).hexdigest() != manifest.get("nativeArchiveSha256"):
            raise ValueError("Existing universal native archive hash differs")
        package.getinfo(f"{prefix}/generated/oriha_native_bridge.swift")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--tag", required=True)
    args = parser.parse_args()
    archive_name, checksum_name = asset_names(args.tag)
    commit = subprocess.check_output(
        ["git", "rev-parse", f"{args.tag}^{{commit}}"], text=True
    ).strip()
    releases = json.loads(subprocess.check_output(
        ["gh", "api", f"repos/{args.repo}/releases", "--paginate", "--slurp"], text=True
    ))
    release = next((r for page in releases for r in page if r["tag_name"] == args.tag), None)
    names = {asset["name"] for asset in release["assets"]} if release else set()
    build = needs_build(names, args.tag)
    if not build:
        with tempfile.TemporaryDirectory(prefix="oriha-swift-assets-") as temporary:
            subprocess.run([
                "gh", "release", "download", args.tag, "--repo", args.repo,
                "--dir", temporary, "--pattern", archive_name, "--pattern", checksum_name,
            ], check=True)
            verify_existing(
                (Path(temporary) / archive_name).read_bytes(),
                (Path(temporary) / checksum_name).read_text(), args.tag, commit,
            )
        print("Existing Swift assets match the release; no build or upload is needed.")
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write(f"build={str(build).lower()}\n")
    print(f"build={str(build).lower()}")


if __name__ == "__main__":
    main()
