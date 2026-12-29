"""Compare the Cargo reports, package archives and the actual compiler messages.

Run inside the private build environment, in /source/window. The counts and
two unbuilt declarations describe this lock and toolchain only. Keep the
reports here. Paths in compiler messages can identify the build environment.
"""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

OUT = Path("/out")
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
PROFILES = {
    "x86_64-unknown-linux-gnu": (376, 353, 351, {"x11", "multi_threaded"}),
    "wasm32-unknown-unknown": (358, 337, 335, {"web", "webgl"}),
}
UNBUILT = {"rustc_version@0.4.1", "semver@1.0.28"}
LOCAL = {"path+file:///source#rustcity@0.1.0": "/source/Cargo.toml",
         "path+file:///source/window#rustcity-window@0.1.0": "/source/window/Cargo.toml"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def registry_name(identity):
    prefix = REGISTRY + "#"
    require(identity.startswith(prefix), "Unexpected source: " + identity)
    return identity[len(prefix):]


def tree_packages(text):
    keys = set()
    for line in text.splitlines():
        item = line.removesuffix(" (*)").removesuffix(" (proc-macro)")
        if item in {"rustcity v0.1.0 (/source)", "rustcity-window v0.1.0 (/source/window)"}:
            continue
        match = re.fullmatch(r"([\w-]+) v([\w.+-]+)", item)
        require(match, "Unexpected tree record: " + item)
        keys.add("@".join(match.groups()))
    return keys


def compare(target, messages, metadata, tree, lock):
    sizes = PROFILES[target]
    require(messages[-1] == {"reason": "build-finished", "success": True}, "Incomplete build")
    products = [m for m in messages if m["reason"] == "compiler-artifact"]
    paths = {r["package_id"]: r["manifest_path"] for r in products}
    metadata_paths = {p["id"]: p["manifest_path"] for p in metadata["packages"]}
    require(paths.items() <= metadata_paths.items(), "Compiler read different sources")
    require(LOCAL.items() <= paths.items(), "Local crates differ")
    require(any(m.get("executable") and m["target"]["name"] == "rustcity-window"
                for m in products), "No game produced")
    emitted = {registry_name(i) for i in paths if i not in LOCAL}
    resolved = {registry_name(i) for i in metadata_paths if i not in LOCAL}
    wanted = tree_packages(tree)
    require(emitted < wanted < resolved, "Unexpected package sets")
    require(wanted - emitted == UNBUILT, "Unexpected absent artifacts")
    require((len(resolved), len(wanted), len(emitted)) == sizes[:3], "Recheck package counts")
    selected = {item.split("@")[0] for item in wanted}
    require(not selected.intersection({"bevy_remote", "bevy_dev_tools", "bevy_audio",
                                       "bevy_brp_extras", "bevy_brp_mcp"}), "Inspect features")
    internal = [set(m["features"]) for m in products if m["target"]["name"] == "bevy_internal"]
    relevant = {"x11", "multi_threaded", "web", "webgl"}
    require(len(internal) == 1 and internal[0] & relevant == sizes[3], "Wrong platform features")
    checked = {}
    for row in lock["package"]:
        if "source" in row:
            require(row["source"] == REGISTRY, "Unknown source in lock")
            key = row["name"] + "@" + row["version"]
            require(key not in checked, "Duplicate registry package")
            checked[key] = row["checksum"]
    require(len(checked) == 522 and resolved <= checked.keys(), "Lock differs")
    return resolved, wanted, emitted, checked


def verify_archives(resolved, checked, metadata):
    manifest = {registry_name(p["id"]): Path(p["manifest_path"])
                for p in metadata["packages"] if p["source"]}
    for key in sorted(resolved):
        require(re.fullmatch(r"[\w-]+@[\w.+-]+", key), "Invalid package name")
        name = key.replace("@", "-")
        folder = manifest[key].parent
        parent = folder.parent
        require(parent.parent == Path("/cache/registry/src") and folder.name == name,
                "Unexpected registry path")
        archive = Path("/cache/registry/cache") / parent.name / (name + ".crate")
        with archive.open("rb") as stream:
            require(hashlib.file_digest(stream, "sha256").hexdigest() == checked[key],
                    "Archive mismatch " + name)
    issuer = tomllib.loads(manifest["derive_more-impl@2.1.1"].read_text())
    require(issuer["package"]["build"] is False and
            "rustc_version" in issuer["build-dependencies"], "Check the build-only declarations")


def main(target):
    reports = [json.loads(line) for line in (OUT / "compile.jsonl").read_text().splitlines()]
    md = json.loads(subprocess.check_output([
        "cargo", "metadata", "--frozen", "--filter-platform", target,
        "--features", "local-scenes", "--format-version", "1"]))
    tree = subprocess.check_output([
        "cargo", "tree", "--frozen", "--target", target, "--prefix", "none",
        "--features", "local-scenes", "--edges", "normal,build", "--format", "{p}"], text=True)
    lock = tomllib.loads(Path("Cargo.lock").read_text())
    resolved, wanted, emitted, checked = compare(target, reports, md, tree, lock)
    verify_archives(resolved, checked, md)
    summary = {"platform": target, "metadata": sorted(resolved), "tree": sorted(wanted),
               "compiler": sorted(emitted), "tree_only": sorted(wanted - emitted),
               "metadata_only": sorted(resolved - wanted), "lock_only": sorted(checked.keys() - resolved)}
    (OUT / "packages.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(target, "registry packages", len(resolved), "metadata and archive bytes,",
          len(wanted), "declared through tree,", len(emitted), "with compiler artifacts")


if __name__ == "__main__":
    main(sys.argv[1])
