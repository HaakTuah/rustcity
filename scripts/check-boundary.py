# Last line: yes
# Done: Reject manifest, lock and resolved graph edges outside the simulation boundary.
"""Check the three Cargo graphs offline in a disposable environment.

The two controls are dependency-free apart from the game itself. A local
graphical client may use Bevy directly. Never link it into the game.
"""
from pathlib import Path
from tempfile import TemporaryDirectory
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib

TARGETS = ("x86_64-unknown-linux-gnu", "wasm32-unknown-unknown")
PACKAGES = {
    ".": ("rustcity", frozenset()),
    "play": ("rustcity-live", frozenset(["rustcity"])),
    "window": ("rustcity-window", frozenset(["rustcity", "bevy", "wasm-bindgen", "web-sys"])),
}
NO_REMOTE = {"bevy_remote", "bevy_brp_extras", "bevy_brp_mcp", "bevy_dev_tools"}
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
CODE_KINDS = {"bin", "lib", "rlib", "cdylib", "example", "test", "bench", "custom-build"}


class Boundary(Exception):
    """The inspected graph failed the project's declared contract."""


def require(value, reason):
    if not value:
        raise Boundary(reason)


def cargo(folder, *args, success=True):
    r = subprocess.run(["cargo", *args], cwd=folder, stdout=subprocess.PIPE,
                       stderr=subprocess.PIPE, text=True, timeout=120, check=False)
    if (r.returncode == 0) != success:
        raise Boundary(f"Cargo at {folder.name}: {r.stderr[-500:] or 'unexpected success'}")
    return r.stdout if success else r.stderr


def package(folder):
    data = json.loads(cargo(folder, "metadata", "--no-deps", "--format-version", "1",
                            "--locked", "--offline"))
    path = (folder / "Cargo.toml").resolve()
    rows = [p for p in data["packages"] if Path(p["manifest_path"]).resolve() == path]
    require(len(rows) == 1, f"Expected one manifest at {path}")
    return rows[0]


def locked_packages(folder):
    data = tomllib.loads((folder / "Cargo.lock").read_text())
    rows = data["package"]
    locked = {(p["name"], p["version"], p.get("source")) for p in rows}
    require(len(locked) == len(rows), f"Duplicate package identity in {folder}/Cargo.lock")
    return locked


def dependency(folder, item, locked, reason):
    if item["name"] == "rustcity":
        source = item.get("path")
        require(source and item.get("source") is None and
                Path(source).resolve() == folder.parent.resolve(), reason)
    else:
        version = item["req"].removeprefix("=")
        require(item.get("source") == REGISTRY and not item.get("path")
                and re.fullmatch(r"=[0-9]+\.[0-9]+\.[0-9]+", item["req"])
                and (item["name"], version, REGISTRY) in locked, reason)


def declarations(folder, name, allowed):
    p = package(folder)
    locked = locked_packages(folder)
    require(p["name"] == name, f"Check package identity of {folder}")
    require(p["publish"] == [], f"Keep publish=false for {name}")
    require((name, p["version"], None) in locked, f"Lock must include local {name}")
    require({d["name"] for d in p["dependencies"]} >= set(allowed), f"Missing dependency of {name}")
    for d in p["dependencies"]:
        target = d["target"] or "all"
        kind = d["kind"] or "normal"
        alias = d["rename"] or d["name"]
        reason = (f"{name} -> {d['name']} as {alias}, {kind}/{target}. "
                  f"Remove the client dependency from the simulation or review the contract.")
        require(d["name"] in allowed, reason)
        dependency(folder, d, locked, reason)
    if name == "rustcity":
        require(not p["features"], "Review any new conditional simulation code")
    targets = {}
    for t in p["targets"]:
        require(set(t["kind"]) <= CODE_KINDS, f"Review Cargo target {t['name']}")
        require("custom-build" not in t["kind"], f"Review build script for {name}")
        src = Path(t["src_path"]).resolve()
        require(src.is_relative_to(folder.resolve()), f"Code outside {name}: {src}")
        key = f"{','.join(t['kind'])}/{t['name']}"
        targets[key] = dict(path=str(src.relative_to(folder.resolve())), types=t["crate_types"])
    return targets


