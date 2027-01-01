# RustCity · Streets and households

_Local paths in this record refer to the assembled offline kit or its generated outputs. See [recovery](../../README.md) for the inputs._

**[Play in your browser](https://haaktuah.github.io/rustcity/)** · [See a morning in pictures](https://haaktuah.github.io/rustcity/#morning) · [Original household build](https://haaktuah.github.io/rustcity/pr-3/) · Household outcomes (`report/Households.md`)

The first link runs the game in a current browser with WebGL 2. If the in-app browser cannot start it, try the same link in your regular browser. The picture link works without 3D. It shows three game captures and has no save or controls for the town.

On a phone, start with **Tour**. To enter home 106 from the church tap **Homes → Leave street → Aim**, let the camera settle, then **Pick roof → Enter**. Use **People** to select another pair. From 106 go down one row and choose Previous twice to select 129. Check the number before entering. Use **History** for the choice, **Zoom** to read small text, and **More** to save or switch towns. The household preview starts in flight, so skip Leave street. Each version keeps its own saves.

Phone guide (`Morning.pdf`) · Repeat a morning with Rust (`report/Replay.md`) · Read the findings (`report/Roadmap.md`) · Performance (`report/Performance.md`) · Map sources (`report/Sources.md`) · [Recovery](../../README.md)

## Offline copies

Open the field guide (`Field-guide.html`) in a desktop browser or **play RustCity (`RustCity.html`)**. Extract the whole folder first. Both work offline. The guide also works on a phone. The game needs WebGL 2, a keyboard and pointer and at least 748 × 700 logical pixels. Try 1152 × 720 or larger. Startup can take tens of seconds with software graphics. For Linux x86-64 run `linux/rustcity-window` from a writable private folder with X11 and a compatible Vulkan driver. Use `chmod u+x linux/rustcity-window` after extraction if needed.

## First visit

Start at the church. Use **X** to compare it to the original. Press **N** once for the rail and again for the roadside wing. Hold **Shift** and press **N** to go back. **F** explains the evidence. **I** hides the controls. The study includes 18 buildings. The rest of the island and the other settlement use the earlier meshes.

- **3** shows A, original buildings. **4** shows B, procedural. **5** shows D, hybrid. **6** shows E, survey surface. All use the same experimental street graph. To compare original routes, use the separate Mornings build.
- **W A S D** move. The arrows turn and tilt. **C** cycles through walking, cycling and flight. **Q / E** lower and raise the flying camera. **Shift** increases speed. Ground travel is local. Press **N** if you cannot land.
- **Z** takes a guided flight to the church, down the cycleway and back up. The camera moves independently of the paused town.
- During the first paused day, **M** advances as needed to 08:30 and shows Jon leaving at 08:15. **Y** advances as needed to 20:00 for his 19:15 return. **J** shows Ada arriving at the old school site. Each replays the recorded part near one doorway. The town clock stays at the later time. **V** stops at the door, **[ ]** move a metre, **comma** pauses or continues. **N** leaves the replay. The doorway is an estimate and jobs are fictional.
- **O** leaves the street study for ordinary game controls. In the island flight view, **O** returns to the study. To see a morning unfold from the start, press **O** immediately in a fresh game, before using any journey key.

## Leave the household alone

At 06:45 press **O**, then **P**. Click pair **23** in the first row, press **Enter** to aim, wait for the camera, press **R**, then **Enter**. **Y** opens the household history. Lars has turned down Åse. Close the sheet with **Esc**, visit **33** from **P**, press **.** once and choose **Back 23**. Read the return card and **Y**. The pair decide again at 06:47. They finish talking at 06:54. No order is needed.

## Set a priority and spend the day elsewhere

1. From a fresh island start, press **O**, then **G**. Let the camera arrive. Press **R**, then **Enter** to visit home **106**.
2. Press **P**, go down once and left twice to home **129**, then press **Enter**. Or click the fifth pair on row 125. Open **Y** and choose **Time together**. Take **Back 106**. Stay there and choose **Evening**, then **Back 129**.
3. Read **Away** in the history. Compare the proposal and the activity that actually happened. Use **What if? Compare** for a world without orders. **Compare last order** isolates a later order. Look for job 47. Follow the other Knut to **home 29**. Without a decision the outcome differs. Open **Households** in the field guide to check the attendance, pay, return time and seven daily balances in both worlds.
4. **T** switches towns. **1 / 2** choose a member. **F** follows them. **H** returns indoors. **B** spends 45 kr on a pair of bikes for future legs. **Space** runs or pauses time. **.** steps a quarter hour. **Skip** offers later times. The experiment ends after 28 days.

A standing preference can be declined. The one-time **Talk** button applies a stronger rule. It can interrupt another activity and start both available people together. Do not use that button for the autonomous example. The two early meals in the underlying model and the distinction between a suggestion and an order remain open design questions.

## Saves and sources

**V** at home asks to save. **L** asks to load. Each town has its own study slot. Check the confirmation before replacing anything. In the browser use one tab, the same file location and profile. Local storage can be cleared. Linux writes in the working directory. Back up important saves. Do not interchange island saves with the earlier graph.

Map credits (`FlightKit.md`) · Original terms (`_Lisens_License.txt`) · Credits and software notices (`NOTICES.txt`). Share the public game link. Keep this private study folder, inspection captures, records and saves separate. The separate photograph viewer carries its own licences and is excluded from the game archive. Streets, house entrances, occupations, ownership and people here cannot be used for navigation or conclusions about real households.
