# LibreTune — HaniCore K-line build (unofficial fork)

This is a **modified version of [LibreTune](https://github.com/RallyPat/LibreTune)**,
maintained for [HaniCore](https://github.com/MartinHani/HaniCore) (standalone
firmware for Bosch ME7 ECUs). It is **not an official LibreTune release** and
is not endorsed by the LibreTune project. Report problems with it to the
HaniCore project, not to LibreTune.

It adds **native K-line support** so a HaniCore ECU can be tuned with an
ordinary KKL / VAG-COM cable, and nothing else of substance. The K-line code
is specific to HaniCore's entry protocol and is kept in this fork rather than
offered to the main LibreTune build.

## License

LibreTune is licensed under the **GNU General Public License, version 2**
(`LICENSE`); this fork keeps that license unchanged, and every change below is
released under it. Third-party components keep their own licenses
(`THIRD_PARTY_NOTICES.md`). The complete corresponding source of every binary
published from this fork is the tagged commit of this repository named in
that release.

## Base

Upstream `RallyPat/LibreTune` `master` at commit `cc5cf23` (2026-10-30).

## Changes (GPL-2.0 section 2a)

| date | file | change |
|---|---|---|
| 2026-10-30 | `crates/libretune-core/src/protocol/kline.rs` | **new**: `KLineChannel` — echo filter matched by content, direct rate hunt, 5-baud + ISO 14230 / KWP entry with GOFAST, keepalive and automatic re-entry; unit tests against a simulated cable + ECU |
| 2026-10-30 | `crates/libretune-core/src/protocol/connection.rs` | `ConnectionType::KLine` / `KLineKwp`; serial port wrapped in `KLineChannel`; `filterEchoBytes = true` in an INI applies the echo filter to a plain serial connection; no post-open settle delay for K-line |
| 2026-10-30 | `crates/libretune-core/src/protocol/mod.rs` | `kline` module exported |
| 2026-10-30 | `crates/libretune-app/src-tauri/src/commands/connect_to_ecu.rs` | connection types `"KLine"` / `"KLineKwp"` |
| 2026-10-30 | `crates/libretune-app/src/components/tuner-ui/dialogs/ConnectionDialog.tsx` | **K-line** mode with "Cable connected to: ECU pin / car OBD socket"; 124800 baud for it |
| 2026-10-30 | `crates/libretune-app/src/components/dialogs/ConnectEcuWizard.tsx`, `src/utils/connectEcuWizard.ts` | K-line transport in the Connect-ECU / New Project wizard, with the same choice and the K-line rates |
| 2026-10-30 | `crates/libretune-app/src/App.tsx`, `src/components/DialogOverlays.tsx`, `src/hooks/useAutoConnect.ts` | connection-type union widened |
| 2026-10-30 | `crates/libretune-core/src/pin_conflict.rs` | `[PcVariables]` are never treated as pin selectors (false "pin conflict" before every Burn on HaniCore's trouble-code list pickers) |
| 2026-10-30 | `crates/libretune-app/src/components/tuner-ui/__tests__/ConnectionDialog.test.tsx`, `src/utils/__tests__/connectEcuWizard.test.ts` | tests for the above |
| 2026-10-31 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.1`, identifier `com.hanicore.libretune` (its own settings, so it does not collide with an official LibreTune install; projects in `Documents\LibreTuneProjects` are shared), window title marks the build unofficial |
| 2026-10-31 | `crates/libretune-app/src/hooks/useEcuEventListeners.ts` | window title "LibreTune (HaniCore build)" |
| 2026-10-31 | `README.md`, `CHANGELOG.md`, `FORK.md` | this notice and the change log |
| 2026-11-01 | `crates/libretune-core/src/ini/constants.rs`, `ini/output_channels.rs`, `action_scripting.rs`, `simulator/och_codec.rs`, `simulator/ve_model.rs`, `crates/libretune-app/src-tauri/src/commands/tune_compare.rs`, `src/components/dashboards/designer/useDesignerDrop.ts` | **scale/translate**: the INI rule is `userValue = (msValue + translate) * scale` (TunerStudio; stated in Speeduino's INI header) - LibreTune computed `raw * scale + translate`, which agrees only at scale 1. Every field with both (HaniCore: temperatures `10*C + 10000`, the ignition map, the throttle bias curve - 91 page fields and the temperature gauges) read and wrote wrong; a sensor picker wrote 65535. Tune merge also wrote only the low byte of a field |
| 2026-11-01 | `crates/libretune-core/src/ini/mod.rs`, `crates/libretune-app/src-tauri/src/commands/constant_update.rs`, `curve_ops.rs` | `overlapping_constant_names()`: a write through one name drops the stale `tune.constants` entry of every other name for the same bytes (an array and the scalars a `settingOption` assigns); a curve write the ECU refused is an error, not a log line |
| 2026-11-01 | `crates/libretune-core/src/tune/file.rs` | a tune file saved before the scale/translate fix (manifest without `valueRule="tunerstudio"`) has those values re-expressed on load; new saves carry the marker |
| 2026-11-01 | `crates/libretune-app/src/components/dialogs/fields/SettingSelectorField.tsx` | after a preset choice emit `tune:loaded`, so a curve/table shown beside it re-reads (the coolant curve kept showing the old values though the ECU held the new ones) |
| 2026-11-01 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.2` |
| 2026-11-02 | `crates/libretune-core/src/protocol/connection.rs` | K-line table writes in 64-byte frames, each read back: a 256-byte frame was longer than the ECU's receive buffer (72) and was dropped without a reply - VE / ignition edits did not reach the ECU |
| 2026-11-02 | `crates/libretune-app/src-tauri/src/commands/sync_ecu_data.rs` | a new project has no Difference Report against an empty cache; "Ignore" no longer leaves a tune without pages |
| 2026-11-02 | `crates/libretune-core/src/protocol/kline.rs`, `commands/connect_to_ecu.rs` | K-line default 57600; a direct K-line connect falls back to 57600; the wizard's detect step does not pop the INI-mismatch dialog |
| 2026-11-02 | `crates/libretune-app/src-tauri/src/commands/signature_helpers.rs` | signatures that share a layout id match only with the same board name (a Porsche ECU was paired with the ME7.5 file) |
| 2026-11-02 | `crates/libretune-app/src/App.tsx`, `commands/project_lifecycle.rs` | switching project updates the header, window title and last project; after a connect the project keeps the baud rate that was USED (it kept the previous one) |
| 2026-11-02 | `crates/libretune-app/src-tauri/src/commands/app_settings.rs`, `settings.rs` | the connect dialog remembers the last connection type |
| 2026-11-02 | `crates/libretune-app/src/utils/evaluateIndicatorExpression.ts` (+ test), `dialogs/fields/IndicatorPanelRenderer.tsx` | indicator expressions by an own parser: `new Function` is blocked by the release build's content-security policy, so every indicator comparison was false |
| 2026-11-02 | `crates/libretune-core/src/ini/expression.rs`, `commands/ini_dialogs.rs` | `{ TEXT bitStringValue(list, x) }` labels interpolate; label evaluation folds computed channels but keeps live values; panels subscribe the label variables |
| 2026-11-02 | `crates/libretune-core/src/ini/parser.rs` | `readout = gaugeName` resolves the gauge (every readout panel was empty) |
| 2026-11-02 | `crates/libretune-core/src/project/repository.rs` | importing an INI whose signature is already known replaces it |
| 2026-11-02 | `crates/libretune-app/src/components/dialogs/fields/DialogField.tsx` | number fields: no floating-point noise, no ECU write when a field loses focus untouched |
| 2026-11-02 | `crates/libretune-app/src-tauri/src/commands/page_refresh.rs` (new), `src/services/realtimeListener.ts`, `lib.rs`, `commands/mod.rs` | `[EventTriggers] triggeredPageRefresh`: the page is re-read when the ECU raises the refresh channel (after AutoCal, a preset, a Grab) - the PID fields now update by themselves after AutoCal |
| 2026-11-02 | `crates/libretune-app/src/components/dialogs/ConnectEcuWizard.tsx` | the wizard offers the last port that worked (it offered the first one, COM1) |
| 2026-11-02 | `crates/libretune-app/src/services/openTarget.ts`, `components/curves/CurveEditor.tsx` | window titles show the menu label only, not the INI's internal name in brackets |
| 2026-11-02 | `crates/libretune-app/src/components/tuner-ui/dialogs/BurnDialog.tsx`, `components/DialogOverlays.tsx` | the Burn window closes after a successful Burn (it stayed open, Burn still live); the project's tune file is saved at the Burn, so the next connect shows no Difference Report against the old file |
| 2026-11-02 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.3` |
| 2026-11-03 | `crates/libretune-app/src/components/dialogs/fields/LiveGraph.tsx` (new), `PanelComponents.tsx`, `DialogRenderer.css` | `liveGraph` / `graphLine` in a dialog draw a scrolling trace (each line scaled to its visible range, legend with gauge title, value, range) - upstream showed only a "Live Graph: ..." placeholder |
| 2026-11-03 | `crates/libretune-core/src/protocol/connection.rs`, `command_builder.rs`, `crates/libretune-app/src-tauri/src/commands/runtime_focus.rs` (new), `lib.rs`, `commands/mod.rs`, `LiveGraph.tsx` | focused runtime reads: every mounted live-value consumer (status bar, readouts, gauges, live graphs; `useOnScreenChannels` in `realtimeStore.ts`, `useGaugeRenderer.ts`) holds its channels; `set_runtime_focus` merges their byte ranges (computed channels -> the channels their expression names; at most 8 requests, none if > 600 bytes) and every poll reads them with `O<offset><count>` plus one eighth of the block round robin; a recording data log adds its [Datalog] channels to the focus (`data_logging.rs`, `runtime_focus.rs`; whole blocks only when the INI has no [Datalog], `state.rs` LOG_NEEDS_ALL). On K-line the whole 1664-byte block took ~0.3 s: 3 Hz, and a periodic whole read stalled the screen |
| 2026-11-03 | upstream RallyPat/LibreTune cc5cf23..a884bb1 (19 commits) applied to the working tree | protocol: never Burn a page that failed to write, reject over-long page reads (ad8a09c); a cleared field writes nothing, failed table/curve writes surface (ed23219 - the fork's curve fix was the same); tune load: no unreadable tune saved over the project tune, expression scales resolved before encoding (4e1637b); tune-compare merge through the shared encoder (ee7dc7c, replaces the fork's scalar-only fix); AutoTune data fixes + Y flip / trace / live table switch (2bab981, 947996c); cargo-audit dependency updates (e14f6c1). Conflicts resolved by hand in connection.rs, curve_ops.rs, sync_ecu_data.rs, tune_compare.rs, DialogField.tsx; CHANGELOG hunk left out |
| 2026-11-03 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.4` |
| 2026-11-04 | `crates/libretune-app/src-tauri/src/commands/realtime_stream.rs` | Tuning dashboard: HaniCore channel aliases (timing, PW, duty, dwell) + AFR from lambda |
| 2026-11-04 | `crates/libretune-core/src/ini/gauges.rs`, `parser.rs`, `commands/ini_meta.rs`, `lib.rs`, `dashboards/GaugeContextMenu.tsx/.css`, `TsDashboard.tsx` | dashboard right-click **Replace Gauge**: the list is the INI's [GaugeConfigurations] by `gaugeCategory` (new `get_gauge_categories`; the menu called it before it existed and offered a generic rpm/map/advance list no HaniCore channel matches - BlackT could not put ignition timing on a dashboard); offered on the normal dashboard too (was designer mode only) and saved at once; `gaugeCategory` lines are no longer parsed as gauges |
| 2026-11-04 | `crates/libretune-app/src-tauri/src/lib.rs` | the log also goes to `%LOCALAPPDATA%\com.hanicore.libretune\libretune.log` (previous run: `libretune.old.log`): a release exe has no console, and the 018DC car session (OBD re-entry every ~5 s) left no trace |
| 2026-11-04 | `crates/libretune-core/src/protocol/kline.rs` (+ test `a_lost_reply_costs_no_reentry`) | a request left unanswered for 2.5 s is first PROBED at the session rate (3 x `S`, 400 ms each) and the 5-baud re-entry (~2.5 s) runs only if the ECU stays silent: one reply lost on the car's shared line cost a full re-entry (018DC car, a re-entry every ~5 s over OBD) |
| 2026-11-04 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.6` |
| 2026-11-05 | `crates/libretune-app/src-tauri/src/commands/firmware_update.rs`, `src/components/dialogs/FirmwareUpdateDialog.tsx`, `src/menus/buildMenuItems.ts`, `src/types/app.ts`, `crates/libretune-core/src/ini/mod.rs`, `ini/types.rs`, `protocol/connection.rs` | Tools > Update ECU Firmware on a HaniCore project: method `hanicore` runs the bundled `hc_update.exe` (HaniCore repo `tools/flash/hc_update.py`) over the connected K-line port (direct or KWP), streams its log to the dialog, installs the image's .ini into the project and reconnects. `IniCapabilities.hanicore_update` = signature starts "HaniCore "; the menu item no longer needs a console |
| 2026-11-05 | `crates/libretune-app/src-tauri/src/commands/firmware_update.rs` | every program this file starts runs hidden (`hidden_command`, CREATE_NO_WINDOW): opening the dialog alone flashed 31 console windows (reg.exe, where.exe tool detection), now 0 |
| 2026-11-05 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.7` |
| 2026-11-05 | `crates/libretune-core/src/protocol/hc_update.rs` (new, with its tests), `protocol/mod.rs`, `protocol/kline.rs` (`kwp_entry_once`), `crates/libretune-app/src-tauri/src/commands/firmware_update.rs` | the K-line updater is native: a port of HaniCore's `tools/flash/hc_update.py` + the field migration of `me711_migrate_calibration.py`, in the app; `hc_update.exe` is gone. Migration and image parsing byte-identical to the Python on real files |
| 2026-11-05 | `crates/libretune-app/src-tauri/src/commands/constant_update.rs`, `src/components/dialogs/fields/DialogField.tsx` | a setting is written to the ECU FIRST and reaches the app's copy only if the ECU took it; a dialog dropdown or number field goes back to what the ECU holds after a failed write (it kept showing the failed choice, and picking it again sent nothing) |
| 2026-11-05 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.8` |

Each modified source file also carries a one-line notice at its top.

## Build

As upstream (see `CONTRIBUTING.md`): Rust stable, Node 20+, the Tauri
prerequisites; then in `crates/libretune-app`: `npm install`,
`npm run tauri -- build --no-bundle` → `target/release/libretune-app.exe`.

| 2026-11-05 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.9` |
| 2026-11-05 | `crates/libretune-core/src/protocol/kline.rs` | the TunerStudio plugin's OBD behaviour: a lost request sent again after 300 and 600 ms (never a Burn, `!` or logger read), a corrupted echo dropped, 300 ms idle before 5-baud, one probe, then 2.5 s of silence before a re-entry; a refused 115200 takes 124800 first |
| 2026-11-06 | `crates/libretune-core/src/protocol/kline.rs` | car OBD socket = the plugin 2.3.0 AUTO order: the DIRECT way in first (signature request at the chosen rate, then 57600), the 5-baud/KWP entry only when the ECU stays silent; after a lost reply 2.5 s of quiet, then the same order; the path used is logged |
| 2026-11-06 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.10` |
| 2026-11-06 | `crates/libretune-core/src/protocol/connection.rs` | car OBD socket: no read asks for a reply longer than ~25 ms on the wire (`obd_read_cap`: 144 B at 57600, 256 B at 124800) - runtime data in short windows, pages in short chunks, as TunerStudio reads; on the 018DC car a long reply cut the line through the instrument cluster ~3 s later. The cap follows the rate the line runs at (`CommunicationChannel::link_rate`, `stream.rs` + `kline.rs`). Tests `obd_read_cap_tests` (ECU-pin control keeps whole blocks) |
| 2026-11-06 | `crates/libretune-core/src/protocol/kline.rs` | car OBD socket: the 5-baud/KWP entry FIRST again, DIRECT only when no entry answers - a 5-baud session is pinned against line noise in the ECU, a DIRECT one is not (bench: junk moved a locked DIRECT link four times); the 05.11 cuts were long replies, not the entry. Tests `obd_enters_by_5_baud_first`, `obd_falls_back_to_direct_at_the_boot_rate` |

| 2026-11-07 | `crates/libretune-core/src/protocol/kline.rs` | car OBD socket: DIRECT FIRST again (plugin 2.3.0's AUTO order, which held OBD on 21-22.10): the signature at the chosen rate, then 57600; the 5-baud entry only when DIRECT gets no answer. Every car session that died (Porsche 15.10, 018DC 04..06.11, all tools) had been entered by 5-baud; the 06.11 car A/B refuted the long-reply cause (short reads died too). Tests `obd_enters_direct_first`, `obd_direct_falls_to_the_boot_rate`, `obd_10400_goes_by_5_baud` |
| 2026-11-07 | `kline.rs`, `dialogs/ConnectionDialog.tsx`, `utils/connectEcuWizard.ts` | 10400 offered for K-line: 5-baud, then the session stays at 10400 (GOFAST 0x01; what VCDS does). Test `kwp_entry_can_stay_at_10400`; bench 018DC CD11BB05: session at 10400, tables open, no reconnect |
## Using it with HaniCore

Connection → **K-line** → cable connected to **ECU K-line pin** (bench) or
**car OBD socket** → COM port → 57600 or 124800 → Connect; import the board's
`.ini` from the HaniCore release when asked for the ECU definition.
| 2026-11-27 | `crates/libretune-app/src-tauri/src/commands/runtime_focus.rs` | the [EventTriggers] page-refresh channels are always in the runtime focus: the ECU raises the flag ~1 s after a Grab / AutoCal / preset, and outside the focus a channel was read one slice per poll - the refresh was missed and the new values never showed (018DC car) |
| 2026-11-28 | `crates/libretune-app/src-tauri/src/commands/channels.rs` | the measured lambda (lambdaValue, else lambda1/lambda/AFR) is always added to the bottom status bar, also on a saved channel list (owner) |
| 2026-11-28 | `crates/libretune-app/src/components/tuner-ui/StatusBar.tsx` | lambda, AFR and battery in the status bar with two decimals (owner); rebuilt in place as 0.1.0-hanicore.10 |
| 2026-11-30 | `crates/libretune-app/src/components/tables/3d/SceneComponents.tsx` | the 3D table view was empty: drei `Text` fetches its font from a CDN, the release CSP blocks it and the scene suspends forever; axis labels are now `Html` overlays |
| 2026-11-30 | `src-tauri/src/commands/table_internals.rs`, `tune_mismatch_view.rs`, `src/types/app.ts`, `components/dialogs/types.ts`, `tables/TableGrid.tsx`, `tables/TableEditor2D.tsx`, `dialogs/PanelComponents.tsx` | table cells show the map constant's INI digits (`TableData.z_digits`; the grid showed at most one decimal, lambda 1.00 read 1.0) |
| 2026-11-30 | `src-tauri/src/commands/channels.rs`, `src/PopOutWindow.tsx` | the coolant temperature is always in the bottom bar too; pop-out windows carry the same live-value bar |
| 2026-11-30 | `src/components/gauges/TsGauge.tsx`, `tuner-ui/StatusBar.tsx` | every dashboard gauge: lambda / AFR at least two decimals, battery at least one (templates and saved dashboards alike); status bar battery back to one decimal (owner: 0.1 V is enough) |
| 2026-11-30 | `src-tauri/src/commands/realtime_stream.rs` | computed channels see every scalar constant from the page cache, then the tune file on top: a project tune that holds only the edited constants left HaniCore's requiredFuel (cylinders, displacement) at 0 |
| 2026-11-30 | `components/curves/CurveEditor.tsx` (+ .css, digits test) | TunerStudio layout: graph on top, a two-row table (values over bins) under it exactly as wide as the graph; the live point's bracketing cells marked; the graph fits the data (the INI yAxis now only bounds edits and drags); y grid at a nice step |
| 2026-11-30 | `components/tuner-ui/TableEditor.tsx`, `tables/TableEditor2D.tsx`, `tables/TableGrid.tsx` | a digit typed on a selected cell starts an inline edit; Enter writes it to every selected cell; double-click edits inline (no dialog) |
| 2026-11-30 | `components/tables/TableEditor3D.tsx` | Show Cells on by default |
| 2026-11-30 | `components/dialogs/LiveFooter.tsx` (new), `DialogRenderer.tsx` (+ .css), `PanelComponents.tsx` | a window's readout panels render into a footer pinned to its bottom edge, always in view while the window scrolls |
| 2026-11-30 | `components/tuner-ui/LampBadge.tsx` (+ .css, new), `MenuBar.tsx`, `TunerLayout.tsx`, `App.tsx` | CEL / EPC badges at the top right (celState bit 8 / bit 11, code count from dtcActiveN + dtcStoredN); a click opens hcDiagDtc |
| 2026-11-30 | `components/tuner-ui/TabBar.tsx` (+ .css), `TunerLayout.tsx`, `App.tsx` | tab right-click menu: Close / Close other tabs / Close tabs to the right / Close all tabs (one state update, `onTabsClose`) |
| 2026-12-01 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.11` (release with HaniCore v1.2; owner) |
| 2026-12-01 | `components/curves/CurveEditor.tsx` | curve table numbers always readable: the graph (and the table under it) widens to 58 px + one cell per point sized for its longest number (owner: 18-point CLT curve read "143.") |
| 2026-12-01 | `components/tuner-ui/LampBadge.tsx` | CEL badge count = active codes, else the stored history (it added both: 4 active showed as 8) |
| 2026-12-01 | `components/dialogs/DialogRenderer.css` | live footer: a LIVE heading and one card per value (name above, 20 px number) - the owner had not noticed the old grey rows |
| 2026-12-01 | `crates/libretune-core/src/protocol/hc_update.rs` | firmware-update migration: a 0/1 number field that became an On/Off choice keeps its value; the trigger-input labels translate (Bench generator only -> Off..., Real crank and cam captures -> On...) - same rules as tools/calibration/me711_migrate_calibration.py |
| 2026-12-19 | `components/dialogs/DialogRenderer.css` | a table inside a window keeps its full height and the window scrolls (it shrank to the leftover height: grid cut off, no scroll - owner, knock windows; checked on every menu window at 1366x650 and full screen); VE keeps its fit mode |
| 2026-12-30 | `src/i18n/` (`screenTranslator.ts`, `locales/ru/`, `languages.ts`, `index.ts`) | Russian: the interface plus everything HaniCore shows (menus, tables, settings, options, help, channel names, messages). Only the drawn text changes, never a value or a name the program uses; what has no translation stays English |
| 2026-12-30 | `components/tuner-ui/Sidebar.tsx`, `dialogs/DialogRenderer.tsx`, `dialogs/StatusBarChannelSelector.tsx` | search finds a setting in English and in the language shown |
| 2026-12-30 | `src-tauri/src/commands/tune_apply.rs` and the places that open a tune | a HaniCore tune saved with another settings layout is applied by setting name: its raw page, the ECU's own format marker and tables that changed size are left out (the ECU refused such a page or reset settings) |
| 2026-12-30 | `crates/libretune-core/src/protocol/hc_update.rs` | K-line update for the 018DC five-sector flash layout of HaniCore 1.3; an ECU with the older layout gets a clear message (one flash in boot mode) |
| 2026-12-30 | `crates/libretune-app/src-tauri/tauri.conf.json` | version `0.1.0-hanicore.12` (release with HaniCore v1.3) |
