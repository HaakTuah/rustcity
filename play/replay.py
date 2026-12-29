"""Turn a RustCity week into a direct, offline native Rust invocation."""
import argparse
import json
from pathlib import Path
import subprocess
import sys


def number(value, maximum):
    if type(value) is not int or not 0 <= value <= maximum:
        raise ValueError("Out-of-range number in this week.")
    return value


def order(pair, size):
    if not isinstance(pair, list) or len(pair) != 2:
        raise ValueError("Invalid action.")
    op = number(pair[0], 8)
    arg = number(pair[1], 84 if op == 1 else 1)
    if (op == 0 or (op == 1 and not arg) or (op in (2, 3, 8) and arg)
            or (op == 2 and size != 1)):
        raise ValueError("Invalid action number.")
    return f"{op}.{arg}"


def commands(data):
    if not isinstance(data, dict) or number(data["version"], 1) != 1:
        raise ValueError("Unknown week version.")
    args = [
        ("island", "valley")[number(data["town"], 1)],
        str(number(data["seed"], 4294967295)),
        str(number(data["home"], 249)),
    ]
    history = data["turns"]
    if not isinstance(history, list) or len(history) > 1600:
        raise ValueError("Invalid order list.")
    for group in history:
        if not isinstance(group, list) or not 1 <= len(group) <= 3:
            raise ValueError("Invalid turn.")
        args.extend(order(pair, len(group)) for pair in group)
    return args


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("week", type=Path)
    parser.add_argument("--view", type=int)
    parser.add_argument("--json", action="store_true", help="print a complete UI snapshot")
    parser.add_argument("--world", action="store_true", help="print the canonical save bytes")
    opts = parser.parse_args()
    try:
        with opts.week.open("rb") as source:
            data = source.read(100001)
        if len(data) > 100000:
            raise ValueError("Week file too large.")
        args = commands(json.loads(data))
        if opts.view is not None:
            args.extend(["--view", str(number(opts.view, 249))])
        if opts.json:
            args.append("--json")
        if opts.world:
            args.append("--world")
    except (ValueError, KeyError, OSError, RecursionError) as error:
        parser.error(f"Invalid RustCity week. {error}")
    manifest = Path(__file__).resolve().parent / "Cargo.toml"
    return subprocess.call(["cargo", "run", "--release", "--locked", "--offline",
                            "--manifest-path", str(manifest), "--", *args])


if __name__ == "__main__":
    sys.exit(main())
