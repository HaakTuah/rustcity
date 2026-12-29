# Synthetic buildings, version 1

[The example](fixtures/buildings-v1.tsv) is invented. Its grid has an arbitrary
origin and no geographic reference. It has room for four residents and two
jobs. Distances follow the grid axes. Each 15-minute step covers up to 500 m.

| From | To `work-a` | To `work-b` |
| --- | --- | --- |
| `home-a` | 450 m, 1 step | 1,550 m, 4 steps |
| `home-b` | 1,050 m, 3 steps | 550 m, 2 steps |

Use `buildings::parse(buildings::EXAMPLE)` for the embedded table. To try
another table, pass its UTF-8 text to `parse`. Keep the example's two header
lines, beginning with `rustcity-buildings`, a tab and `1`. Use LF or CRLF,
one building per line and a single tab between fields. A final newline is
optional. The reader accepts 1–256 rows, up to 128 bytes each excluding line
endings and 65,536 bytes overall including headers and line endings.

| Column | Meaning and allowed values |
| --- | --- |
| `id` | Unique stable ID of 1–32 ASCII characters. Start with a lowercase letter, then use lowercase letters, digits or hyphens. |
| `x_m`, `y_m` | Local position in metres, each from −100,000 to 100,000. |
| `use_kind` | `home` or `workplace`. |
| `capacity` | 1–100 resident places at a home or jobs at a workplace. |
| `uncertainty_m` | Assumed positional uncertainty in metres, 0–1,000. The reader preserves it and leaves the coordinates unchanged. |

Write decimal integers without spaces or plus signs. Only coordinates may
have a minus sign. Preserve IDs across edits. [The reader](src/buildings.rs)
sorts by ID and rejects the whole table on a duplicate ID, unsupported format
or malformed row. It checks the data format only. The simulation decides
whether the mix of buildings supplies enough homes and jobs.