def identities(folder, name, target, locked):
    data = json.loads(cargo(folder, "metadata", "--locked", "--offline", "--format-version", "1",
                            "--all-features", "--filter-platform", target))
    local = {name: folder, "rustcity": folder if name == "rustcity" else folder.parent}
    found = {}
    for row in data["packages"]:
        key, source = row["name"], row["source"]
        require((key, row["version"], source) in locked,
                f"{name} resolved {key} outside its lock on {target}")
        if key in local:
            path = Path(row["manifest_path"]).resolve()
            require(key not in found and source is None and
                    path == (local[key] / "Cargo.toml").resolve(),
                    f"{name} expects only the local {key} in {local[key]} on {target}")
            found[key] = row["id"]
        else:
            require(source == REGISTRY, f"Unexpected source for {key} in {name} on {target}")
    resolved = data["resolve"]
    require(found.keys() == local.keys() and resolved["root"] == found[name],
            f"{name} or its game is missing from {target}")
    root = next(n for n in resolved["nodes"] if n["id"] == found[name])
    if name != "rustcity":
        require(found["rustcity"] in root["dependencies"],
                f"{name} must resolve the local game directly on {target}")


def check_names(names, name, allowed, *, lock=False):
    # bevy_internal lists optional bevy_dev_tools even when Cargo never activates it.
    # Report that lock entry. Reject it in every target graph. No BRP rows even in locks.
    blocked = NO_REMOTE - {"bevy_dev_tools"} if lock else NO_REMOTE
    unsafe = set(names) & blocked
    require(not unsafe, f"{name} includes remote or diagnostic code {unsafe}")
    if name != "rustcity-window":
        require(set(names) == set(allowed) | {name}, f"{name} links outside the simulation graph")
        return
    require({"bevy", "bevy_render", "bevy_pbr", "bevy_gltf", "bevy_ui", "bevy_picking",
             "rustcity"} <= set(names), "Missing client rendering/picking or simulation")
    require("rustcity-live" not in names, "Remove archived browser client from the game")


def graph(folder, name, target, allowed, edges, extra=()):
    args = ["tree", "--locked", "--offline", "--prefix", "none", "--format", "{p}|{f}",
            "--target", target, "--edges", edges]
    rows = cargo(folder, *args, *extra).splitlines()
    require(rows, f"No dependency evidence from {name} for {target}")
    names = set()
    for row in rows:
        label, features = row.split("|", 1)
        pkg = label.split(" ", 1)[0]
        names.add(pkg)
        if pkg == "rustcity":
            features = features.replace(" (*)", "").strip()
            require(not features, f"{name} unifies forbidden simulation features {features}")
        if pkg == "bevy":
            selected = set(features.split(","))
            require(not selected & {"bevy_remote", "bevy_dev_tools", "bevy_audio", "default"},
                    f"Unreviewed client features for {target}")
    check_names(names, name, allowed)
    return {"target": target, "edges": edges, "flags": extra, "names": len(names)}


def inventory(base, controls):
    discovered = set()
    for f in base.rglob("Cargo.toml"):
        relative = f.relative_to(base)
        if relative.parts[0] not in (".git", "core") and not {"target", "node_modules"}.intersection(relative.parts):
            discovered.add(relative.parent.as_posix())
    require(discovered == set(PACKAGES), f"Review missing or unclassified manifests: {discovered ^ set(PACKAGES)}")
    result = {}
    for relative, (name, allowed) in PACKAGES.items():
        root = base / relative
        targets = declarations(root, name, allowed)
        locked = locked_packages(root)
        names = {p[0] for p in locked}
        for key, _, source in locked:
            expected = None if key in (name, "rustcity") else REGISTRY
            require(source == expected, f"Unexpected lock source for {key} in {root}")
        check_names(names, name, allowed, lock=True)
        dormant = sorted(NO_REMOTE & names)
        if controls and relative == "window":
            print("LIMIT window declarations and lock only. Run scripts/test-window.sh for both target graphs.")
            result[relative] = {"package": name, "targets": targets, "graphs": [], "lock_rows": len(locked)}
            continue
        graphs = []
        for target in TARGETS:
            identities(root, name, target, locked)
            for kinds in ("normal,build", "normal,build,dev"):
                graphs.append(graph(root, name, target, allowed, kinds))
            graphs.append(graph(root, name, target, allowed, "normal,build,dev", ("--all-features",)))
        result[relative] = {"package": name, "targets": targets, "graphs": graphs,
                            "lock_rows": len(locked), "optional_lock_only": dormant}
        if dormant:
            print(f"NOTE {name} lock only {dormant} absent from all selected target graphs")
        print(f"PASS {relative} {name} {len(targets)} Cargo targets x {len(TARGETS)} platforms, "
              f"{len(graphs)} graph checks, {len(locked)} lock entries")
        for key, t in targets.items():
            print(f"  {key} [{','.join(t['types'])}] {t['path']}")
    return result


