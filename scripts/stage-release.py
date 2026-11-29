"""Stage only already verified v1.0.0 CI outputs; never publish."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import zipfile

ROOT = Path("staging")
OUT = Path("release-stage")
VERSION = "1.0.0"


def unique(directory, name):
    matches = [p for p in directory.rglob(name) if p.is_file() and not p.is_symlink()]
    if len(matches) != 1:
        raise RuntimeError(f"Expected one {name} in {directory}, got {len(matches)}")
    return matches[0]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def original_hashes(directory):
    values = {}
    for line in unique(directory, "SHA256SUMS.txt").read_text(encoding="utf-8-sig").splitlines():
        match = re.fullmatch(r"([0-9a-fA-F]{64})\s+\*?(.+)", line)
        if not match:
            raise RuntimeError(f"Invalid checksum in {directory}")
        name = match[2].replace("\\", "/").split("/")[-1]
        if name in values:
            raise RuntimeError(f"Duplicate checksum name: {name}")
        values[name] = match[1].lower()
    return values


def stage(platform, original, target, checksums):
    source = unique(ROOT / platform, original)
    if digest(source) != checksums.get(original):
        raise RuntimeError(f"Original checksum mismatch: {source}")
    if source.suffix.lower() in (".zip", ".apk"):
        with zipfile.ZipFile(source) as archive:
            if archive.testzip() is not None:
                raise RuntimeError(f"Invalid archive: {source}")
    dest = OUT / target
    if dest.exists():
        raise RuntimeError(f"Duplicate release output: {dest}")
    shutil.copy2(source, dest)


def main():
    OUT.mkdir(exist_ok=False)
    win = original_hashes(ROOT / "windows")
    android = original_hashes(ROOT / "android")
    ios = original_hashes(ROOT / "ios")
    stage("windows", "hatori_ai.exe", f"Hatoriel-{VERSION}-Windows.exe", win)
    for filename in (f"Hatoriel-{VERSION}-Setup.exe", f"Hatoriel-{VERSION}-Portable.zip"):
        stage("windows", filename, filename, win)
    stage("android", "app-debug.apk", f"Hatoriel-{VERSION}-Android-ARM64-Debug.apk", android)
    # Also verify the separately uploaded native library; the Android build
    # already compares it against the copy embedded in the APK.
    lib = unique(ROOT / "android", "libhatoriel_android.so")
    if digest(lib) != android.get(lib.name):
        raise RuntimeError("Android JNI checksum mismatch")
    for filename in (
        "Hatoriel-iOS-Simulator.zip", "Hatoriel-iOS-Unsigned.zip",
        "HatorielCore.xcframework.zip", "HatorielLocal.xcframework.zip",
    ):
        stage("ios", filename, filename.replace(".zip", f"-{VERSION}.zip"), ios)
    shutil.copy2(unique(ROOT / "ios", "llama-LICENSE.txt"), OUT / "llama-LICENSE.txt")
    for filename in ("README.md", "USER_GUIDE_UA.md", "CHANGELOG.md",
                     "RELEASE_100.md", "RELEASE_GATES.md", "SECURITY_REVIEW_096.md"):
        shutil.copy2(filename, OUT / filename)
    provenance = {"version": VERSION, "commit": os.environ["CANDIDATE_SHA"], "runs": {}}
    for platform in ("windows", "android", "ios"):
        run = json.loads((ROOT / "provenance" / f"{platform}.json").read_text())
        provenance["runs"][platform] = {key: run[key] for key in ("id", "head_sha", "html_url", "conclusion")}
    (OUT / "BUILD_PROVENANCE.json").write_text(json.dumps(provenance, indent=2) + "\n", encoding="utf-8")
    entries = [f"{digest(p)}  {p.name}" for p in sorted(OUT.iterdir()) if p.is_file()]
    (OUT / "SHA256SUMS.txt").write_text("\n".join(entries) + "\n", encoding="ascii")
    print(f"Staged {len(entries)} verified release files and SHA256SUMS.txt")


if __name__ == "__main__":
    main()
