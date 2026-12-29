# The threat model: RustCity

What this project adds to the floor's threat model (`core/floor/threat-model.md`), which is part of it; a security
review reads both. Rules cited: `SECURITY.md`'s, whose numbers are the floor's.

- **Who, besides:**
  A player runs the prototype locally. Other people can supply files or change proposed code.
  There are no game accounts or network service.
- **What is protected, besides:**
  Protect local files and saves from accidental replacement. A plan, graph, save or exported
  route may disclose locations. A change to pay, tie order or serialization can invalidate
  comparisons even when the town's total money still balances.
- **The ways in, besides:**
  Commands, saves, browser storage, week downloads, building tables, mapped plans and street
  graphs cross the input boundary. Treat a generated page as executable code.
  See `SECURITY.md` for their readers and limits. Use only synthetic data in tests and examples.
  Run the project's own checks with no credentials or publication rights.
  The graphical client embeds reviewed local scenes and fonts. Graphics and font loaders
  process these inputs before the game can validate them. Treat the resulting binaries and
  local test outputs as sensitive. Review crate origins, licences and active features outside
  the build sandbox. A registry checksum does not establish those properties. Keep inspection
  services disabled. Exercise changes to picking, the selected city and checkpoint handling
  across stale actions as well as successful moves.
