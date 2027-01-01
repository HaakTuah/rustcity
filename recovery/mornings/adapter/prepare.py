"""Build game inputs privately from an external FlightKit. Never alter the kit."""
from argparse import ArgumentParser
from pathlib import Path

import overlay
import street_roles
from tools import landscape


def build(kit, folder):
    folder.mkdir(mode=0o700, exist_ok=False)
    landscape.credits(kit, folder)
    for town in overlay.WORLDS:
        catalog = overlay.read_catalog(kit / "simulation" / (town + ".json"), town)
        choices = overlay.make_overlay(catalog)
        roles, streets, _ = street_roles.prepare(kit, catalog, choices, generated=True)
        plan = overlay.encode(catalog, town, roles)
        land = landscape.encode(kit, catalog, streets)
        for suffix, data in [(".plan", plan), (".streets", streets),
                             (".land", land), (".tsv", roles)]:
            with (folder / (town + suffix)).open("xb") as out:
                out.write(data.encode("utf8" if suffix == ".land" else "ascii"))
        print(town, len(catalog), "buildings")


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("kit", type=Path)
    cli.add_argument("new_folder", type=Path)
    args = cli.parse_args()
    build(args.kit, args.new_folder)