def reject_mismatches(folder):
    locked = locked_packages(folder / "window")
    good = dict(name="rustcity", source=None, path=str(folder))
    library = next(d for d in package(folder / "window")["dependencies"] if d["name"] == "bevy")
    dependency(folder / "window", good, locked, "local control")
    dependency(folder / "window", library, locked, "registry control")
    for bad in [dict(name="rustcity"), dict(good, source=REGISTRY),
                dict(good, path=str(folder / "play")), dict(library, req="=0.0"),
                dict(library, req="=0.0.9999")]:
        try:
            dependency(folder / "window", bad, locked, "identity mismatch")
        except Boundary:
            continue
        raise Boundary(f"Invalid dependency identity passed: {bad}")
    print("PASS refused missing or wrong game identity and partial or unlocked registry versions")


def negative(folder, name):
    """Prove an acyclic manifest edge compiles yet fails policy. Cargo catches undeclared imports."""
    with TemporaryDirectory(prefix="rustcity-check-") as td:
        root = Path(td)
        probe = root / "rules"
        shutil.copytree(folder / "src", probe / "src")
        shutil.copytree(folder / "fixtures", probe / "fixtures")
        shutil.copyfile(folder / "Cargo.toml", probe / "Cargo.toml")
        shutil.copyfile(folder / "Cargo.lock", probe / "Cargo.lock")
        lib = probe / "src" / "lib.rs"
        clean = lib.read_text()
        cargo(probe, "check", "--offline", "--locked", "--lib")
        lib.write_text(clean + "\nuse bevy::prelude::Camera3d;\n")
        failed = cargo(probe, "check", "--offline", "--locked", "--lib", success=False)
        require("bevy" in failed and ("E0432" in failed or "E0433" in failed),
                f"Undeclared edge failed for a different reason. {failed[-300:]}")
        print("PASS cargo refused the undeclared simulation -> Bevy import")
        bad = root / "drawing"
        (bad / "src").mkdir(parents=True)
        (bad / "Cargo.toml").write_text('[package]\nname="forbidden-scene"\nversion="0.1.0"\nedition="2021"\n')
        (bad / "src/lib.rs").write_text("pub struct Screen;\n")
        for section in ["dependencies", "build-dependencies", "dev-dependencies",
                        "target.'cfg(target_arch=\"wasm32\")'.dependencies"]:
            optional = ", optional=true" if section.startswith("target.") else ""
            edge = (f'\n[{section}]\npaint = {{ package="forbidden-scene", '
                    f'path="../drawing"{optional} }}\n')
            (probe / "Cargo.toml").write_text((folder / "Cargo.toml").read_text() + edge)
            lib.write_text(clean + ("\npub use paint::Screen;\n" if section == "dependencies" else ""))
            cargo(probe, "generate-lockfile", "--offline")
            cargo(probe, "check", "--lib", "--offline", "--locked")
            try:
                declarations(probe, name, ())
            except Boundary as e:
                require("forbidden-scene as paint" in str(e), f"Unrelated rejection: {e}")
                print(f"PASS Cargo accepted, project refused {section}: {e}")
            else:
                raise Boundary(f"Deliberate {section} presentation dependency escaped review")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("root", type=Path, nargs="?", default=Path(__file__).resolve().parent.parent)
    parser.add_argument("--report", type=Path)
    parser.add_argument("--negative", action="store_true")
    parser.add_argument("--controls", action="store_true",
                        help="On the controls toolchain inspect the window manifest and lock without resolving its graph")
    args = parser.parse_args()
    project = args.root.resolve(strict=True)
    require(os.environ.get("CARGO_NET_OFFLINE") == "true", "Use CARGO_NET_OFFLINE=true")
    result = inventory(project, args.controls)
    if args.negative:
        reject_mismatches(project)
        negative(project, "rustcity")
    if args.report:
        with args.report.open("x") as out:
            out.write(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    try:
        main()
    except FileExistsError as error:
        sys.exit(f"FAIL boundary: {error}. Mend: Choose a new report path.")
    except (Boundary, OSError, ValueError, KeyError, subprocess.TimeoutExpired) as error:
        sys.exit(f"FAIL scripts/check-boundary.py: {error}\n"
                 "Mend: Check the named Cargo manifest and lock against the local game path and exact "
                 "registry versions. Restore the reviewed offline cache and rerun the same check.")
