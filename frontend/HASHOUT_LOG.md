# frontend · HASHOUT_LOG

Living context for the interface. Code carries almost no comments; the reasoning lives here.

## Shape of the interface

- Vanilla TypeScript, no framework. `src/app/app.ts` mounts the shell once (title bar, toolbar, dock, status bar, home) and everything after that is patched in place.
- The engine is the source of truth. `engine/store.ts` pulls `ui.state` from the engine (coalesced, one request in flight) and emits granular events (`items`, `comp`, `layers`, `selection`, `time`, `trees`, `history`, `viewer`, `project`, `state`) by comparing JSON signatures, so a panel only redraws what changed.
- `store.watch(fn)` subscribes to `state` and replays the current state on the next microtask. Panels are built lazily when a workspace first shows them, so a panel created after the first pull still renders immediately.
- Every user action is an engine command: `ctx.run(id, params)` for direct calls, `ctx.invoke(id)` when the command may need a form (generated from the command's parameter docs in `ui/forms.ts`) or a file picker (`PICKERS` in `app/ctx.ts`).
- Layer > Material > Import MaterialX... (0.43.0) is an engine command with a `.mtlx` file picker (`PICKERS`); the material's rows appear in the Timeline and Effect Controls from the engine's property tree like any other.
- OpenFX overlays (0.42.0) ride the viewer's extras, beside tracker points and puppet pins: `loadExtras` asks `effect.ofxOverlay` for the selected layer only when it has an enabled `ofx.` effect, with the pixel scale (layer pixels per screen pixel, from the layer-to-comp matrix and zoom), and `drawOfx` draws the primitives through the same `toComp` and `toScreen` (dash patterns per stipple, ellipses and rectangles from their two corners, text alignment from the OpenFX flags). A press that no other extra takes goes to each overlay as pen down until one captures it; the drag sends motion with one request in flight (later points replace the queued one, so a slow engine never builds a backlog) and up waits for the last motion. The engine writes the changed values; the redraw after its revision change refreshes everything else.
- Load Plug-in's picker also accepts `.ofx` (0.40.0). An OpenFX bundle is a folder, which the in-app file dialog opens rather than picks, so the person goes into the bundle and picks the binary; the engine walks up to the `.ofx.bundle` folder before loading or installing it. OpenFX effects need no other interface code: they arrive as engine effect specs like any other.
- Drags are gestures: `gesture.begin` before the first write, `gesture.end` after the last, so a whole drag is one undo step (the engine merges by key until the gesture ends).

## Rendering

- The Composition viewer is one canvas. Frames come over `/api/viewer` as binary messages (header `<IIIIdI` then RGBA) and are drawn under the overlays (layer bounds, anchor, paths, motion paths, guides). Latest wins: a newer request cancels an older one.
- Before the first frame arrives, the comp rectangle is filled with the comp background so the frame lands in a reserved box.
- RAM preview (`engine/playback.ts`) caches ImageBitmaps for the work area; the cache purges on any `changed` event with `edited: true`. Audio plays from `/api/audio` WAV through an AudioContext.
- The timeline draws its ruler and tracks on two canvases; the layer and property rows are DOM, keyed by `L<id>` / group key / property path and patched in place. Row height is 24 px (`ROW` in `panels/timeline.ts` must equal `--fx-row-h`); since 0.4.0 waveform rows are three rows tall, and the canvas maps y through `tops` (prefix sums of `rowH`) instead of dividing by `ROW`.

## Design language

- formvis Studio Dark, copied verbatim: `styles/tokens.css`, `shell.css`, `panels.css`, `dialogs.css`, `light-mode.css`, `scrollbars.css`, plus `ui/themes.ts`, `ui/dom.ts`, `ui/icons.ts`, `ui/dialogs.ts`, `ui/toast.ts`.
- `styles/vfx.css` is formvfx's own sheet: `fx-*` classes only, every colour a token, every z-index a `var(--z-*)`. App-owned media colours are declared once at the top: `--fx-pasteboard`, `--fx-track-bg`, `--fx-ruler-bg`, `--fx-workarea`, `--fx-cti` (current time indicator, blue as motion tools use), `--fx-hot` (scrubbable values), `--fx-guide`, `--fx-expr` (values driven by an expression).
- formvis puts the options row inside its main area (`.cv-app` has three rows); formvfx keeps it as its own row, so `.fx-app` restores the four-row grid.
- `scrollbars.css` stays the last stylesheet in `index.html`.

## Divergences from the formvis files

- `ui/dom.ts` `patchList` now calls `update` right after `create`, so `create` builds structure and `update` fills it. formvis callers that fully render in `create` are unaffected because `update` is idempotent.

## Agent surface

- `window.formvfx` exposes `execute`, `invoke`, `state`, and `ui.{state, elements, click, showPanel, workspace, tool}`. Every interactive element carries `data-automation-id`, which `ui.elements()` lists, so an agent can drive the visible interface as well as the engine.
- The engine can ask the interface for its state (`uiRequest`) and to perform UI actions (`uiAction`); the reply goes back over the live socket.
- Consent: an agent that is not started from the Terminal panel triggers a dialog (Allow, Allow Always, Don't Allow). Terminal agents carry the per-boot token and never ask.

## Known gaps

- The timeline's left column width is fixed (`--fx-tl-left`); no splitter yet.
- Tracker, Wiggler, Smoother, Motion Sketch, Paint, Brushes, Content-Aware Fill, Markers, Audio, Progress, Metadata, Media Browser, Footage and Layer are generic command panels (`COMMAND_PANELS` in `app/app.ts`): every command they need is there as a button with a generated form, but none has a dedicated view yet.
- Paint strokes preview as a polyline while drawing; brush tip size and hardness are not drawn.

## Direct manipulation (0.3.0)

- Pointer race: `down()` is async (it awaits hit tests and the gesture key), so a fast click could fire `pointerup` first and leave a drag armed for the next move. Viewer, Graph Editor and Timeline keep `pressing` (the press promise) and run `up()` after it.
- Gesture keys are minted on the client (`ctx.gesture()`: a per-load tag plus a counter). The engine's `begin_gesture` only minted a key too, so the round trip is gone; every write in a drag carries the same `merge` key.
- Graph Editor handles: drawn for selected Bezier-family keys. Value mode: one handle per dimension, x = key time plus or minus span times influence, y from the speed; speed mode: the handle sits on the speed curve. Dragging sends `keys.setEase` with influence in percent (clamped 0.1 to 100) and speed in units per second.
- Motion path tangents: dragging a tangent handle sends `keys.setSpatialTangents`; the opposite side mirrors unless Alt breaks it. Alt on a key without tangents pulls handles out.
- Viewer extras (`loadExtras` in `panels/viewer.ts`): for the first selected layer, `track.status` and `puppet.info` give track points and pins in layer space; `geom.invert` of `toLocal` draws them in comp space. Skipped during playback. Track point boxes edit locally while dragging and commit one `track.setPoint` on release; pins send `puppet.movePin` on every move.
- `track.status` and `puppet.info` are query commands, so the engine does not log them in Activity when the interface asks (`execute` quiet for ui-sourced queries).

## Audio, Flowchart, shortcuts, floating panels (0.4.0)

- Waveforms: `engine/peaks.ts` (`PeakCache`) fetches `/api/peaks/{item}` once per footage item and once per revision for a nested comp (the comp's mix changes with edits), keeps drawing the last summary while a newer one loads, and asks the Timeline to redraw when one lands. A wave row appears under an open Audio group or with LL (L twice within 350 ms); it draws left over right, columns aggregated min and max through the layer's start and stretch (time remapping is not followed).
- Flowchart (`panels/flowchart.ts`): `ui.flowchart` graph, nodes as absolutely placed divs (patched by id, moved by transform), edges in one SVG keyed by from and to. Back edges (to a shallower node: a shared item or a cycle) run from the source's near side to the target's far side so they do not loop. Loads only while visible.
- Keyboard Shortcuts (`ui/shortcut-editor.ts`): one dialog built once; the list is patched by binding key, the keyboard repainted by class. Changing the built-in preset makes the engine create "Custom" and toast it. After every change the editor calls `Keys.load()` so the new keys work at once.
- `comboOf` now matches the engine's names: Ctrl before Cmd, `Escape` (was `Esc`), numpad keys as `Num0`, `Num*`, `Num+`, `Num-`, `Num.`, `Num/` (they were `Numpad0` and never matched).
- Floating panels: a fifth dock area, `float`, in `.fx-float-layer` (one `--z-companion` stacking context with `isolation`). Floating groups order themselves with small inline z-index values inside that context (`Dock.raise`); geometry is saved in the workspace layout (`float: [{panels, active, x, y, w, h}]`). Undock Panel and Dock Panel are in the group menu; the header drags, the corner grip resizes.

## Views, gizmo, assistants, rulers, snapshots (0.5.0)

- View layouts and the locked viewer (`panels/viewer-aux.ts`): the viewer's stage sits in `.fx-viewer-main`, a CSS grid whose `data-layout` (1, 2, 4) places up to three extra panes beside it; `.fx-viewer-views` adds the locked pane as a left column. Panes are built once and only hidden, each with its own `FrameStream` (its own socket, connected the first time it shows) asking for draft frames with `view3d`; a pane's 3D view is local (select in its label), double-click makes it the main view. A layout change refits the main view on the next frame (the stage is the same element, so its tools and overlays keep working). Panes do not update during playback.
- 3D axis gizmo: `ui.overlays` gives, per selected 3D layer, `axes.parent` (the parent-space displacement of each 60-unit local axis) and `axes.position`. Dragging an arrow projects the pointer movement on the arrow's screen direction and sets position to `position + t * parent[i]`, one `prop.set` per move with one gesture key. The anchor area (9 px) is left to the move drag.
- Motion Sketch: the panel arms the viewer through `ui.emit('viewer', {command: 'motionSketch.arm'})`; the next press records `[seconds since press, comp x, comp y]` until release, draws the trail, then runs `motion.sketch` and emits `motionSketch.done`. Wiggler and Smoother panels enable Apply from `selection.keys` (two keys of a property, three for the Smoother).
- Rulers (`view.rulers`, Cmd+R, bar button): drawn on the viewer canvas in an 18 px band (`RULER`), steps of 1, 2 or 5 times a power of ten at 50 px or more; a press in a ruler starts a new guide (left ruler vertical, top ruler horizontal), added with `view.addGuide` when released over the stage.
- Snapshots: `ui.state.snapshot` carries an id per taken snapshot; the viewer loads `/api/snapshot.png` once per id and draws it in place of the frame while `viewer.show_snapshot` is on.
- `window.formvfx.ui.state().viewer` now also reports `origin` (stage pixels of comp 0,0), `views` (layout, extra views, locked viewer) and `motionSketch`.

## Text presets and SVG paste (0.6.0)

- Effects & Presets loads `text.library` once on first show; the list is one keyed row set (`c:*presets` the root, `c:pc:<category>` at depth 1, `p:<id>` at depth 2, then the effect categories), patched in place, so twirling a category only inserts or removes its rows. Open state keys are `*presets` and `pc:<category>`. A preset applies by double-click to the selected text layers or by dragging (`application/x-formvfx-text-preset`) onto a text layer's row in the Timeline.
- Paste: `App.paste` handles the document `paste` event outside fields, the terminal and dialogs. Clipboard text that starts as an SVG document goes to `clipboard.pasteSvg`; anything else runs `edit.paste`. `Keys` does not run `edit.paste` on Cmd+V itself: it waits 120 ms for the paste event (`ui.emit('pasted')` cancels the wait), so the layer paste still runs in webviews that send no paste event for non-editable content, and never runs twice.

## Planar Track section (0.7.0)

- `panels/tracker.ts`: `TrackerPanel` extends the generic `CommandPanel` for `tracker` and prepends one Planar Track section, built once. The mask and target selects are refilled only when their option lists change (a JSON signature); the target defaults to the layer above the source each time the source changes. Mask names come from the source layer's property tree (`store.wantTrees('planar', [id])`), else Mask 1..n. The run calls `track.planar` and keeps its message in the status line until the source changes.

## Settings pages (0.8.0)

- `Preferences.show` builds a page off the DOM and swaps it in with one `replaceChildren` once its values (and, for Memory & CPU, `engine.performance`) have arrived; the old page stays until then, and a page left before its values arrive is dropped. It used to empty the pane first and append the Multi-Frame Rendering rows after a second request, so the page blinked empty and then grew.
- Memory & CPU > GPU Acceleration: the checkbox sends `engine.performance {gpu}` and the note shows the adapter or the reason the CPU is used.
- Since 0.29.0 a page button re-reads `prefs.pages` when its command settles. If the page's rows are the same (sections, buttons and labels in order) only the notes' text is patched; if they changed (a model downloaded or removed swaps its buttons) the page is rebuilt by `show`, which is still one `replaceChildren`. Memory & CPU is left alone, since its rows come from `engine.performance`.

## Object Matte tool (0.9.0)

- `objectMatte` is the third tool of the Alt+W group. Hover (no drag) over the selected layer, or the layer under the pointer, when it has video: after 90 ms still, one `roto.objectPreview` is in flight at a time and the latest point waits behind it. The run lengths are decoded into a canvas the size of the returned mask (accent at alpha 110 inside, white at 235 on its edge), drawn in `draw()` through an affine transform from three mapped points (mask pixel to layer pixel to comp to screen), only while the tool is active and the time is the one it was computed for. A click calls `roto.objectMatte` and drops the preview.

## Tracker panel and Dynamic Link (0.10.0)

- `panels/tracker-controls.ts`: `MotionTracker` is the Tracker panel's control set (Track Camera, Warp Stabilize, Track Motion, Stabilize Motion; Motion Source, Current Track, Track Type, Position / Rotation / Scale, Motion Target, Analyze, Options, Reset, Apply), prepended above the Planar Track section and built once. `refresh()` is debounced on `store.watch` and polls `track.status` every 400 ms only while a track runs; selects are refilled only when their option signature changes. `track.status` carries `layer`, `tracker` and `trackers` only when the source has a tracker, and `mask` is mask-tracking progress, not the selection.
- Mask mode: when the selection is a mask on the source (`selection.vertices`, or a selected prop whose uid is one of the source's mask groups in `store.tree`), the Track Type and Target rows hide, Mask Method shows, and Analyze runs `track.mask`. `.fx-assist [hidden]` is needed because the rows are grids.
- `trackerOptions` and `editTarget` are the two dialogs; the engine's `track.optionsDialog` and `track.editTargetDialog` frontend events open them too (they were unhandled before).
- Project panel: a composition's context menu has Export Dynamic Link Clip (`link.export`), with the result path or the reason in a toast.

## Project files (0.11.0)

- `Ctx.projectExt` and `Ctx.engineName` come from `engine.info` (`capabilities.projectExtension`, `capabilities.engine`) when the socket opens, defaulting to `fvxproj` and `fvx`. The save pickers (Save, Save As, Save a Copy) offer `.fvxproj` with `Untitled Project.fvxproj`; `invoke` passes `PICKERS[command]` through unchanged.
- Open Project and Import accept `.fvxproj`, `.ecproj` and `.ecprojx`; the last two are projects from earlier formvfx releases, opened as imports.

## Text animators in the Timeline (0.13.0)

- `panels/timeline.ts` group context menu: an `animator` group offers Add Property (the animator property kinds, `layer.addTextAnimatorProperty` with the animator uid) and Add Selector (range, wiggly, expression, `layer.addTextSelector`). Text and Animators keep Add Text Animator. The menu is the shared popup; rows appear through the normal keyed patch on the next state pull.
- The engine's tree marks list items (animators, selectors, masks, effects, shape items) with `kind: "indexed"`, which is what offers Rename, Duplicate and Delete; the list groups themselves no longer carry it.

## Animation preset files (0.15.0)

- `Ctx.presetExt` comes from `capabilities.presetExtension` the same way as `projectExt`, defaulting to `fvxpreset`. Save Animation Preset offers `.fvxpreset` with `Preset.fvxpreset`; Apply Animation Preset takes `.fvxpreset` or `.json`. No DOM change: the picker is the shared file dialog.

## Import options and the Render Queue row (0.21.0)

- `invoke` for `file.import` and `file.importMultiple`: when the picked files include `.psd`, `.psb`, `.pdf` or `.ai`, the command's own form opens with the paths filled in and Import As set to Footage, so Composition, Retain Layer Sizes, a layer or a page can be chosen; other files import straight away as before. The form is the shared `commandForm`, built from the engine's parameter summary (which names `layer` without an option list on purpose, so the field is free text).
- The Render Queue row gains two links between the name and the colour label: the Render Settings template and the Output Module template (with `(+N)` when an item has more output modules). Each opens the command's form through the engine's "needs a setting" answer, the way the colour label does. The row's grid now has a column per child (it had five columns for six in-flow children, so the remove button wrapped). Both labels are created once in `create` and only their text changes in `update`.
- The Project panel's info lines name the proxy file, with `(off)` when Use Proxy is off.

## ScriptUI windows (0.22.0)

- `ui/scriptui.ts` draws the windows a script builds. The engine sends the whole tree with `scriptui.show`; the first show mounts a floating section in the overlay root (so it stacks on `--z-companion`, above the dock, below menus) and every later show patches it: controls are keyed by id, a control whose type is unchanged keeps its node and only its text, value, checked state or enabled state is written, and a dropdown or list rebuilds its options only when the item list changed. A button that renames itself in its own handler therefore keeps focus and position.
- Events go back as `scriptui.event` with the control id and the new value; the handler runs on the engine and its changes come back as one more `scriptui.show`. Windows outlive a reload: on each socket open `restore` asks `scriptui.list` and mounts what the engine still holds.
- The window is `position: fixed` and the head drags it by `left` and `top`, so dragging never moves anything around it; new windows cascade by 24 pixels.

## Essential Graphics panel and plug-ins (0.23.0)

- `panels/essential.ts` has an Edit tab (primary composition, template name, the controllers) and a Browse tab (installed templates as poster cards that import into the active composition). Controller rows are keyed by controller id and patched in place: a rename writes only the input's value, so typing in one row never rebuilds another; a move reorders the existing nodes. The list is fetched with `essential.list` only when the revision changes and the panel is showing, so playback (which updates the time, not the revision) costs nothing.
- Rows are a small grid: the layer name on top, the name field with move and remove buttons, and the value under them, so the panel stays usable at the narrow width of the right column.
- `Dock.home` opens Essential Graphics beside Effects & Presets (the tallest right-hand group in the built-in workspaces) instead of the first right-hand group, which is Info's short strip.
- Loading a plug-in emits the frontend command `effects.refresh`: the context drops its effect catalogue and Effects & Presets re-reads it if it was ever shown; the engine service drops its cached catalogue whenever an `effect.plugins.*` command runs.

## Template gallery and the Project panel (0.24.0)

- `ui/templates.ts` builds its dialog once and keys the cards on the template id with `patchList`; each card's poster box keeps the 16:9 ratio of the 256 by 144 canvas inside it, so the grid has its final size before any thumbnail arrives. Thumbnails come one at a time from `templates.thumbnail` and are painted into the canvas that is already there; a newer listing (`pass`) stops an older one painting. After Save as Template the painted set is cleared, so an overwritten template repaints over its old picture rather than blanking first.
- `comp.revealInProject` sends `uiAction` `revealItem` with the folders to open; the Project panel adds them to its open set, patches its rows and scrolls the item into view on the next frame. The item context menu gained Duplicate, Label, Remember and Apply Interpretation, the Replace Footage submenu and Reveal in Finder; all of them are engine commands.
- The status bar's revision text briefly shows the auto-save file name when the engine reports one; the next state change writes the revision again.

## Footage panel, Media Browser and the tutorial coach (0.25.0)

- The Footage panel and Media Browser replace the generated command panels of the same ids, so their registration rows were removed from `COMMAND_PANELS` (the dock keeps the last registration). The dock opens the Media Browser beside the Project panel and the Footage panel beside the Composition viewer, where their content has room.
- Footage frames come from `/api/thumb/<item>?time=` into one `img` swapped with `swapMedia` on the next animation frame while scrubbing, inside a stage whose size never depends on the image; the in and out band is positioned by style, and the panel changes only text and those two styles as marks move (verified under throttling: the stage box unchanged, no layout shift).
- The Media Browser keys rows on the path with `patchList`; selecting a row toggles a class on the existing rows only. Folder changes repaint through the same list.
- The tutorial coach is one card built on first use in the overlay root at `--z-companion` (above the home screen, below dialogs) and updated in place from the engine's `learn.update` event; the step's target is outlined by adding a class to an element found by automation id (`panel.<id>` for panels), removed when the step moves on.

## Modal dialogs, extension panels and the Extended Viewer (0.28.0)

- A modal ScriptUI window is the palette's window element with `is-modal`, plus a scrim node appended to the overlay root just before it; closing removes both, so nothing else in the shell repaints.
- Extension panels are floating windows from `ExtensionHost`, one per extension id; opening an id already open focuses it, and closing removes the window and its iframe. Messages from a frame are trusted only when `event.source` is that frame's window; `csi-eval` goes to the engine and the string result goes back with the request id.
- The Extended Viewer is `?extended=1` in a named popup: `main.ts` branches before the shell mounts, so the popup never builds the editor. It draws into one canvas sized to the window and letterboxes the frame; the frame stays until the next arrives, so scrubbing never shows black. On `view.extendedViewer {open: false}` both the opener and the popup itself close it, since a browser may not schedule a background opener promptly while the popup has focus. In a headless test, wait for the popup's close event; `is_closed()` read right after the command reports late.

## Boot ground

- The critical style paints only `html` (`#0a0a0a`, then the boot script's profile ground); `body` is transparent until `tokens.css` gives it `--bg-primary`. Painting `body` too showed `#0a0a0a` for the first frames before the Studio ground `#111111`.

## formvfx Manual (0.44.0)

- `app/app.ts` Help menu: formvfx Manual runs `help.docs {page: manual}` beside formvfx Help, so the manual opens wherever the help pages open (the browser, or the desktop shell's opener). The label goes through the same run-time translation as every menu label.
- 0.44.1: the home screen's line said 300 effects since 0.23; it says 306 now. The line is its own translation key, so the key and the value change together in each of the 23 base tables (es-MX and fr-CA fall back to es and fr). A count in a translated sentence goes stale with every effect added; the agents reference (`effects.md`) is the source to check against.

## Chat, Ask Claude Code and languages (0.30.0)

- `panels/chat.ts` (`ChatPanel`, dock id `chat`): messages patched keyed by id with `patchList`; a `delta` event writes only that message's `.fx-chat-text` node; tool chips are a nested keyed list; the composer, Stop and the usage line are fixed rows of the panel grid so nothing shifts as a reply streams. The scroll follows only when the person is already near the bottom. `context()` sends the active comp, selection and focused panel with each message. Open in Claude Code calls `TerminalPanel.launch('claude', undefined, session)`, which resumes the same conversation in the PTY.
- `panels/terminal.ts`: `launch('claude', prompt?, resume?)` reconnects the socket with `agent=claude`; while that session lives (`claudeLive`), a new prompt is typed into it rather than starting another. The Ask Claude Code row is a fixed 36 px grid row (`.fx-term` rows `34px 1fr 36px auto`).
- `app/app.ts`: dock panel `chat`; Window > Start Claude Code and Chat with Claude; the title bar Agent menu gains Chat with Claude; a capture-phase keydown handles Mod+J (Terminal), Shift+Mod+J (Claude Code), Alt+Mod+J (Chat) before xterm can take the keys.
- `ui/i18n.ts` and `ui/i18n/langs.ts`: formvis's design. Tables are `ui/i18n/tables/<code>.json`, keyed by the English text, loaded with `import.meta.glob` so each language is its own chunk fetched when chosen. `main.ts` awaits `startLanguage()` before `startApp()`, so the first paint is already in the saved language, then `startPageTranslator()`: a MutationObserver (runs before paint) that patches text nodes and `title`, `aria-label` and `placeholder` in place, keeping each node's English in a WeakMap so switching back restores it. A switch never reloads or rebuilds. Text the person owns is skipped (`SKIP`: inputs, xterm, chat text, layer, item, comp tab, footage, Media Browser, Render Queue and template names, the flowchart labels). The choice is `localStorage.formvfx_lang`. Settings > Interface > Language (`ui/prefs.ts`), the select marked `data-no-i18n` so each language keeps its own name.
- The 2130 keys were gathered from the interface source, the engine's command labels and menu tree and the effect catalogue; 25 tables (`es-MX` and `fr-CA` keep only what differs from `es` and `fr`). A string added later shows in English until its tables gain it.

## Run-time labels, Color Scopes and Progress panels (0.31.0)

- `ui/i18n/tables/more/<code>.json`: 1125 strings the running app shows that the source scan missed (Settings page names, workspace names, effect parameter options, tooltips), harvested from the engine's menu tree, preference pages, command and effect catalogues and a headless walk of every menu, Settings page and workspace. `load()` merges `more` under the first table (`{ ...more, ...tables }`), so a key in both keeps the first table's wording.
- `panels/scopes.ts` `ColorScopesPanel` (dock id `colorScopes`, in place of its generated command panel): `scopes.analyze` at 256 columns, 128 levels and a 128 vectorscope, requested on state changes keyed by revision, comp and time, one request in flight and the latest queued (latest wins), skipped during playback. All drawing is on one canvas that fills a stage the grid already holds; the stats line is one `setText`. Waveform and parade are density images (square-root weighting), the vectorscope has a graticule and the six colour targets, the histogram draws R, G, B and luma areas.
- `.fx-scopes-empty[hidden]` must be restated: the element's `display: grid` otherwise beats the `hidden` attribute and the message showed over a live scope.
- `panels/learn.ts` `LearnPanel` (dock id `learn`, 0.32.0): the tutorials from `learn.list` as keyed rows (title, minutes and steps, summary; the running one marked), and the active tutorial (title, step dots, step title and text, Close, Back, Show Me, Next through `learn.step` and `learn.stop`). It listens to the same `frontend` `learn.update` events the coach card does, so it never polls. Its classes are `fx-lp-*` because the floating coach card already owns `fx-learn*`: a first cut reused `.fx-learn` and restyled the card. While the panel is shown, `body.fx-learn-docked` hides the card, so one tutorial is not shown twice. The panel scrolls as one column so it reads in a short dock slot.
- `panels/tracker-controls.ts` (0.32.0): a 3 px analysis meter under the status line, its space always held, its fill width written from `track.status` progress only when it changes.
- `ui/native-menu.ts` (0.33.0): in the desktop app on macOS (`wantsNativeMenus`: `__TAURI_INTERNALS__` and a Mac platform), the system menu bar is built with `@tauri-apps/api/menu` from the same `menu.titles` and `menu.bar` the in-window bar uses, plus the window's own `MenuExtras` (Window: Terminal, Claude Code, Chat; Help), labels through `t()`, checked items as `CheckMenuItem`, an application menu first (About, Settings Cmd+,, Hide, Hide Others, Show All, Quit). Items run through `ctx.invoke`, as the in-window bar's do. `html.has-native-menus` hides the in-window bar (the rule is in the formvis `shell.css`). It rebuilds 600 ms after a revision settles and when the engine reconnects; a failed build removes the class so the in-window bar comes back. Only shortcuts with Cmd or Ctrl become accelerators; the text-editing keys (Cmd+C, V, X, A, Z, Shift+Z) and macOS's own (Cmd+H, Cmd+Alt+H, Cmd+Q, Cmd+M) are left off so fields keep native editing and the system items keep their keys. `owned` holds the accelerated combos in `comboOf` order (`normalizeCombo`), and `Keys.down` and the Mod+J handler return early for them, so a shortcut never runs twice whether or not the webview also sees the key. Not run on a Mac here: checked with the type check, the build, the accelerator conversion in scratch and the browser build unchanged.
- `panels/flowchart.ts` (0.34.0, the node editor): the panel had been reading `label`, `depth` and `[from, to]` pairs while the engine sends `name` and `{from, to, kind?}`, so since the engine took over the payload every node rendered empty and drawing the edges threw ("for is not iterable"). `normalize()` now maps the engine's payload: `label` from `name`, depth by a breadth-first walk from the root comp along flow edges only. Columns run from sources on the left to the comp on the right (`maxDepth - depth`). Layer nodes carry their effects on a second line when Effects is on (all nodes 50 px then, `world.has-fx`) and two ports, `link` (parent) and `mask` (track matte). Dragging a port draws one reused dashed `.fx-flow-wire` path, lights the layer under the pointer (`is-target`, same comp only), and on release runs `layer.setParent` or `layer.setTrackMatte` (alpha), each one undo step; the next revision redraws. Parent edges are dashed accent arcs on the right side, matte edges `--fx-flow-matte` arcs on the left. Each has a 12 px transparent hit path and a `<title>`; clicking opens Remove Parent, or the four matte kinds plus Remove Track Matte. Right-click on a node: Open Composition, Reveal, Effect Controls, Remove Parent, Remove Track Matte. Delete is not bound in the panel, because the global key handler turns it into `edit.clear` on the selected layers.
- Preview (0.35.0). `engine/playback.ts`: Cache Frames When Idle (Composition > Preview, `localStorage.formvfx_cache_idle`, on unless turned off) starts 2 s after the last state change, while not playing and the tab is visible: it asks the viewer socket for every uncached work-area frame from the current time onward, then the start, at the playback size, so a later Space plays from the cache. An edit cancels the idle range before purging, so a frame rendered for the old revision is never kept. Viewer requests still win on the server (latest first), so scrubbing during an idle fill stays live.
- The RAM cache bar: `panels/timeline.ts` `drawRuler` draws a 3 px `--fx-cache` strip along the ruler's foot under each cached frame; it redraws on Playback `state` events folded into one animation frame.
- Bitmap ownership: the viewer shows cached bitmaps without copying them, so `Playback.lend` marks the one on screen and `release` closes it once the viewer moves on and the cache no longer holds it; `purge` and eviction never close the lent one. Before this, the viewer closed whatever it had shown when the next frame came, which closed cache bitmaps after a playback (replays then drew detached images), and a purge closed the frame on screen ("The image source is detached").
- `panels/viewer.ts`: while a pointer is down on the time ruler, the timeline tracks or the viewer stage (`holding`), a requested time already in the RAM cache is shown from it with no request, and Fast Previews > Adaptive Resolution (`viewer.fast_previews == 'adaptive'`, Auto resolution only) caps the request scale at a quarter (`ADAPTIVE_LIMIT`). Pointer up forces one request at the normal scale.
- `panels/dynamic-link.ts` `DynamicLinkPanel` (0.36.0, dock id `dynamicLink`, Window > Dynamic Link): polls `GET /api/link/status` every 2 s while visible; served projects and recent requests as keyed rows (key `time:kind`), relinked rows in the accent colour with "relinked from <old path>", errors in red with the message; Export Link for Active Comp calls `link.export`. The explanatory note is two spans, because the page translator leaves text over 240 characters alone.
- `panels/flowchart.ts` effects as nodes (0.37.0): with Effects on, `normalize()` turns each layer's `fx` list into effect nodes `f<layer>:<effect uid>` chained in render order (the source flows into the first, the last into the layer), so effects sit between a layer's source and the layer; the layer node's effects line is no longer used, and `NODE_H_FX` and `has-fx` went with it. `fxref` edges (an effect's layer parameter, such as Displacement Map Layer) are retargeted to the effect node and drawn as dashed `--fx-flow-ref` curves. An effect node's `ref` port (shown only when it has layer parameters) wires the parameter by `prop.set` with the target layer, with a menu to choose when there are several; clicking the link removes it (value null). Dragging an effect node onto another effect of the same layer runs `effect.reorder` to that position (`startMove`, `moveNode`, `endMove`: the node follows the pointer by an extra transform and snaps back; the redraw after the command places it). Right-click: Effect Enabled, Move Earlier, Move Later, Duplicate Effect, Remove Effect; on a layer, Add Effect with the catalogue by category (`effects.catalog`, cached, Obsolete left out). Columns are ordered from the comp outward by the rows of the nodes each one flows into, so chains do not cross; reordering a column moves the same elements (a MutationObserver sees moves, not rebuilds).
- `ProgressPanel` (dock id `progress`): polls `jobs.list` every 500 ms while jobs run, 1.5 s when idle, only while the panel is visible; rows keyed by job id with a fixed 22 px plus 4 px grid, the bar width written only when it changes, Cancel per job and Cancel All through `jobs.cancel`.

## Terminal dock, Chat and everyday use (0.46.0)

- `ui/terminal-dock.ts` and `ui/chat-pane.ts` follow the family's terminal dock: a grid row `tdock` between `.fx-main` and the status bar, hidden by default, Cmd or Ctrl+J toggles it, height in `localStorage` `formvfx.termdock.h`, top-edge resize; the panel dock above shrinks through `Dock.resized()`, so nothing overlaps or jumps. Tabs per session id over `WS /api/terminal/{id}/ws`; the server replays scrollback, so each connect resets xterm first. The old Terminal and Chat dock panels are gone; `window.panel` terminal and chat route to the dock.
- `ui/markdown.ts` `MarkdownStream` renders Chat replies incrementally (append-only nodes per block). On load, a reply still running is left open, never closed and re-begun, so it shows once.
- Icons `agent`, `agentChat`, `aiChip`, `terminal`, `star`, `starFill` and `drive` are drawn exactly as the family's; the sparkle glyph is removed and `setup/lint_text.py` fails on the word in any source file.
- Everyday use: plain tooltips with real shortcuts on every icon button in the Timeline, viewer, Effect Controls, Effects & Presets and Project; empty states that toggle `hidden` on nodes made once (no rebuild); double-click and Enter apply an effect to the selected layers, skipping layers that already have it; the viewer fits a newly opened composition. Styles in `styles/ux-timeline.css`, `ux-panels.css`, `ux-viewer.css`, linked from `index.html` after `vfx.css`.
- `Essentials` workspace (Project, Effect Controls, the viewer, Effects & Presets, Preview, Character, Timeline) is the first-run default; saved layouts keep theirs.
- New strings translate through `i18n/tables/everyday/<lang>.json`, merged under the base and `more/` tables in `load()`.

## App icon: a keyframe on a motion path (0.47.0)

- app/app.ts brandMark, public/favicon.svg, public/splash.html, src-tauri/icons/*, assets/formvfx_icon*.png: the flat orange keyframe diamond with two speed lines keeps its idea and moves into the redrawn Form family. A glossy hollow keyframe diamond in the family paint (blue, violet, pink, amber) with a darker extruded edge travels up a dotted motion path, three motion-blurred ghost frames fade back along the path behind it, and a white Bezier handle runs through the keyframe as in the Graph Editor. Family tile with bloom, rim and drop shadow; the group is centred on the keyframe rather than on its bounding box, because the faint trail made a geometric centre look high. The macOS .icns uses the 824 px tile inside a 1024 canvas with a 100 px margin; .ico, the PNGs and the Square*Logo set stay full bleed. One design at every size and in brandMark, the favicon and the splash. brandMark keeps the markup in BRAND_MARK with {p} and {size} placeholders (not template expressions, which would run at module load) and prefixes the ids per copy so several marks on a page do not share gradients. assets/icon_src/ regenerates every file.
- Landed by hand from the feat/app-icon-redesign bundle (f2c35cc), not applied. One correction against it: the inline copies had lost the bloom rect's `width="1024" height="1024"` (gen.py has them), so the bloom never painted in brandMark, the favicon or the splash; restored in all three so they match the rendered PNGs.

## Splash card, concealed reveal and the logo image (0.48.0)

- public/splash.html is formvis's card (360 by 200, rounded 16 px, the icon at 72 px, the gradient bar, `window.formvfxSplashDone`); the old inline-SVG splash drew a flat tile. The main window stays at alpha 0 on macOS until the page calls `app_ready`, and the splash closes after 2.6 s from launch.
- ui/dom.ts `revealApp` extends the existing gate rather than adding a second one: two frames to `body.app-ready`, then one more frame to `invoke('app_ready')` in the desktop shell. The extended viewer window sets `app-ready` itself and never calls `app_ready`.
- index.html: `html, body` are `#0a0a0a` (body was transparent) so no lighter frame shows before `#app` is revealed; the logo is preloaded.
- app/app.ts `brandMark` is now `<img src="/formvfx-logo.png">` at the requested size with width and height set, so the title bar, Home and About marks match the owner's icon and nothing shifts; the per-copy gradient id table is gone with the inline SVG.
- The desktop shell asks macOS for an overlay title bar with the traffic lights centred in a 38 px row (`traffic_lights.rs`). The page still has its own 40 px title bar with no left inset or drag region for macOS, so on macOS the lights overlap the brand until a titlebar inset and `data-tauri-drag-region` are added.

## Splash page byte parity with formvis (0.53.2)

- public/splash.html now matches formvis's page exactly apart from the app name, the icon file and the done hook: the `img` rule lost its `user-select: none` and the tag its `draggable="false"`, which the reference does not carry (the splash window has no drag or selection to guard). The shell side (reveal.rs timing, window settings, macOS corner mask, `macOSPrivateApi`, capability, `app_ready` after `revealApp`) was already equivalent and is unchanged.

## Page side of the macOS overlay title bar (0.49.0)

- index.html adds `has-overlay-titlebar` to `<html>` in a small inline script before the theme boot (macOS inside the desktop app only; the page has no CSP, so inline is allowed), so the 38 px row exists from first paint and nothing jumps when the app mounts.
- styles/shell.css: under the class `--cv-titlebar-h` is 38 px (the `ROW` in `traffic_lights.rs`) and the title bar gets 78 px of left padding (14 px inset plus the three lights). Every row below hangs off that token, so the options row, dock and Home keep their place relative to the bar.
- app/app.ts puts `data-tauri-drag-region` on the title bar and on its empty parts (brand, menu host, document title, the tools container), never on a button, only under the class; Tauri toggles maximize on a double click of a drag region, so no page handler was added.
- src-tauri/capabilities/default.json gains `core:window:allow-start-dragging` and `core:window:allow-toggle-maximize` for the remote page.

## The family's 28 themes (0.49.0)

- ui/themes.ts THEMES and index.html theme-boot PROFILES and LIGHT: the theme choice is shared across the Form family (`nodemode_ui_settings`) and formvis offers 28 themes; formvfx had 15, so a theme picked in formvis such as Pro Dark or Soft Light fell back to Studio. The 13 missing profiles are added with formvis's values to both tables, which must stay equal. Checked in headless Chromium with the store set to pro-dark, soft-light and nineties: the right `--bg-primary` at the first script turn and after start, `theme-light` on the light ones.

## Home as formvis: nav, pages, hero, files browser (0.50.0)

- ui/home.ts `HomeScreen` and ui/home-files.ts `HomeFiles` replace the centred Home that lived in `App.buildHome`. The navigation column, pages built once and toggled with `hidden`, the greeting written into an empty reserved h1, the dashed hero, the outline size tiles and the grid or list browser follow formvis; the `cv-home*` and `cv-hf*` rules replace the old ones in styles/shell.css and `--radius-xl` joins tokens.css. Home keeps `calc(var(--z-menu) - 1)` so menus and dialogs open above it.
- Hero and tiles are formvfx's own: composition presets (HD, 4K, 720p, Cinema 2K, square, 4:5, story, banner) call `comp.new` with name, size and frame rate. The old Home's actions stay as Create items with the same `home.*` automation ids (template, tutorial, import, demo project, agent).
- Recent has no engine listing, so it reads the File menu's Open Recent submenu through the read-only `menu.bar` call and opens a row with `file.openRecent {index}`. That gives file names only: no size, date or thumbnail, and no per-row remove (the engine only has `file.clearRecent`, offered on the Recent page). Projects has no library in the engine, so it stays an empty list with its own empty text.
- Show rules: the document is open when the state has items or a composition. Home shows at launch before the first state arrives (autoShowHome, default on) so it is in place before the reveal, returns on last close only with homeOnLastClose (default off), hides when a project opens or content is added, and the brand button, Escape and Back to Composition work as in formvis. Both prefs are frontend only, in localStorage `formvfx.homePrefs`, set in Preferences > Interface > Home; browser prefs are under `formvfx.home`.
- Not ported: the window-level file drop overlay (formvfx has no window drop handler to share) and the Outputs page.

## The formvis Preferences dialog · _v0.51.0 (ui/prefs.ts, ui/icons.ts pf icons, styles/vfx.css fx-prefs, tokens.css --shadow-ink)

- Preferences is the formvis shell: floating left rail of section tabs (collapse state in `formvfx.prefsRailCollapsed`), one scrolling pane of foldable cards, scroll spy, SVG wire and port to the header, bordered close button, Done footer. The dialog, rail, cards and wire are built once on first open; later opens only patch values and hide or show sections.
- The engine's `prefs.pages` pages keep every row, key and stored value. Each page is one group inside the card it belongs to: general and startup in General, project, import and export in File Handling, type in Type, disk in History & Cache, memory and video in Performance (with the multi-frame and GPU rows), grids in Guides & Grid, scripting in Plugins, composition and previews in Composition, and Audio, 3D, Roto Brush, Face Tracking and Labels keep their own cards because formvis has no equivalent. A group is rebuilt only when its row shape changes; otherwise its controls are patched (a focused input is left alone). Cards with no page (engine absent) stay hidden, except General and Interface.
- Language, Theme and Accent are in Interface; the Home choices moved to General as formvis has them under Startup. General adds Reset All Preferences: after a confirm it clears every `formvfx.` key, the theme key and `formvfx_lang`, then reloads. Engine-held settings and projects are not touched. No data folder row: formvfx has no capabilities endpoint for it.
- The pf-style icons for the six new sections are drawn in the same 24-unit stroke style. New strings are English only until the next translation pass. The gear and Mod+, open at General; Preferences > a page scrolls to that page's card.

## Feature names in the interface (0.51.3)

- Labels only, per the owner's approved renames: the Template Controls panel (dock id `essential`, `EssentialGraphicsPanel`), the Live Link panel (`dynamicLink`, `DynamicLinkPanel`) and Window menu item, Export Live Link Clip and its toast, the Selection-Aware-Fill panel (`contentAwareFill`), the Roto Paint tool (`roto`), the Tracker panel's Wrap Stabilize button (`track.warpStabilizer`) and the Roto Paint Settings card (the `SECTIONS` label and `SECTION_OF` stay in step, since one looks up the other by name). The essential panel's hint text says Primary Properties and Add Property to Template Controls.
- Every key that carried an old name was renamed in place in the 25 main tables and the `more` tables, with new translations that use each language's own words instead of the other vendor's localized feature names; `everyday` held none.

## Vite 8.3.5 clears the dev server advisories (0.51.7)

- Family rule from `FAMILY_DEV_PLAN.md` v0.4.x Phase 2b (formai_dev sidecar): every frontend installs with zero `npm audit` findings. Vite 8.3.0 carries a `launch-editor` with two command-injection advisories in the dev server (ledger FB-004); 8.3.5 clears them. The pin stays exact (`"vite": "8.3.5"`). Dev dependency only, nothing in the shipped bundle changed.
- Verified: `npm install --no-fund` then `npm audit` reports 0 vulnerabilities; `npm run typecheck` passes; `vite build` completes into a directory outside the repo; the dev server started on localhost, answered 200 and printed no Network address. The window was not opened.

## Home Recent slot and the splash keep their box (0.52.3, ledger FB-140)

- Wrong: the Home Start page's compact files list (`.cv-hf.is-compact`) was empty until the first `home` listing answered, then grew by its empty message or its cards, pushing the New composition section down (layout shift 0.023 under 4x CPU and a slow network). The splash centred the logo together with the line and bar under it, so a paint that landed after the logo and before the rest centred the logo alone and it jumped when the rest arrived.
- Changed: `.cv-hf.is-compact` reserves 200 px, enough for the empty message, so the slot has its box from first paint. The splash stack is now a fixed size (the line has a 16 px height) placed with a fixed top padding of `50vh - 63.5px` instead of being centred as its children arrive. A populated list taller than 200 px still grows the slot once when the listing answers.
- Verified: the window smoke (F7) reported 2.30e-2 on `SECTION.cv-home-section` before and 0 after; the splash streamed up to the logo, then 1 s later the rest, measured 1.05e-4 before and 0 after.

## Effects & Presets draws once (0.52.3, ledger FB-141)

- Wrong: the panel asked for the effect list and the text preset library separately and rendered after each answer, so the Animation Presets row was inserted above the category rows when the second answer landed and moved them (8.3e-4 on five `.fx-efx-cat` rows).
- Changed: `shown()` waits for both answers (a failed preset library counts as empty) and renders once.
- Verified: the window smoke named the five category rows before and reported 0 for them after.

## Title bar document name and timecode start filled (0.52.3, ledger FB-142)

- Wrong: the centred document title was empty until the first `history` event and then gained its name (4.5e-4), and the Timeline's timecode button was empty until the first state, so the search box beside it moved 100 px right (4.0e-4).
- Changed: the markup starts with `Untitled Project` and `0:00:00:00`, the same text the code sets when there is no project, so the first event changes nothing.
- Verified: the window smoke named `DIV.fx-doc-title` and then `INPUT.cv-input` (the Timeline search, 37 px to 139 px) before; after both, three runs pass with shift 0.

## The About box names NodeAgentc, Inc. and links the licence (0.52.6)

- The launch punch list (2026-11-03): the About of a downloaded app says NodeAgentc, Inc., not nodemode-ai, and lists the licence. The head line in `app.ts` `about()` reads "Version x · Apache-2.0 · NodeAgentc, Inc." and a note under the NOTICE line carries the copyright and links the LICENSE file on GitHub (`nodemode-dev/formvfx/blob/main/LICENSE`) with `target="_blank"`, the path the GitHub and Report an Issue menu items already take through `window.open`.
- The bundle (`src-tauri/tauri.conf.json`) names the publisher, carries the SPDX id in its copyright line, and sets `license` and `licenseFile`; `src-tauri/Cargo.toml` `authors` is the company (the .deb's Maintainer; tauri-build writes `CompanyName` from `bundle.publisher`).
- Verified: the JSON parses; `python3 setup/lint_text.py .` passes. No desktop build was run.

## The window names FormVFX, and its links go to nodemode-dev (0.52.8)

- The launch sweep (2026-11-04): `productName` is FormVFX, but the title bar brand, the status bar version, the Help menu (Manual, GitHub, About), the native app menu (`NativeMenus` takes the app name for its first menu and its About item) and the About box still said "formvfx". They now say FormVFX. Identifiers, MIME types, storage keys, log prefixes, file paths and the `formvfx` command keep the lower-case name. The translation tables are keyed by the English text, so the two changed keys ("About FormVFX" and the About paragraph) are renamed in every table under `ui/i18n/tables`, with the app names in their values capitalised the same way; "Hide formvfx" and "Quit formvfx" stay, because the native menu takes those items from the system.
- Help > FormVFX on GitHub and Report an Issue opened `nodemode-ai/formvfx`, which moved to `nodemode-dev/formVFX`; they and the About box's LICENSE link name the new home. The engine's `help.docs` (`native/fvx-core/src/engine/cmd/help.rs`) builds its page links from the same base and follows.
- `src-tauri/tauri.conf.json` names the update feed in the download store, `https://dl.formai.studio/formvfx/updates/latest.json`, instead of the `formvfx-updates` release on formcompiler, which is private. formcompiler already writes this endpoint into its builds from `FORMCOMPILER_PUBLIC_BASE` (`scripts/tauri_config.py`), so released copies do not change; the file now says what they read.

## A browser demo reuses these files (0.53.0)

- `demo/` builds from `frontend/src/styles/*`, `ui/icons.ts`, `ui/icons-vfx.ts`, `ui/themes.ts`, `ui/dom.ts`, `ui/toast.ts`, `ui/popup.ts`, `ui/dialogs.ts`, `engine/time.ts` and `version.ts` by relative import and uses this folder's Vite and TypeScript. Nothing here changed for it; renaming or moving one of those files means rebuilding the demo (`node demo/build.mjs`). Its reasoning is in `demo/HASHOUT_LOG.md`.

## The Form extension host (0.54.0)

- `formext/host-bridge.ts` is the Form Extension Contract kit's host bridge, vendored unchanged (NOTICE row); never edit it, wrap it. It exports a class also named `ExtensionHost`, so it is imported as `Bridge` in `formext/host.ts`; `ui/extensions.ts` keeps the CEP panels' own `ExtensionHost`.
- `formext/host.ts` (`FormExtHost`) owns the list from `GET /api/extensions`, polls it every 2 s while the window has focus with `?since=<stamp>` (the engine answers `unchanged` without resolving), and `?reload=1` on Reload Extensions. Rows are diffed by their JSON; only a changed or removed extension retires its frames, and an open dock panel of a changed extension is remounted in its own element so the dock layout does not move.
- Handlers: `readDocument` (`summary` from the store's `ui.state` with no engine trip; `project`, `comp`, `layers` and `selection` through query commands), `applyDocument` as one `command.batch` with the extension's label (one History step, atomic), `run` as one `command.execute`, `commands` from `ctx.specs`. A denylist (namespaces and ids in `host.ts`) keeps extensions off commands that read or write files by path, reach the network, load native plug-ins, run scripts or change the app; `files.open` and `files.save` go through `pickFiles` (the system dialog in Tauri, the in-app browser otherwise), reading with `/api/fs/file` and writing with `POST /api/extensions/save`. No `net.fetch` handler, so it answers -32003.
- Events: `document.changed` when the store's revision moves, `selection.changed` on the store's `selection` event, `time.changed` on `time` (not while playing), `comp.changed` when `activeComp` changes. Theme tokens map `--bg --panel --text --muted --accent --border --radius` onto `--bg-primary --bg-secondary --text-primary --text-secondary --accent-color --border-color --radius`; `nm:ui-settings-changed` resends them.
- A dock iframe reloads whenever the dock re-parents its panel element (undock, redock, a tab moved to another group); `ExtensionDockPanel` counts `load` events and sends `ext.activate` again after the first, because the bridge resolves its hello promise only once.
- The Extensions menu is window-owned: `MenuExtras.own` (title, the engine title to sit before, entries) is merged into the engine titles by `withOwnMenus` in the same pass in `MenuBar.loadTitles` and `NativeMenus.build`, so the button appears with the others and never shifts them later. Changes to the list reschedule the native menu.
- `panels/extensions.ts` builds its rows with `patchList` keyed by extension id and patches chips, state and actions in place; the empty state stays hidden until the first list arrives, so a reload never flashes it. The "Also extending FormVFX" section lists the CEP panels (`extensions.list`) and effect plug-ins (`effect.plugins.list`).
- Agents: `App.uiRequest` answers `what: "extensions.list"` and `"extensions.command"` from the engine's `formext.list` and `formext.command`; the extension's own consent dialog decides in the window.
- Contract update (07:47 lead resolution, kit re-vendored): consent comes before any frame exists. `openPanel` returns without opening on Not Now, and `ExtensionDockPanel` mounts only when the extension is granted, so a dock panel shown some other way (a saved layout, an agent's `ui panel`) stays empty until it is opened from the Extensions panel or menu. Headless commands go through the kit's `runCommand`, whose 120 s clock now counts only idle time. `document.read { what: "file" }` returns the `project.json` RPC as base64. On a reload, rows already shown keep their order and new extensions are appended, so nothing below a new row moves.
- A `dialog` panel goes through the kit's `open()` (consent, then mount); its Dialog is built only once a frame exists, so Not Now leaves no empty dialog behind. A dock panel cannot wait inside the dock's synchronous factory, so `openPanel` asks with `ensureConsent` before `dock.show`, which is the same order.
- `#toast-root` is a zero-height strip across the window anchored above the status bar, its toasts stacked upward from that edge and centred by `align-items`. A centred container that shrank (a long toast leaving beside a short one, such as Reload Extensions' notice) moved its own box and counted as a layout shift; the strip never moves, and the newest toast at the bottom stays put while older ones leave above it.

## The demos open in the window (0.55.0)

- Start has a Demos section (one card per browser demo, `data-cmd="demo:<id>"`, `data-automation-id="home.demo.<id>"`) and Help a Demos submenu (`help.demos`, `help.demo.<id>`) in the window-owned Help extras, so the native menu gets it from the same entries. Agents run `help.openDemo {demo}`; the engine only sends the frontend event and the window does the work.
- `app/demos.ts` rebuilds each demo with engine commands, not with the browser demos' TypeScript model, which the real engine cannot load: the media from `public/demos/<id>/` (written from the demo packs by `scripts/extract_demo_media.mjs`) is copied in with `/api/fs/upload`, then `file.newProject`, `file.import` and one `engine.batch` (atomic false, so a bad step is logged with its index instead of throwing the whole demo away). Steps refer to layers as `$N.layer`. Coastline is 159 steps, Keying Lab 847 (the 240-frame track is written as position keys on the screen insert and the tracked point, and as counter-motion on the stabilized layer; the roto path is 11 keys of 100 vertices) and Spring Architecture Week 143.
- Effect parameters are set by index (`effects/#N/param`), because a display name like Hue/Saturation splits the path. `keys.selectAll` needs the comp's layers passed; with none it selects nothing and Easy Ease refuses.
- A dirty project asks first with `askSaveChanges`; the demo is always a new unsaved project. A second upload of the same file is renamed by the engine service (`dusk-shore 1.webm`), so `project.rename` gives the item its file name back.

## Dock z-indexes as tokens (0.55.1)

- `.cv-dock-split`, `.cv-props` (open properties column) and `.cv-props-resize` in `panels.css` carried raw z-index 2, 4 and 5, against the tokens.css rule that every z-index is a `var(--z-*)`. They now read `--z-dock-split`, `--z-props` and `--z-props-resize`, declared beside `--z-base` in `tokens.css` with the same numbers, so stacking is unchanged.

## Maximized panel cleared when its group goes (0.55.2)

- Kind: fix. Logged: v0.55.2 · 2026-11-10. Refers to `ui/dock.ts` (`applyLayout`, `close`, `move`).
- What was wrong: with a panel maximized (backtick), switching workspace, Reset Workspace, or closing or undocking the last panel of the maximized group removed that group but left `this.maximized` pointing at it and `is-maximized` on the dock, so `.fx-dock.is-maximized .fx-group:not(.is-max)` hid every group and the dock showed empty until the backtick was pressed twice.
- What changed: `applyLayout` clears `maximized` and the dock's `is-maximized` class before it removes the groups; `close` and `move` do the same when the group they remove is the maximized one. Only the dock's class changes; no group is rebuilt.
- Checked: `tsc --noEmit` clean. Not run in a browser.

## Timeline in and out trims are absolute from the drag start (0.55.2)

- Kind: fix. Logged: v0.55.2 · 2026-11-10. Refers to `panels/timeline.ts` (`tracksDown`, `dragMove`, the `bar` drag).
- What was wrong: dragging a layer bar's in or out edge sent `row.in + step` (or `row.out + step`), where `step` is only the change since the last pointer move but `row` comes from the store, which has not yet pulled the previous `layer.timing`. On a fast drag two moves before one pull sent the same value, so increments were lost and the edge ended frames short of the pointer.
- What changed: the `bar` drag records the layer's `in0` and `out0` at pointerdown, and each move sends `snapTime(in0 + total)` or `snapTime(out0 + total)`, absolute from the drag start like the work area drag. The `move` mode still sends a relative `delta`, which the engine applies in order.
- Checked: `tsc --noEmit` clean. Not run in a browser.

## One audio stream per playback (0.55.2)

- Kind: fix. Logged: v0.55.2 · 2026-11-10. Refers to `engine/playback.ts` (`startAudio`, `stopAudio`).
- What was wrong: `startAudio` checked only `this.playing` after its awaits. Stopping and starting playback again before the first `/api/audio` reply arrived (up to 120 s of float stereo, which can take a second or more), or a loop wrap while a fetch was pending, let both fetches start a source; `this.source` kept only the second, so the first played on after stop, out of sync with the picture.
- What changed: an `audioGen` counter. `startAudio` takes a new number at its start and returns after the fetch and after `decodeAudioData` unless it is still the latest request and playback is on; `stopAudio` bumps the counter, so a fetch still in flight never starts a source.
- Checked: `tsc --noEmit` clean. Not run in a browser.

## RAM preview drops frames decoded across a purge (0.55.2)

- Kind: fix. Logged: v0.55.2 · 2026-11-10. Refers to `engine/playback.ts` (`keep`, `purge`).
- What was wrong: `keep` checked the range id before `await createImageBitmap` and nothing after it, so a frame that was being decoded when an edit purged the cache was written into the fresh cache under the new revision, and `idleFill` then treated that time as cached and played the old picture until the next edit.
- What changed: `purge` bumps a `cacheGen` counter whenever it clears the cache; `keep` remembers the counter before the await and closes the bitmap and returns if it moved.
- Left open: range frames rendered before an edit that are still arriving during playback (the range is not cancelled while playing) are still cached. Dropping frames whose header `rev` differs from `cacheRev` would close that, but `cacheRev` is sometimes set from the store's revision, which can lag the `changed` event, and a wrong comparison would stop playback filling its cache; that half waits for a check in the app.
- Checked: `tsc --noEmit` clean. Not run in a browser.

## Wheel zoom keeps the point under the pointer at any pixel aspect (0.55.2)

- Kind: fix. Logged: v0.55.2 · 2026-11-10. Refers to `panels/viewer.ts` (`setZoom`).
- What was wrong: the pan correction after a zoom about a point used `(after[0] - before[0]) * zoom`, but `toComp` divides x by `zoom * pixelAspect`. In a comp with non-square pixels (anamorphic 2.0, D1 0.91) the point under the pointer slid sideways on every wheel step.
- What changed: the x correction is also multiplied by the comp's pixel aspect (1 when unset); y is unchanged.
- Checked: a scratch script with the viewer's `origin` and `toComp` maths (pixel aspect 2, zoom 0.25 to 0.5 about (800, 100)) gives the same comp point before and after; `tsc --noEmit` clean. Not run in a browser.

## The dev proxy follows FORMVFX_PORT (0.55.2)

- Kind: fix. Logged: v0.55.2 · 2026-11-10. Refers to `vite.config.ts` (`BACKEND_PORT`).
- What was wrong: `boot_backend` suggests `FORMVFX_PORT=8251` when 8250 is taken, and the engine and `boot_all` follow it, but the Vite proxy for `/api` and `/mcp` was fixed at 8250, so the interface on 5250 talked to whatever still held 8250 or failed to connect.
- What changed: `BACKEND_PORT` is `Number(process.env.FORMVFX_PORT) || 8250`. The interface port, `strictPort` and `host: false` are unchanged.
- Checked: loaded the config with Vite's `loadConfigFromFile`: unset gives 8250, `FORMVFX_PORT=8251` gives 8251, a non-number falls back to 8250, `server.host` stays false. Not run as a full `./formvfx` boot.

## New floating panels open on top (0.55.2)

- Kind: fix. Logged: v0.55.2 · 2026-11-10. Refers to `ui/dock.ts` (`stackFloats`, `raise`, `undock`, `applyLayout`).
- What was wrong: float groups got a z-index only in `raise`, which returns early for the group already last. A panel undocked after another float had been raised (or floats restored by a workspace) had `auto`, so inside the isolated `.fx-float-layer` it painted under the raised floats it overlapped and seemed not to open until clicked.
- What changed: a private `stackFloats` numbers every float in list order, and `raise`, `undock` (after the new group joins the list) and `applyLayout` (after the floats are built) call it. The inline value is `calc(var(--z-base) + n)`, so the order stays on the layer scale instead of a raw number; it only orders floats inside the isolated float layer, which itself sits at `--z-companion`.
- Checked: `tsc --noEmit` clean; headless Chrome computes `calc(var(--z-base) + 3)` set inline to z-index 3. Not run in the app.

## The page sends the window key (0.56.0)

- Kind: fix. Logged: v0.56.0 · 2026-11-19. Refers to `engine/window-key.ts` (new), `main.ts`, `engine/client.ts` (`api`, `Client.connect`), `ui/terminal-dock.ts` (`connect`), the `/api/fs/upload` calls in `panels/viewer.ts`, `panels/project.ts` and `app/demos.ts`.
- What changed: the engine now asks every write for the window key (backend HASHOUT, 0.56.0). `loadWindowKey` runs once at boot beside `startLanguage`: it takes `window.__FORMVFX_WINDOW_KEY` (set by the desktop shell's initialization script) and deletes it, or else claims the key once from `POST /api/window/key` and keeps it in `sessionStorage` so a reload of the same tab still works. `api` adds `X-Formvfx-Window-Key` to every request, the three raw upload calls add `keyHeaders()`, the live socket sends `{"method": "window", "params": {"key"}}` in `onopen` (before the hello that flushes the outbox), and each terminal socket sends `{"type": "key"}` first. Nothing on screen changes. Reads (`/api/snapshot.png`, `/api/audio`, `/api/peaks`, `/api/fs/file`, the viewer socket) need no key.
- Checked: `tsc --noEmit` clean. The Vite dev server (port 21450, proxy to an engine without `fvx_core` on 21400) in headless Chrome: the page booted, `POST /api/window/key` answered 200 and the key went to `sessionStorage`, the first live-socket frame was the window claim and the engine counted one window; Cmd/Ctrl+J opened the dock and its Terminal tab, `POST /api/terminal/open` carried the key and answered 200, the terminal socket's first frame was the key, and `echo OK-$((40+2))` typed in the tab printed `OK-42`. After a reload the tab reattached with the stored key and showed the same lines. A second browser with no stored key got no key (the bootstrap answered 409) and its terminal socket was closed. Not run: the desktop window (the initialization-script path).

## A reload tries the kept window key first (0.56.0)

- Kind: fix. Logged: v0.56.0 · 2026-11-19. Refers to `src/engine/window-key.ts` (`loadWindowKey`, `stillWorks`) and `backend/app/routers/system.py` (`POST /api/window/check`).
- What was wrong: in development every load asked `POST /api/window/key` first and used the key kept in `sessionStorage` only when that was refused. The route answers once per engine start, so every reload was refused with 409 and the engine counted a second claim that never happened.
- What changed: the page takes the packaged global first, then the kept key, which it checks with `POST /api/window/check` (a route that does nothing and needs the key, so the guard answers 200 or 403); only when the kept key is missing or refused does it ask the bootstrap route. The check route is not on the open list: a request without the key is refused like any other write.
- Checked: engine on 24000, Vite on 24050, headless Chrome. Load: one bootstrap request (200) and a write from the page answered 200. Two reloads: no bootstrap request, one check (200) each, a write answered 200 each time, `secondWindowClaim` stayed false. After an engine restart the kept key was checked (403), the bootstrap answered 200 and a write answered 200.

## A changed agent permission is reported in the Agents panel (0.56.0)

- Kind: fix. Logged: v0.56.0 · 2026-11-19. Refers to `src/panels/agents.ts` (`load`, the `.fx-agents-allowed` line).
- What was wrong: when the stored Allow Always list is changed outside the app the engine ignores it and reports `sealBroken`, but the window showed nothing, so the person saw an empty list and no reason.
- What changed: while `sealBroken` is true the Permissions line, which already exists and is rewritten in place, starts with "The saved agent permission was changed outside FormVFX, so it is back to Ask." No element is added, so nothing moves. It goes away once the person allows again, because that rewrites the sealed list. English only: the translation tables are keyed by the English text and a new string shows in English until the next translation pass (see the i18n entry above).
- Checked: a stand-in file-backed keyring, a sealed list made through the consent gate, one name added to `agents.json` by hand, the engine and Vite started on it, the Agents panel opened in headless Chrome: the line showed the sentence followed by the usual policy text, one row high (16 px) in a 1440 pixel window. In a narrow panel the line wraps, as the policy text did before.

## AMOLED Black (0.56.0)

- Kind: feature. Logged: v0.56.0 · 2026-11-19. Refers to `src/ui/themes.ts` (`THEMES.amoled`, `ThemeProfile.oled`, `applyTheme`), `index.html` (the boot `OLED` table, the `amoled` row, the critical style), `src/styles/tokens.css`, `src/styles/vfx.css`, `src/panels/timeline.ts`, `src/panels/viewer.ts`.
- Why: a true-black theme for OLED screens, as FormTxt, FormVis and FormPDF have it. The token names are the formvis ones this app already uses, so the profile is the spec's table with `--grid-color` `#262626` and the accent left alone.
- The profile is in both tables, `THEMES` and the boot `PROFILES`, so a reload paints black on the first frame. `oled` makes `applyTheme` and the boot script set `data-oled` on `html`; `applyTheme` touches the attribute only when it changes. The picker in Preferences is built from `THEMES` and lists it with no new control.
- `:root[data-oled]` in `tokens.css` sets `--bg-hover` and `--border-soft` to 10% and 12% white, and `--surface-1` (a mix of two backgrounds, so a dark grey) to `--bg-primary` and `--line-0` (black on black) to `--border-color`. In `vfx.css` it sets `--fx-pasteboard` (the viewer surround, a hard-coded `#1b1a1e`) and `--fx-track-bg` (timeline and graph tracks, flow chart body, project thumbnail well, a hard-coded `#141316`) to `#000000`. Found by walking every element over 6000 square pixels in headless Chrome and listing the ones whose background was not black or clear. The viewer's image area is content and stays as the comp draws it. Node bodies use `--bg-node`, which the profile sets to `#000000`.
- The viewer pasteboard and the timeline ruler and tracks are canvases that read their colours when they draw, and nothing redrew them on a theme change, so after a live switch they kept the old colours until the next draw. Both panels now redraw on `nm:ui-settings-changed`. This changes the other themes too, in the right direction.
- Checked: engine and Vite dev server on loopback ports, headless Chrome 1440 by 900, 4x CPU throttle, 150 ms and 1.6 Mbit/s, cache off. Cold load and a hard reload with `amoled` saved: 14 screenshots each from the first commit on, every corner and the centre of the page `#000000` in all. Once ready, titlebar, options bar, status bar, home, project panel, dock groups, viewer surround, timeline layer list, tracks and ruler `#000000` at four corners and the centre. A live switch Studio Dark to AMOLED Black and back (1143 elements): none added, none removed, no box moved; every surface `#000000` after the switch. Not run: the desktop window, a real OLED screen, a loaded project (the native core is not built here, so the comp area itself was not seen).

## The boot table note no longer states a count (0.56.0)

- Kind: fix. Logged: v0.56.0 · 2026-11-18. Refers to `index.html` (the note above the `PROFILES` table).
- What was wrong: the note said the table matches `themes.ts` with "14 ids"; both lists hold 29 (read from `THEMES` and from the table, same names in the same order), so the number was false and would go stale at the next theme.
- What changed: the number is gone from the note. Nothing else.
- Checked: the ids of `THEMES` and of the `PROFILES` keys compared by a throwaway script: 29 and 29, equal.

## The terminal panel is the family's shared dock, module 2.1.0

- Kind: feature. Logged: after v0.56.0 · 2026-11-19. Refers to `src/dock/` (15 files copied byte for byte from FormVis commit 8bbdf61b, never edited here), `src/dock-adapter.ts`, `src/styles/dock-tokens.css`, `src/styles/shell.css`, `index.html`, `src/app/app.ts`.
- What changed: `ui/terminal-dock.ts` (the `TerminalDock` class, 501 lines) is gone; `app.ts` builds `new Dock(formvfxDock(...))` from `src/dock/dock.ts` and mounts it before the status bar. Everything FormVFX-specific is in the adapter: the engine's routes, the window key as the first socket message with `control: "binary"`, the Chat pane, the permission question.
- Storage: the panel framework already owns `formvfx.dock`, so the shared dock keeps its state under `formvfx.termdock`. The old key `formvfx.termdock.h` held a bare number; `oldHeight` in the adapter reads it once, the module writes the new key and removes the old one. The guide is new, so a moved layout still gets it.
- Chord: the module never toggles by itself (`isDockChord: () => false`). The capture listener in `app.ts` keeps all three chords (Mod+J, Shift+Mod+J, Alt+Mod+J), platform modifier only, and still stands down when the macOS menu bar owns them, so nothing can toggle twice. `passKey` lets exactly those three out of the dock and out of the emulator. On macOS Cmd+J is the panel and Ctrl+J stays the shell's own line feed; elsewhere Ctrl+J is the panel.
- Chat stays FormVFX's own pane (`chat: { pane, ask: 'line' }`): Markdown, pictures, the meter, "From Claude Code...", the context note. The module's line is its input on the Chat tab and asks Claude Code on every other tab, where the adapter adds the open composition and selection as before.
- The permission question is the module's dialog. The engine offers deny, once, session and always; the dialog can show three, so "for this run of the engine" is no longer offered from the window (the engine still honours it). Escape answers Deny, as closing the old dialog did. Waiting requests are queued, a request that ends elsewhere is withdrawn (`consentClosed`), and a lost engine connection withdraws them all.
- Terminal sockets still reconnect by themselves: the adapter's channel retries five times with the old delays and sends the emulator a full reset (`ESC c`) before the engine's replay, because the module has no reconnect of its own.
- A failed start while the panel is closed still shows as a toast (the title bar's "Start Codex" on a computer without Codex); with the panel open the module's own note says it.
- With the Home screen up the dock cannot hold keyboard focus (a `focusin` listener blurs it): a dock remembered open starts a shell under Home, and keys typed on Home must not go to it.
- Layout: the shell grid gains a second column (`--ft-dock-w`) and every in-flow child an explicit row, so the dock can sit at the right of `.fx-main` from 1100 px of window width. The head script reserves the row or column before first paint from the stored state with the module's own clamps (140 to 70 percent high, 320 to 40 percent wide).
- Lost on purpose, named: `data-automation-id` on the dock's controls and on the question (the module's nodes carry none); the accent colour on the Chat tab's close mark; the third answer described above.
- Removed with the old dock, quoted: the dialog `askConsent` in `app.ts`,
  `const d = new Dialog('Allow an agent to edit?', 460); ... d.onClose = () => answer(false, 'none'); d.button('Don’t Allow', 'ghost', () => answer(false, 'none')); d.button('Allow Always', '', () => answer(true, 'always')); d.button('Allow', 'primary', () => answer(true, 'session'));`
  and its sentence "wants to change this project through formvfx's tools (...). Every change is undoable. Agents you start from the terminal dock never ask."; the `.fx-tdock*` rules in `styles/panels.css` (27 lines, from `.fx-tdock { position: relative; display: grid; grid-template-rows: 34px minmax(0, 1fr) 40px; ...` to `.fx-tdock-ask .cv-icon-btn { width: 28px; height: 28px; }`); `--fx-tdock-h`, `--fx-tdock-open-h` and `.is-tdock-open` in `styles/shell.css`. The whole of `ui/terminal-dock.ts` is in the history at 039b46b.
- Sentences: the module's sentences show in English. The page translator still translates those that equal a table entry (the old dock's own sentences are kept through `strings`), and skips terminal text, tab titles and what an agent asked for.
- Checked in headless Chrome at 1440 by 900 against an engine from source with stand-in programs: dock closed 0 differing pixels against the old dock; open on a shell 1006 and on Chat 1005, all inside the dock's box (the head's new buttons and pictures, the tab's close mark). The dock's box is the same: 0, 592, 1440 by 280.
- Corrected after the first run: `themes.ts` sends `nm:ui-settings-changed` on `document` and the event does not bubble, so the adapter's `onTheme` listens there and not on `window` (the module's own watch of the root's style had hidden the miss); and the stored choice is read from `GET /api/agents/consent`, which answers the consent state alone.
- Seen under throttling (4x CPU, 40 ms latency, 200 kB/s, cache off), every animation frame sampled: a cold load with the dock remembered at the bottom (300 high) has `.fx-main` at 0, 80, 1440 by 492 in every frame it exists, before and after the reveal; remembered at the right (440 wide) 0, 80, 1000 by 792 in every frame. A side switch with a shell running keeps the same terminal element and its output, two layouts and no frame between. AMOLED Black and back re-colours the open terminal in place (dock 17,17,17 to 0,0,0 and back; text 247 to 237 and back). The old dock kept its creation colours.

## The shared dock is module 2.2.0, and Antigravity is its fourth agent tab

- Kind: feature. Logged: after v0.56.0 · 2026-11-19. Refers to `src/dock/` (16 files with the manifest, copied byte for byte from FormVis commit ddc893ae, never edited here; `agents.ts` is new), `src/dock-adapter.ts`, `src/app/app.ts`, `../setup/agents.py` (`DOCK`), `../agents/manifest.json` (written by `agents sync --manifest-only`).
- The module now takes its agent kinds from a list and shows a kind only when the adapter names it and the engine's status reports it. The adapter is `DockAdapter<'antigravity'>`, names `antigravity` in `tabs().builtin`, and its terminal records may carry that kind; `terminal.open('antigravity')` goes to the launch route every kind but Claude Code already used.
- `agentStatus` passes the engine's answer through and, for a program that is missing or does not start, gives the engine's sentence (where it looked, how to install) as the row's `note`. `errors.kind` answers `notInstalled` for those sentences too, since the engine no longer says "is not installed".
- `app.ts`: the dock is held as `Dock<'antigravity'>`, and the Window menu and the title bar's agent menu gain "Start Antigravity" after "Start Cursor".
- Not changed: `keyHeaders` stays, the automation ids were not mapped onto the module's new `data-dock-part` names, and the channel does not report its reconnecting as a tab status (steps 2 to 4 of the move, each more than one obvious change here).
- Checked: `tsc --noEmit` clean; every file's SHA-256 equals `MANIFEST.json`; `agents sync --manifest-only` wrote the manifest and its check passes. The engine side was seen with a stand-in `agy` (see the backend log). Not looked at in a browser: no window was opened for this change, so the fourth button, its row and the two menu items were not seen drawn, and no pixel comparison was made. Not run: Windows, macOS, the desktop shell, a production build, a real `agy`.

## The Agents panel names all four agent programs (0.59.0)

- Kind: fix. Logged: 2026-11-20. Refers to `src/panels/agents.ts` (the first note of the panel) and the same key in the 23 tables of `src/ui/i18n/tables/*.json`.
- Why: the note said to start "Claude Code, Codex or Cursor" although the Terminal panel starts Antigravity too, and said they open in the agent workspace, which an Antigravity tab no longer does (it has a folder of its own since this version).
- What changed: "Start Claude Code, Codex, Cursor or Antigravity in the Terminal panel: they open set up for formvfx and already know every command." The key of the tables changed with it, in every table at once; each translation was rewritten for the list and that clause, the rest of it kept. No native speaker has read them. The key is 180 characters, under the 240 the walker translates.
- Found with a search for "Cursor" across `src`: the other hits name one program each (menu items, button labels). One table key, "Claude Code starts here already connected ... Codex and Cursor read the MCP server ...", is used by no source file, so nothing a person sees carries it; left as it is.
- Checked: every table parses as JSON, `setup/lint_text.py` has no finding. Not seen in a browser in a language other than English.

## The shared dock is module 2.2.1: its guide names Codex, Cursor and Antigravity (0.59.0)

- Kind: change. Logged: 2026-11-20. Refers to `src/dock/` and `backend/tests/test_dock_manifest.py`.
- What changed: `CONTRACT.md`, `MANIFEST.json` and `strings.ts` copied byte for byte from FormVis commit 23b01889 (the commit named in the wave's dock note); the other 13 files of the folder were already the same as there. The guide's two sentences for a computer with Claude Code end with "Codex, Cursor and Antigravity each get a button of their own here when they are on this computer." The manifest test expects 2.2.1.
- No translation was added: this app's language tables carry none of the panel's sentences, so the guide shows in English, as it did before.
- Checked: `tests/test_dock_manifest.py` 9 passed; `./formvfx agents sync --check` says in step. Not seen in a browser.


## Every FormVis token name is defined here, and the three local layers are aliases of FormVis's names

- Kind: change. Logged: 2026-11-20. Refers to `src/styles/tokens.css`.
- Why: the family's design alignment. FormVFX's shared token values already equal FormVis's (163 of 163 declarations alike against FormVis `origin/main` 94ee0022), so this is the names FormVis has and FormVFX did not, and FormVFX's own names for the same things made aliases.
- Added with FormVis's values: `--z-under` -1, `--z-local-2` 2, `--z-local-4` 4, `--z-local-5` 5, `--cv-tabs-h` 34px, `--cv-action-blue` #3b82f6, `--cv-action-violet` #8b5cf6. None of them is used by a rule here yet; they are there so the shared panel and anything copied from FormVis resolve.
- Made aliases, same values as before: `--z-dock-split: var(--z-local-2)`, `--z-props: var(--z-local-4)`, `--z-props-resize: var(--z-local-5)` (the same three layers: the dock split, the open Properties column, its resize edge). `--shadow-ink` and the `--fx-*` names have no FormVis counterpart and stay as they are.
- Not changed: no rule, no literal, no layout; the accent, the font size and the z values are FormVFX's own as before.
- Checked: the token declarations of both files compared (170 FormVis names, all defined here, no value differs). Resolved custom properties on the root in a browser, Studio Dark, Light and Midnight: 242 before, 249 after, exactly the seven names above, no value changed. Screenshots at 1440x900 of the start page and the splash page in the same three themes, before and after: byte for byte identical.

## Save changes before a project is replaced or the window closes (0.60.1)

- Kind: fix. Logged: v0.60.1 · 2026-11-29. Refers to `src/app/app.ts`, `src/app/ctx.ts`, the new `src/app/leave.ts`, `src/ui/native-menu.ts` and `src-tauri/capabilities/default.json`.
- Open, New, Close Project, Open Recent, templates and the demo project now offer Save, Don't Save or Cancel when the project has unsaved changes, as the demo did already. Closing the desktop window and Quit ask the same before the engine stops.
- Checked: `tests/window/test_window.py` has a test that New Project asks before unsaved changes are replaced.

## The Generate with Comfy panel (after 0.60.1, unreleased)

- Kind: change. Logged: 2026-11-29. Refers to `src/engine/comfy.ts`, `src/panels/comfy.ts` (panel id `comfy`, registered after Live Link in `src/app/app.ts`), `cfGenerate` in `src/ui/icons-vfx.ts`, the `fx-cf*` rules at the end of `src/styles/vfx.css`, and the `more/` language tables.
- Why: a person with their own ComfyUI server can run a workflow on a layer from inside the compositor. The browser never talks to that server: the panel asks the engine service (`/api/comfy/*`), which does the network work.
- Built once, patched in place: the panel is made in the constructor; text, disabled state, the progress width and the preview source are patched. Nothing is fetched until the panel is first shown. The workflow list is patched with `patchList`; each workflow's slot form is built the first time it is picked, kept in a map and only hidden or shown, so switching workflows keeps what was typed. The preview image has its box reserved and swaps through `swapMedia`.
- The job is followed by polling `/api/comfy/jobs/{id}` every 1.5 s while the panel is visible; hiding clears the timer and showing resumes it. Polling goes on after `done` until the engine reports `landed`, so the result line says what was added. The selftest workflow is hidden from the picker (Test uses the handshake). Run sends `reuse: true`; Retry uses the engine's retry route, which draws a new seed.
- The source is the first selected layer over the comp's work area, converted to frames with the comp's frame rate; with no layer the panel says so and sends nothing. Slot values: `size` is typed `WxH`, `points` as `x,y x,y`, an empty field is left out so the pack's default applies.
- Menu and mask: the panel opens from Window > Generate with Comfy. A workflow with a mask slot takes the second selected layer as the mask, and the source line names both.
- Translations: every sentence goes through `t()` or `tf()` (`t()` plus `{name}` placeholders), so the page translator and the tables see whole strings: the labels, notes, readiness lines, job states and their additions (position, step, seed, reused, ran again) and the landing lines have rows in the 23 `more/` tables, with the placeholders kept; `es-MX` and `fr-CA` inherit from `es` and `fr`. Keys that end in three dots are stored without them. The earlier rows with a closing period on job states were removed, since nothing looks them up now; "Done" uses the existing row of the main tables.
- Verified: `npm run build` passes; the 23 edited tables parse as JSON; `python3 setup/lint_text.py .` reports 0 findings. The panel was not run against the live engine in this round and no test was added by the owner's decision.

## Menus stay under the menu bar, take a cap and show a more-below hint (after 0.60.0, unreleased)

- Kind: fix and feature. Logged: 2026-11-29. Refers to `src/ui/popup.ts` (`menuCap`, `barFloor`, `floor`, `list`, `openAt`, new `openUnder`, `openBeside`, `showMore`, Home and End in `key`), `src/ui/menubar.ts` (both calls in `show`), `src/styles/panels.css` (the `.cv-menu` card and the new `.cv-menu-list`, `.cv-menu-more` rules). Port of FormVis 2.8.3 and 2.8.4 per FORM-MENU-OVERLAP-FIX 1.2.0.
- Why: the bar opened its menus with `openAt`, which flips a menu taller than the room below its point above it and clamps it to 4 px, so File, View and Layer covered the bar (1871x1080: View at top 4, 1072 tall; 1280x720: seven menus at top 4). `openBeside` clamped submenus to the window top, and right-click menus (`contextMenu()`) did the same.
- Removed, quoted: in `openAt` `this.panel.scrollTop = 0;` and `const top = Math.max(4, Math.min(fitsBelow ? y : y - h, window.innerHeight - h - 4));`; in `openBeside` `const y = Math.max(4, Math.min(row.top - 4, window.innerHeight - h - 4));`; in `menubar.ts` twice `m.menu.openAt(r.left, r.bottom + 4);`; in `panels.css` `overflow-y: auto; overscroll-behavior: contain;` on `.cv-menu`.
- Changed: the bar (its own menus and the engine's) calls `openUnder`, which keeps the top at the button's bottom plus 4 and sets `max-height` to `menuCap` (75% of the window, never past the bottom) before measuring. `openAt` keeps its pointer corner and flip, with the floor at the `.cv-menubar` bottom plus 4 (the window top when the bar is hidden for the macOS system menu) and the same cap. Submenus read the root's floor. Every caller of `contextMenu()` (viewer, timeline, project, effect controls, flowchart, templates, the dock group and tool group menus) gets it through `openAt`; no other point-anchored menu exists in `src` outside `src/dock/`, which is vendored and was left alone.
- The rows moved into `.cv-menu-list` so the fade is a mask on the list and the glass card stays whole; `max-height` stays on the panel. Nothing outside `popup.ts` reads the panel's children or `scrollTop` (`keys.ts` only checks `.cv-menu:not([hidden])`). The panel no longer scrolls, so End and Home, which the browser used to give the focused panel, are now handled in `key` (focus the last or first row and scroll the list). No scroll listener closes an open submenu: the old panel did not either.
- Not changed: classes, colours, glass, spacing, z values, `native-menu.ts`. The browser demo imports `ui/popup.ts` and needs rebuilding (`node demo/build.mjs`) to carry this.
- Verified: `npx tsc --noEmit` clean; `npm run build` passes; no vitest suite exists here. Headless Chrome against the engine built from source (scratch venv, `maturin develop --release`) serving `dist`, a comp with one solid: every bar menu and the first submenu at 1871x1080, 1280x720, 1000x480, 800x320 under 4x CPU, every frame sampled: 0 failures (tops 38 under a bar bottom of 33.5, heights 810, 540, 360, 240 at most, End reaches the last row). Viewer right-click (20 rows, the longest) before and after: 1280x800 top 4 h 653 to top 38 h 600 with the hint; 1871x1080 top 4 to top 38, 653 tall, no hint; 1000x480 top 4 h 472 to top 38 h 360 with the hint. Hint at 1871x1080 unthrottled: full opacity in the first four frames, 0.29 at 80 ms and 0 by 374 ms at the last row, 0.62 at 241 ms and 1 by 744 ms after 120 px up, End hides and Home restores, Help (fits) has none, 30 arrow presses never left the focused row in the fade, a cut-off Layer submenu at 1000x420 has it. Window > Generate with Comfy still opens its panel. The window smoke (`tests/window`) could not start: Playwright's bundled browser is not installed here. Changed files carry no U+2014 and no emoji.

## Planar Track held frames (0.61.1)

- Kind: fix. Logged: v0.61.1 · 2026-12-03. Refers to `src/panels/tracker.ts`.
- The Track select already sent `track` (and nothing for Already tracked); the engine now honours it. The status line and toast add how many frames did not track and hold the last tracked surface, from the result's `held`, when there are any.
- Checked: `npm run build`.

## Character panel: the font list is there before it opens (0.62.0)

- Kind: fix. Logged: v0.62.0 · 2026-12-06. Refers to `src/panels/small.ts` (`CharacterPanel`: `fontsState`, `loadFonts`, `fillFonts`, `sync`, the family select's listeners).
- Issue #25 on Linux: the family list held only Inter, and opening it made the field go blank. The select started with the current font alone and asked the engine for `text.fonts` on `focus`, then replaced every option with `replaceChildren` while the select was focused and its popup opening. WebKitGTK, the Linux webview, closes the native popup and shows an empty field when a select's options are replaced under an open popup; Chromium and the macOS webview redraw it, which is why it was not seen there.
- Now the list is asked for once, when the panel first syncs with a text layer selected (and on `pointerdown` or `keydown` on the select if that has not happened yet). `fontsState` keeps it to one request: `none` again only when the request fails, so a later sync retries; `done` after any answer. The options are filled only while the select is not focused; an answer that arrives while it is focused is put in on its next `blur`. The current font stays selected and stays in the list even when the engine does not list it. Removed: `this.family.addEventListener('focus', () => void this.loadFonts());` and the `replaceChildren` that ran inside `loadFonts`.
- Engine side, `native/fvx-core/src/render/text.rs` `db()`: when fontdb's system scan finds no face on Linux and the other Unix systems (no fontconfig file it can read), the XDG font folders are scanned as well (`$XDG_DATA_HOME/fonts` or `~/.local/share/fonts`, each `$XDG_DATA_DIRS` entry's `fonts`, `~/.fonts`).
- Checked: `tsc --noEmit`, `cargo check`. Not run in a WebKitGTK window.

## Preferences: every section has settings, and the viewer and playback follow them (0.62.0)

- Kind: feature. Logged: v0.62.0 · 2026-12-06. Refers to `src/engine/pref-values.ts` (new), `src/ui/prefs.ts` (`TITLES`, `SECTION_OF`, `set`, `load`), `src/app/app.ts` (the client's `open` handler), `src/panels/viewer.ts` (the grid and both guide strokes, the constructor's `onPrefChange`), `src/engine/playback.ts` (`startAudio`).
- The engine now answers `prefs.pages` with a page for every section (`native/fvx-core/HASHOUT_LOG.md`), so the seven sections that showed and then hid when Preferences opened stay, and the rail is the same from the first frame to the last. The page id `plugins` is new: `SECTION_OF` maps it to Plugins and `TITLES` names it Plug-ins (`scripting` stays mapped for a page of that name later).
- `pref-values.ts` holds the four values the interface itself uses (`LIVE_PREFS`: `grids.spacing`, `grids.guideColor`, `audio.previewVolume`, `audio.previewSeconds`). It is filled when the client connects to an engine with its core (`loadPrefValues`), whenever Preferences loads its pages (so a reset is seen), and at once when a row changes (`Preferences.set`); `onPrefChange` tells the viewer, which schedules one overlay draw. No DOM is written by it.
- Viewer: Grid Spacing in composition pixels (0 keeps a sixteenth of the longer side), never closer than 1/400 of the longer side so a tiny value cannot draw thousands of lines. Guide Color applies to the guides and the guide being dragged from a ruler; its default, Theme Color (an empty value), keeps the theme's `--fx-guide`.
- Playback: audio preview plays through a gain node set from Preview Volume (-60 to 12 dB), and asks for at most Preview Length seconds (5 to 600; the engine caps a mix at 600). Removed: `Math.min(seconds, 120)` and `src.connect(this.audio.destination)`.
- Checked: `tsc --noEmit`, `npm run build`. Not run against an engine.

## Character panel: the font menu lists the system's fonts (0.62.1)

- Kind: fix. Logged: v0.62.1 · 2026-12-06. Refers to `src/panels/small.ts` (`CharacterPanel.loadFonts`).
- Issue #25 again: with 0.62.0 the font menu still held only Inter. The engine's `text.fonts` (`native/fvx-core/src/engine/cmd/text.rs` `fonts`) answers a plain array of `{ family, styles }`, and `loadFonts` read `r.families`, which an array does not have, so it always found no fonts. That was true on every system, not only Linux; 0.62.0 fixed when the list is filled and that the open popup is never rebuilt, but not this.
- Now `loadFonts` takes the array, or an object with `families` should the command ever answer one, and keeps only non-empty family names. The engine's answer is not changed, as agents and the command line read it as it is.
- Checked: run against the engine on Linux (Chromium, 540 fonts installed through fontconfig): the menu listed 89 families before it was opened (0.62.0: 1, Inter); picking Anton set the text layer's font and the menu kept Anton after the engine's next state. `tsc --noEmit`. Not run in a WebKitGTK window.

## Character panel: the font menu is the family's dropdown, with a search (0.63.0)

- Kind: feature. Logged: v0.63.0 · 2026-12-06. Refers to `src/ui/dropdown.ts` (new, `enhanceSelect`), `src/panels/small.ts` (`CharacterPanel`: the family select, `loadFonts`), `src/styles/shell.css` (`#overlay-root > .cv-dd-pop`, `.cv-dd-pop .cv-dd-search`).
- The owner's ask: the font list as a proper dropdown, not a system list that a panel can cut or that shows scroll arrows. The family select is now shown as formvis's dropdown (`frontend/src/ui/dropdown.ts` in nodemode-dev/formvis at 1c744f37, `enhanceSelect`; formVFX already carried its `.cv-dd-*` styles from formvis but not the code): a button with the font's name and a chevron, and a list in `#overlay-root` (fixed, above every panel, so no panel clips it), with a search field ("Search fonts") that stays at the list's top, the chosen font ticked, arrows, Enter and Escape. The select stays underneath and stays the truth, so `layer.setText` is still sent from its change event.
- Changed from formvis's copy: the button does not take the select's `fx-select` class (its background chevron would draw a second arrow); the list opens below the button, or above it when there is more room there, its height capped to the room on that side (pinned by `bottom` when it opens upward, so a search that shortens it keeps it beside the button); it closes on a window resize and on a scroll outside it; the button opens it with the arrow keys; it is opaque in formVFX (the family's glass let the panels behind it read through). `loadFonts` no longer waits for the select's blur: the select is never focused now (tab index -1), the button is.
- Checked: run against the engine on Linux in Chromium: 89 families listed, "dejavu" narrowed it to 4, arrow and Enter set DejaVu Sans on the text layer and on the button. `tsc --noEmit`.

## Character tab, Properties panel and the shape Add menu (0.63.0, issue #28)

- Kind: feature and fix. Logged: v0.63.0 · 2026-12-06. Refers to `src/ui/text-controls.ts` (new, `TextControls`, `textDocOf`), `src/panels/small.ts` (`CharacterPanel`), `src/panels/properties.ts` (new, `PropertiesPanel`), `src/app/app.ts` (the panel's registration; the old `properties` command-list entry in `COMMAND_PANELS` removed), `src/ui/dock.ts` (`WORKSPACES`), `src/panels/timeline.ts` (`SURFACE_PROPS`, the contents group's Add menu), `src/styles/vfx.css` (`.fx-tc-*`, `.fx-props-*`).
- Faux Bold and Faux Italic did nothing: the buttons sent `bold` and `italic`, which `layer.setText` does not read (it reads `fauxBold` and `fauxItalic`), and every click sent `true`, so a style could never be turned off. They now send the engine's names, toggle from the pressed state, and show `aria-pressed`. All Caps and Small Caps toggle the same way.
- `TextControls` builds every text control once and hands them out as named parts, so the Character tab and the Properties panel's Text section share one implementation and only differ in the order they place the parts. The Character tab follows the layout the owner asked for: family; style beside an OpenType menu; size and leading; kerning and tracking; stroke width and stroke order; vertical and horizontal scale; baseline shift and Tsume; Miter, Round and Bevel; Fill and Stroke each with an on box, a swatch and (where the browser has an EyeDropper) a screen picker; Faux Bold, Faux Italic, All Caps, Small Caps, Superscript and Subscript; Ligatures. The Properties panel shows the family, style, size, leading, kerning, tracking, Fill and Stroke, and puts the rest behind More.
- Leading shows Auto when the engine's leading is unset (`leadingAuto` in the text state); typing "auto" sends `leading: "auto"`, which clears it. Superscript and Subscript send `baseline` (superscript, subscript or normal), not two booleans, so turning one on turns the other off.
- `sync` writes a control only when its value differs (`aria-pressed`, `checked`, a select's value); a select's options are rebuilt only when the list itself changed. Nothing in either panel is rebuilt on a state pull.
- The Properties panel follows the first selected layer. Its sections (Layer Transform, Geometry Options, Material Options, Text, Paragraph, Text Animation) show or hide with the layer kind and 3D switch; each property row is a `PropEditor` with a stopwatch, kept by property uid and rebuilt only when the property list for that section changes. Geometry Options shows a "Use Advanced 3D" note while the composition's renderer is not the advanced one (the state names it `Advanced3D`, compared case-insensitively). Reset on Layer Transform runs `prop.reset` on each transform property.
- `properties` was already a dock id: a command list of `prop.*` commands in `COMMAND_PANELS`. That entry is removed so the real panel owns the id; saved workspaces that held the old tab now show the new panel. The panel joins the left group of the Essentials, Default, Animation, Effects and Text workspaces.
- The shape Add menu showed raw ids (`puckerBloat`); it now reads in words, grouped like the engine's kinds, and adds Front, Bevel, Side and Back submenus listing the twelve surface properties. They are enabled only on 3D layers; each item runs `shape.add` with `kind` and `property`.
- Checked in Chromium against the engine: Faux Bold, Faux Italic, Miter, Superscript, Tsume 60 %, horizontal scale 130 %, leading Auto and Fill Over Stroke all reach the layer and show back in the controls; the Properties panel shows the right sections for a 2D text layer, a 3D text layer and after "Use Advanced 3D"; Add, Side, Color adds a Side group and the extruded star's sides change. `tsc --noEmit`.

## Composition Settings window and the Variable Font Axes menus (issue #30)

- Kind: feature. Logged: after v0.63.0 · 2026-12-07. Refers to `src/ui/comp-settings.ts` (new, `compSettingsDialog`), `src/ui/comp-settings-model.ts` (new: presets, aspect, memory and parameter helpers), `src/styles/comp-settings.css` (new, `fx-cs-*`, linked in `index.html`), `src/app/ctx.ts` (`invoke`), `src/engine/types.ts` (`Comp`), `src/panels/timeline.ts` (`fontAxesMenu`).
- New Composition and Composition Settings were the generic form built from the command's parameter text: one long column of raw names. Both now open one dialog built for them. A Name row sits above two tabs, Basic and Advanced. Basic holds the preset, width and height with a ratio lock, pixel aspect with the frame aspect beside it, frame rate (typed, or picked from the common rates), the size of one frame in memory at the project's bit depth, start timecode, duration with its frame count, and the background colour. Advanced holds the anchor that layers keep when the size changes (Settings only; New shows it dimmed), the two keep settings for nesting and rendering, the motion blur shutter angle, phase and samples, and the 3D renderer.
- The presets and pixel aspects come from the engine (`comp.presets`), so the dialog, the MCP tools and the CLI share one list. The preset menu follows the fields: editing width, height, pixel aspect or frame rate shows the preset that matches, or Custom.
- No layout shift: both panes sit in one grid cell and the hidden one keeps its space with `visibility: hidden`, so switching tabs never resizes the dialog. Every readout is a one-line note patched with `setText`; values that change write into existing nodes. A value out of range outlines its field (`is-invalid`, `--danger`) and disables OK rather than reflowing anything. Under 640 px wide the notes move under their controls.
- `ctx.invoke('comp.new')` and `ctx.invoke('comp.settings')` with no parameters open the dialog; with parameters they run as before. The generic form still serves every other command.
- The Timeline's Add Text Animator and Add Property menus end with Variable Font Axes, which asks the engine for the layer font's axes when it opens (`text.animatorFontAxes` without `axis`) and lists them by name with All Font Axes; a font without axes shows one disabled line saying so. The new strings are not yet in the i18n tables, so they show in English in every language. (0.64.0: translated, see below.)

## Snapping, scrolling, the eye, right-click, marquee vertices and the layer menu (0.64.0, issue #31)

- Kind: fix and feature. Logged: v0.64.0 · 2026-12-07. Refers to `src/engine/snap.ts` (new: `movingPoints`, `snapTargets`, `snapMove`), `src/panels/viewer.ts` (the `move` drag's `snap` and `hit`, `snapSetup`, `vertexSnapSetup`, the vertex drag's `applied`, `onVertex`, `drawDrag`, the marquee branch of `up`, `context`), `src/ui/layer-menu.ts` (new: `openLayerMenu`, `selectForMenu`, `fontAxisEntry`), `src/panels/timeline.ts` (`layerMenu`, the row's `pointerdown`, `updateLayer`, the `renameLayer` listener, `fontAxesMenu` now adds to a new animator from Add Text Animator), `src/app/ctx.ts` (`UiEvents.renameLayer`), `src/styles/vfx.css` (`--fx-snap`, `.fx-props`, `.fx-props-sec`, `.fx-props-layer`).
- Snapping did nothing: the switch was stored and drawn, but no drag read it. A layer drag in the viewer now snaps when Snapping is on (Ctrl or Cmd flips it for the drag). Targets are the composition's edges and centre, every other visible layer's edges and centre, and the guides; each axis snaps on its own within 8 screen pixels, Shift snaps only the free axis, and the snapped line is drawn in `--fx-snap` (the accent). 3D layers snap when their screen axes are aligned with the screen within 2 % (read from the overlay's 60 px axes); the delta is divided by that scale so the layer follows the cursor 1:1. Path vertices snap while dragged to the same targets plus the path's other vertices; the drag keeps the total offset applied (`applied`) so snapping does not accumulate. The maths is in `engine/snap.ts` and touches no DOM.
- A vertex on a scale handle (a rectangle's corner) could not be picked; `onVertex` now wins over the handles. Vertex 0 is drawn larger (radius 4.5 against 3), so Set First Vertex shows its result.
- The Properties panel did not scroll: the dock's group body clips and `.fx-props` had no height limit. It is now `flex: 1; min-height: 0; overflow-y: auto`, the sections are `flex: none`, and the layer name line reserves its 16 px.
- The eye showed only on layers with footage. Text, shape, solid, null, adjustment, camera and light layers now show it; only audio-only footage hides it.
- A right-click on a row replaced a multi-selection twice over (the row's `pointerdown` and the `contextmenu` handler). Both now leave it alone when the row is already selected (`selectForMenu`); the viewer does the same for the layer under the pointer.
- A marquee in the viewer selects the vertices inside it on the shown mask and shape paths of unlocked layers (Shift adds); with no vertex inside it selects layers as before.
- The layer context menu comes from the engine (`menu.bar` with `context: "layer"`), so enabled and checked states follow the selection. A `layer.rename` item starts the Timeline's inline rename through `renameLayer`. The viewer's menu over a layer is the same menu with the composition items in a Composition submenu.
- Checked in headless Chromium against the engine, on top of main after #32: 2D, 3D and vertex drags end exactly on 960, 540; the Properties panel scrolls 68 px on a wheel turn; a right-click on one of two selected rows keeps both; a marquee over a 59-vertex shape selects all 59; the eye shows on a text row and turns its video off. No console errors.

## Project Settings, the anchor grid, Adaptive limit, Add Animator font axes and translations (0.64.0, issue #30)

- Kind: feature. Logged: v0.64.0 · 2026-12-07. Refers to `src/ui/project-settings.ts` (new: `runProjectSettings`), `src/ui/comp-settings.ts` (`projectAnchor`, the anchor's arrow keys, the `adaptiveSampleLimit` row and note), `src/ui/comp-settings-model.ts` (`CompFields.adaptiveSampleLimit`, `LIMITS.adaptiveSamples`, `compParams`), `src/app/ctx.ts` (`invoke` routes an empty `file.projectSettings`), `src/engine/types.ts` (`Comp.adaptiveSampleLimit`), `src/panels/properties.ts` (`animatorMenu`), `src/styles/comp-settings.css` (`.fx-cs-anchor*`, `.fx-psd-*`), `src/ui/i18n/tables/more/*.json`.
- Project Settings was the generated form. It is now built in the same `fx-cs` layout as Composition Settings, with Color, Time Display, Audio, Video Rendering and Compositions tabs. Colour spaces, displays and views come from `color.spaces`; switching the engine to OCIO preselects the `scene_linear` role. Rows that do not apply dim (`is-off`) and are disabled, OK sends only what changed, and a refusal shows in `.fx-psd-error` with the dialog left open. The panes share one grid cell, so the dialog is 600 by 612 on every tab.
- Compositions holds the project's anchor as the nine-square grid. Composition Settings opens with it chosen (`projectAnchor`), and `comp.settings` uses it for a resize that names no anchor.
- The anchor grid has the reference layout in both dialogs: nine 22 px squares spaced 20 px across and 8 px down, the chosen one filled with `--accent-color` and a `--text-on-accent` dot; arrow keys move it.
- Advanced gains Adaptive limit (16 to 256, default 128) under Samples with a one-line note; it reaches the composition through `compParams`.
- Properties' Add Animator lists the font's own axes, then All Font Axes, each into a new animator (`fontAxisEntry`), in place of the generic Variable Font Axis row.
- 61 labels of both dialogs, the font axes menus and Select Children are in all 23 translation tables. Unit-only strings (px, OCIO, HDR, 3D) stay as they are.
- Checked in headless Chromium in English, German and Japanese: Project Settings keeps one size on all five tabs; anchor top left saved to the project opens Composition Settings at top left, and a 1920 by 1080 to 1280 by 720 resize from a script keeps a centred solid at 960, 540; Adaptive limit 200 reaches the composition. No console errors. `npm run build`.

## The shared dock is module 2.3.0: Grok, Install buttons and Claude Code first (0.65.0)

- Kind: change. Logged: v0.65.0 · 2026-12-10. Refers to `src/dock/` (all files copied whole from the family's 2.3.0), `setup/agents.py` (`DOCK`), `agents/manifest.json`, `backend/tests/test_dock_manifest.py`.
- What the module adds: `grok` in `DOCK_AGENTS` after Antigravity with its own picture, an optional `install(kind, { cols, rows })` on the adapter that gives a missing program an Install button in More agents (`menu.install.[kind]`) and in Claude Code's not-installed note (`note.install`), one install at a time, the program opened when the install tab ends and it is now there, and Claude Code as the first tab when the dock opens with none and Chat was not the last one shown.
- `DOCK` in `setup/agents.py` lists `grok` after `antigravity`; the manifest test expects 2.3.0. The adapter half (the kind, the status and the install call) is its own commit.
- No translation was added: this app's language tables carry none of the module's sentences, so its words show in English, as before.

## Grok in the dock and the Window menu (0.65.0)

- Kind: feature. Logged: v0.65.0 · 2026-12-10. Refers to `src/dock-adapter.ts` (`MoreKind`, `KINDS`, `tabs`, `agentStatus`), `src/app/app.ts` (Window menu, the Agent button's menu), `src/panels/agents.ts`, the 23 translation tables.
- The adapter's extra kinds are `MoreKind` ('antigravity' | 'grok'); `grok` is in `tabs().builtin` after Antigravity, so the module's More agents row lists it and `agentStatus()` passes the engine's `grok` answer through.
- Start Grok sits after Start Antigravity in the Window menu and the Agent button's menu; the Agents panel's note names five programs. Both strings are in all 23 tables (the note's key changed, so each table's entry was renamed and its list extended in that language).

## Install buttons and Install commands for the five agent programs (0.65.0)

- Kind: feature. Logged: v0.65.0 · 2026-12-10. Refers to `src/dock-adapter.ts` (`install`), `src/app/app.ts` (`INSTALLS`, the palette's extra entries), the 23 translation tables.
- The adapter's `install(kind, { cols, rows })` posts to `/api/terminal/install` and returns the tab's record, so dock module 2.3.0 shows Install buttons in More agents and in Claude Code's not-installed note, and opens the program when its install tab ends.
- The command palette lists Install Claude Code, Install Codex, Install Cursor, Install Antigravity and Install Grok (`agents.install.<kind>`), which call the dock's `install`. The five labels are in all 23 tables.

## The applications menu notice and its setting (0.65.0)

- Kind: feature. Logged: v0.65.0 · 2026-12-10. Refers to `src/ui/desktop-entry.ts` (new: `announceEntry`, `entryKnown`, `setEntry`), `src/ui/toast.ts` (`toast` takes an action), `src/styles/panels.css` (`.cv-toast.has-action`, `.cv-toast-act`), `src/ui/prefs.ts` (`fillGeneral`), `src/app/app.ts`, the 23 translation tables.
- On start in the desktop app the window asks `desktop_entry_status` once. When the outcome is `added` (the first start of an AppImage) it shows one notice through the app's own toast: the sentence and a Remove button that calls `desktop_entry_set(false)`. A toast with an action stays 12 s; its text sits in its own span so a repeat of the same notice is still recognised and not stacked.
- Preferences, General, Home gets "Add to the applications menu (AppImage)" only when the status says the window runs from an AppImage. The row is built with the dialog from the status read at start, so it never appears under an open dialog.
- Both sentences are in all 23 tables; Remove already was.

## The UI scale module and its start (0.65.0)

- Kind: feature. Logged: v0.65.0 · 2026-12-10. Refers to `src/ui/ui-scale.ts` (new, the family's copy), `src/main.ts`.
- `bootScale()` runs first in the entry, before any of the shell is built: in a browser it sets CSS `zoom` on the root from `formai.uiScale`; in the desktop app it does nothing, because the shell already zoomed the web view as the page loaded. `syncScale()` joins the start's other waits and copies the shell's saved value into local storage, so Zoom In and Zoom Out step from the real value.

## Interface size in Preferences, the View menu, the palette and Ctrl or Cmd with + - 0 (0.65.0)

- Kind: feature. Logged: v0.65.0 · 2026-12-10. Refers to `src/ui/prefs.ts` (`fillInterface`), `src/styles/vfx.css` (`.fx-prefs-scales`, `.fx-scale-chip`), `src/app/app.ts` (`after.View`, the palette's extra entries, a capture keydown listener), the 23 translation tables.
- Preferences, Interface gets "Interface size": six chips (75, 90, 100, 110, 125, 150%) in one fixed six-column row, the current one marked, and Custom, a number from 50 to 200%. Both follow `formai:ui-scale`, so a change from the menu or the keys marks the chip and writes the number in place (the number is left alone while it has focus).
- The View menu ends with an Interface Size submenu (Zoom In, Zoom Out, Actual Size), because the engine's View menu already has Zoom In and Zoom Out for the viewer on `.` and `,`. The palette lists the same three under View / Interface Size.
- Ctrl or Cmd with `=` (or `+`), `-` and `0` go through `scaleChord` in a capture listener: no engine shortcut and no canvas zoom uses those keys (the viewer zooms on `.` and `,`, the timeline with Alt and the wheel), and a combo the macOS menu bar owns is left to it, as the dock key does. Steps are 10%.
- "Interface size", "Interface Size" and "Actual Size" are in all 23 tables; Zoom In, Zoom Out and Custom already were.

## Twenty-six themes, FORM-DARK and the FormVFX accent for new users, readable text on the accent (0.65.0)

- Kind: feature. Logged: v0.65.0 · 2026-12-10. Refers to `src/ui/themes.ts` (`THEMES`, `retired`, `OFFERED`, `DEFAULT_THEME`, `DEFAULT_ACCENT`, `SAVED_DEFAULT_THEME`, `SAVED_DEFAULT_ACCENT`, `accentInk`, `readChoice`, `applyTheme`, `themeSwatchesHtml`), `index.html` (the theme boot script), `src/styles/tokens.css` (`:root[data-oled]`), `src/styles/panels.css` (the dock marker and Add as tab labels), `src/ui/prefs.ts`, the 23 translation tables.
- The picker offers exactly 26: this app's 13 own themes (90s, Duck, Pro Dark, Pro Medium Gray, Pro Light Gray, Pro Light, Classic, Solarized Dark, Adwaita Light, Adwaita Dark, Breeze Dark, Soft Light, Soft Dark) and 13 of the family set, taken in its order with its dark themes dropped from the end: FORM-DARK, Studio Dark, NodeMode Dark, Light, GitHub Dark, Midnight Blue, Forest, Sand, AMOLED Black, Paper, Mist, Sage and Blossom. 13 are light.
- Ember, Violet Haze, Slate, Mono Ink, Deep Ocean, Rose Noir, Terminal Green and High Contrast are marked `retired`: no longer offered, but still in `THEMES` and in the boot script's `PROFILES`, so a person who chose one keeps seeing it exactly as before.
- New users (no saved appearance record) start on FORM-DARK (FormPortal's AMOLED surfaces) with the catalogue's FormVFX hue `#d86bff`. A saved record keeps its theme and accent; a record that lacks one falls back to what it meant when it was saved (Studio Dark, `#f97316`), in `readChoice` and in the boot script alike, so no existing choice moves. `APPEARANCE` stays 3. Reset All Preferences and the engine's `prefs.resetInterface` give the new defaults.
- AMOLED Black is now the family's true black: `--bg-tertiary` is `#000000` too (so the input surface is), and `:root[data-oled]` makes `--surface-raised` the node surface, so menus and raised panels are black and read by their borders.
- Text on the accent: `applyTheme` and the boot script set `--text-on-accent` to black or white by contrast (`accentInk`, WCAG luminance); every button, chip, menu highlight and marker label on `--accent-color` already used it, except the dock drop marker's label and "Add as tab", which were fixed white. This app's `--accent-ink` already names the accent-tinted text colour, so the readable ink keeps the name `--text-on-accent`.
- Paper, Mist, Sage and Blossom are named in all 23 tables; FORM-DARK is a name and stays as it is.

## The Home side panel's header is the family's: mark, FormVFX, by nodemode.ai (0.65.0)

- Kind: change. Logged: v0.65.0 · 2026-12-10. Refers to `src/ui/home.ts` (`HomeScreen`, the nav's brand line), `src/styles/shell.css` (`.cv-home-brand`).
- The header follows FormDeck's `fd-home-brand`: the app's own mark (`/formvfx-logo.png`, the one the title bar and About use) at 26 px, the name FormVFX, then "by nodemode.ai" muted and marked `translate="no"`. The line keeps its 36 px height and 14 px gap, now centred with 10 px between the parts, so nothing below it moves; the image has its size in the markup, so it reserves its place before it loads.
- About FormVFX already shows `Version ${VERSION}` from `src/version.ts`, which the release bump sets; unchanged.

## Fixes in 0.65.0

- Kind: fix. Logged: v0.65.0 · 2026-12-10. Refers to the 23 translation tables, `backend/tests/test_dock_manifest.py`.
- Start Antigravity (the Window menu and the Agent button's menu) was in no translation table, so it showed in English beside a translated Start Codex and Start Cursor; it is in all 23 now.
- The shared-module checks follow the new versions: the finder 1.2.0 imports `ctypes` (standard library, for Windows short names), and the dock 2.3.0 contract names its version in its "## Module 2.3.0" section while its first line still says 2.2.1 (logged for the source module); the test accepts either.

## The dock 2.3.0 contract names its version in its first line (0.65.0)

- Kind: fix. Logged: v0.65.0 · 2026-12-10. Refers to `src/dock/CONTRACT.md`, `src/dock/MANIFEST.json`, `backend/tests/test_dock_manifest.py`.
- The family corrected the module's contract (its first line said 2.2.1) and its manifest hash; both are copied again whole, and the manifest test is back to its strict check of "Module version 2.3.0." in the first line.

## Keyframe menu: More Interpolation and Easing Presets; Agents panel: Antigravity and Grok (0.66.0)

- Kind: feature. Logged: v0.66.0 · 2026-12-11. Refers to `src/panels/timeline.ts` (`EASING_PRESETS`, `tracksMenu`), `src/panels/agents.ts`.
- The keyframe context menu gains More Interpolation (Continuous Bezier, Catmull-Rom, Cubic Spline, Horizontal, Broken Tangents, all `keys.interpolation`) and Easing Presets (ten kinds, each In, Out, In and Out, then No Preset; `keys.easingPreset`). Both are submenus of the shared popup, built when the menu opens, so nothing in the Timeline re-renders; the engine's `changed` event redraws the canvas as for any key edit.
- The Agents panel's account row gains Set up Antigravity and Set up Grok; the row already wraps, and the buttons sit in the static markup, so the panel keeps its height from the first paint.

## Drag and drop in the Windows desktop app (0.67.0)

- Kind: fix. Logged: v0.67.0 · 2026-12-11. Refers to `src-tauri/src/main.rs` (the main window's `WebviewWindowBuilder`).
- Report: on Windows 10 nothing could be dragged inside the desktop app. A footage item dragged from the Project panel and an effect dragged from Effects & Presets both showed the not-allowed cursor over the viewer and the Timeline. The browser and the other systems were fine.
- Cause: Tauri's own drag and drop handler is on by default. On Windows it replaces WebView2's, so the page never gets HTML5 drag events. Tauri's documentation says disabling it is required for HTML5 drag and drop on Windows.
- Fix: the main window is built with `disable_drag_drop_handler()`. Every drag in the interface already uses HTML5 events, including files dropped from the file manager into the Project panel (`dataTransfer.files`). Nothing listens for Tauri's drag-drop events, so nothing is lost on any system.
- Checked: the shell compiles for Windows (`x86_64-pc-windows-gnu`). It has not been run on Windows.

## Extensions panel: OpenFX plug-ins and Check Plug-ins (0.67.0)

- Kind: feature. Logged: v0.67.0 · 2026-12-11. Refers to `src/panels/extensions.ts` (`checkPlugins`, `checkWords`, `loadNative`, `renderNative`), `src/styles/vfx.css` (`.fx-extp-check`).
- Also extending FormVFX now lists OpenFX plug-ins from `effect.plugins.list`'s `ofx` rows (name, OpenFX and its version, older installed versions in brackets, bundle path), beside the WebAssembly plug-ins and HTML panels it listed before.
- Check Plug-ins sits in the section's own bar, in the static markup. It starts `effect.plugins.check`, then polls `effect.plugins.checkStatus` every second: the count goes into the status text beside the button, and each checked plug-in's row swaps its path for a one-line verdict (works, how many parameters change the picture, the slowest render; or the reason it failed), with the path kept in the tooltip. Rows are patched by key through `patchList`, so a verdict changes one text node; the status text shrinks with an ellipsis rather than wrapping the bar, so nothing moves when it fills in. The button is disabled while a check runs.

## Recipe Editor panel (0.68.0)

- Kind: feature. Logged: v0.68.0 · 2026-12-12. Refers to `src/panels/recipe-editor.ts` (new, `RecipeEditorPanel`), `src/app/app.ts` (registered as `recipeEditor`), `src/ui/dock.ts` (opens in the bottom area), `src/engine/types.ts` (`GroupNode.kind` `recipe` and `recipe`), `src/panels/effect-controls.ts` (Edit Recipe Graph in a recipe's menu), `src/styles/vfx.css` (`.fx-rcp-*`).
- The panel follows the first selected layer. Its recipes come from the layer row's `effects` (effect `fx.recipe`); the graph from `proc.graph`. Nodes are placed in columns by depth (longest chain of links into them) and rows in order, absolutely positioned by `transform`, and patched by uid through `patchList`, so an edit moves or relabels only the nodes it touched. Links are SVG paths keyed `from-to-input` and updated by `d` only when it changes. Wiring: click a node's output port, then an input port (the second input shows only on nodes that take one); Esc cancels; Shift-click an input disconnects it. Set Output, Remove Node and Add Node (after the selected node, from `proc.nodeKinds`, recipe nodes first) run the `proc.*` commands, so each is one undo step and the panel refreshes from the `history` event.
- The preview box has a fixed size in the stylesheet and the image is swapped through `swapMedia` when the new PNG has decoded, so it never blanks. Selecting a node previews that node (`proc.preview` with `node`). The library list (`recipe.list`) filters as you type and Apply runs `recipe.apply` on the selected layer. Save to Library asks for the name through the command form of `recipe.save`.
- Window > Show Recipe Editor comes from the dock's panel list.

## Layout panel, vertical text and mesh fill entries (0.72.0)

- Kind: feature. Logged: v0.72.0 · 2026-12-12. Refers to `src/panels/small.ts` (`AlignPanel`, now titled Layout, and `ParagraphPanel`), `src/app/app.ts` (the dock title), `src/panels/timeline.ts` (shape Add menu), `src/styles/vfx.css` (`.fx-align-num`).
- The Align panel became the Layout panel: the target select gains Key Layer (the first selected layer is sent as `key`), a Margin field (pixels inset from the composition) feeds every align button, and a Space Evenly row has Space Horizontally and Space Vertically buttons with a Spacing field (empty spreads evenly, a number packs with that gap). The align buttons now run `layer.layout`; the old Distribute row still runs `layer.distribute`. Every element exists from construction and only values change, so nothing is rebuilt.
- The Paragraph panel has Horizontal and Vertical buttons that run `layer.setText {direction}` on the selected text layer. The shape Add menu has Mesh Gradient Fill.
- The Recipe Editor's earlier note continues: verified in a headless browser against a headless engine: New Procedural Layer plus Shader Plasma, the panel showed the graph, the library and the plasma preview; not verified under CPU and network throttling.

## Procedural section, Recipes browser, typed sockets and recipe double-click (0.73.0)

- Kind: feature. Logged: v0.73.0 · 2026-12-12. Refers to `src/panels/effect-controls.ts` (`procedural`), `src/panels/effects-presets.ts` (`RecipeInfo`, `thumb`, `applyRecipe`, the Recipes rows), `src/panels/recipe-editor.ts` (`portY`, the four input ports, `.fx-rcp-binds`), `src/panels/flowchart.ts` (`openRecipe`), `src/styles/vfx.css`.
- Effect Controls puts a Procedural group at the top of every recipe with exposed parameters: one row per exposed parameter, found by node uid and parameter id or name in the tree, shown under its exposed name and edited through the same `PropEditor` (keys prefixed `proc:` so they never collide with the node rows below). It has its own twirl.
- Effects & Presets lists the library under Recipes, filtered by name, description and tags. Each row reserves a 48 x 27 box; the thumbnail comes from `recipe.thumbnail` once per name (a promise cache) and the image is unhidden on load, so nothing shifts and no broken-image icon shows. Double-click or Enter applies the recipe to the selected layers.
- The Recipe Editor draws four input ports per node and hides those past `inputs` from `proc.graph` (four for GLSL Shader); their vertical place comes from `portY`, which the edge drawing shares. Ports carry `data-type="image"` and the panel defines `--sock-image`, `--sock-number`, `--sock-vector`, `--sock-colour` and `--sock-path`. Settings driven by a value graph show as small squares in those colours, rebuilt only when the bound set changes.
- The Composition Flowchart opens the Recipe Editor on a double-click of a recipe's effect node (it opens the composition, selects the layer, then shows the panel); the engine already marked recipe effects in the flowchart data.
- `recipe.thumbnail`, `proc.valueKinds` and `proc.binding` were added to the backend's read set, so the thumbnails also load in a window that does not hold the window key (they were refused with "Only the formvfx window can do this" before).
- Verified in a headless browser against a headless engine: the ten-node recipe's graph with four shader ports and the bound markers, the Procedural section with Rings and Tint Amount, and the Recipes list with 22 thumbnails. The flowchart double-click was not exercised in the browser. Not verified under CPU and network throttling.

## Gradient Editor, pick whips and switch visibility (0.80.0)

- Kind: feature and fix (#53). Logged: v0.80.0 · 2026-12-14. Refers to `src/ui/gradient-editor.ts` (new), `src/ui/pickwhip.ts` (new), `src/ui/prop-editor.ts` (the gradient branch, `gradChip`, `update`), `src/panels/timeline.ts` (`createLayer`'s whip, `createProp`'s `.fx-pwhip`, `rowOf`, `whipRow`, `updateProp`) and `src/styles/vfx.css` (`.fx-sw`, `.fx-pwhip`, `.fx-whip`, `.fx-whip-line`, `.fx-value-grad`, `.fx-grad-chip`, `.fx-gx-*`). The engine side is `native/fvx-core/HASHOUT_LOG.md` "Shaped strokes, gradient mapping and Taper Offset (0.80.0)".
- **Gradient Editor.** Gradient values were shown as a muted "Edit Gradient..." label with nothing behind it. The row is now a button with a chip of the gradient (its background set only when the CSS string changes). `editGradient` opens one `Dialog` (a see-through scrim, so the live picture stays visible): the bar is a CSS linear-gradient over the checker tokens, stops are absolutely placed buttons in a strip below it (rebuilt only when a stop is added or removed; moves write `left` only). Click the strip to add a stop sampled from the current gradient; drag to move it, or more than 28 px below the strip to remove it (the stop dims while it would go; at least two stay). Color uses `Swatch`, Opacity and Location use `Scrub`; Delete Stop, Reverse, Delete or Backspace. The PropEditor opens a gesture first, every change goes through `set` with its merge while Preview is on, Cancel sends the original stops, and the gesture ends after OK or Cancel, so the edit is one undo step.
- **Pick whips.** `startWhip` draws a dashed SVG line in the overlay root (`--z-temp`, no pointer events) from the whip to the pointer, asks `pick` for the row under the pointer (`elementFromPoint`, then `whipRow`, which accepts only Timeline rows that pass a test) and lights it with `.is-whip-target`; release drops, Escape cancels. A layer's whip sits before its Parent menu and runs `layer.setParent`; a property's whip sits in a 124 px cell at the end of the row, under Parent & Link, is hidden for static properties, and runs `prop.pickWhip` (the engine writes the reference expression).
- **Switches.** Off switches were `--text-muted` at 0.35 opacity, which read as missing on the reporter's screen; they are now `--text-secondary` at 0.6, with on switches unchanged (primary text at full opacity).
- Verified in a headless browser: the Colors row opened the editor; a click added a third stop, recoloured it and dragged the first stop to 20%; OK set `[[0.2, white], [0.5, #ff2200], [1, black]]`; a further add then Cancel left the value unchanged; the chip followed. The layer whip dropped on Target set the parent (the menu read "2. Target"); the Opacity whip dropped on Target's Opacity wrote `thisComp.layer("Target").transform.opacity`. Off switches computed opacity 0.6. No page errors. Not verified under CPU and network throttling.

## Snapping for scale handles (0.78.1)

- Kind: fix (#51, "Snapping doesn't work on Media layers"). Logged: v0.78.1 · 2026-12-13. Refers to `src/panels/viewer.ts` (`scaleSnapSetup`, the `scale` drag's `handle`, `snap` and `hit`, the `scale` case in the drag move, `drawDrag`, `up`).
- **Cause.** Only the move and mask-vertex drags called `snapMove`; the scale drag computed the factor straight from the pointer, so resizing footage could never land on the comp edges. Moves did snap for footage; the report's video shows resizing.
- **Fix.** `scaleSnapSetup` returns the dragged handle as the only snapping point and the usual `snapTargets` (comp edges and centre, other visible layers' bounds, guides), excluding the layer itself. A side handle snaps only along the axis it moves on in comp space (found from the handle and its opposite), so a layer rotated 90 degrees works too. It returns null for 3D layers and for quads whose edges are not horizontal and vertical, where snapping a comp axis would not land the edge. `up` redraws after a snapped scale, as after a move, so the guide line clears on release.
- **Handle, not pointer.** The factor is now taken from the handle's position plus the (snapped) pointer delta, not from the pointer itself. The pointer grabs within 7 px of the handle, so the old pointer ratio made a snapped resize land on 150.01% instead of 150%.
- **Proportional.** With Shift on a corner, a snapped comp X sets the factor from the local axis that X maps to (`swapped` when the layer is turned 90 degrees), otherwise a snapped Y; the other axis's guide is hidden because it no longer lands.
- Verified in a headless browser on a 1280 x 720 clip in a 1920 x 1080 comp: corner to the comp corner 150, 150; with Ctrl 148.16, 146.74 (no snap); Shift corner 150, 150; right side 150, 100; a move snapped the left edge to x 0; rotated 90 degrees, the right side to the comp edge gave 100, 266.67. Guide lines drawn, no page errors. Not verified under CPU and network throttling.

## Multi-Edit in the viewer and for keyframes (0.78.0)

- Kind: feature. Logged: v0.78.0 · 2026-12-13. Refers to `src/panels/viewer.ts` (`multiOn`, `armMulti`, `sendMulti`, `setTransform`, the move, scale, rotate and axis drags, `up`) and `src/panels/timeline.ts` (the `keys` drag's `layer`, `multi` and `stop`, `offsetKeys`). The engine side is `native/fvx-core/HASHOUT_LOG.md` "Multi-Edit for the viewer and keyframes (0.78.0)".
- **Viewer.** `multiOn(layer)` is true when more than one layer is selected and the dragged layer is among them. Move sends one `prop.multiSet` per pointer step with the dragged layer's value and a `deltas` entry per item (the screen delta through that item's `toParent`), merged into the drag's gesture. Scale and rotate go through `setTransform`, which picks `prop.set` or `prop.multiSet`. The axis drag sends the same step to every selected layer. `armMulti` attaches `multiKeys` for the drag's life and `sendMulti` keeps the last send, so C, Ctrl+C, Up and Down resend it under the new mode. `up` detaches it. The Pan Behind drag stays per layer, because it moves position to compensate the anchor.
- **Keyframes.** On the first move of a key drag, `multi` is set from whether the selected keys span more than one layer, so a one-layer drag keeps using `keys.move`. A multi drag sends `keys.transform {timeOffset, active, merge}` with the total offset, so the engine recomputes from the start cache at every step and on C. `dragEnd` detaches the keys.
- Verified in a headless browser against a headless engine with 10 layers selected: a viewer move in Linear (Y fell off from the dragged layer, X kept), Multiply with Down pressed twice mid-drag, a Relative rotation of 37 degrees on every layer, a key drag cycled from Linear to Multiply with C (first keys at 45, 26, 15, ... 0 frames), and Layer > Time > Reset Time Offset (all back to 1 s). No page errors. Not verified under CPU and network throttling.

## Multi-Edit in the Timeline and the value editors (0.77.0)

- Kind: feature. Logged: v0.77.0 · 2026-12-13. Refers to `src/panels/timeline.ts` (`multiMenu`, `barLayers`, `offsetBar`, the `bar` drag's `stop`), `src/ui/prop-editor.ts` (`multi`, `set`, `begin`, `end`), `src/ui/multi-edit.ts` (new), `src/engine/types.ts` (`MultiEdit`), and `src/styles/vfx.css` (`.fx-tl-multi`). The engine side is `native/fvx-core/HASHOUT_LOG.md` "Multi-Edit (0.77.0)".
- **Footer button.** `.fx-tl-multi` sits after the Graph Editor button and reads "Multi-Edit: {mode}". `onState` writes it with `setText`, which touches the DOM only when the text changes. It has a fixed 19ch width, so a mode change never moves the zoom controls. Clicking it opens `contextMenu` with the seven modes as checked items, Proportional and Signed as toggles, and Multiplier, Frequency, Seed and Amplitude as items that open `promptName`. A plain menu needed no new popover.
- **Layer bars.** A `move` drag on a layer that is part of a multi-layer selection sends `layer.offset {layers, active: dragged, delta: total since the drag began, merge}` on every move, instead of `layer.timing` with the step. A single layer, and the in and out trims, still use `layer.timing`. While such a drag is held, `multiKeys` listens on `window` in the capture phase:
  - C sends `multiEdit.set {cycle: 1}`; Ctrl, Cmd or Shift with C sends `cycle: -1`.
  - Up and Down send `nudge: ±1`.
  - Each then re-sends the offset at the current total, so the layers change without the mouse moving. `preventDefault` keeps Ctrl+C from copying mid-drag. The listener goes in `dragEnd`.
- **Value editors.** `PropEditor.set` sends `prop.multiSet` instead of `prop.set` when the property is one of several selected properties, or its layer is one of several selected layers. So the Timeline's value fields, Effect Controls and the Properties panel all multi-edit. During a scrub (`begin` to `end`), the same keys re-send the last value with the new mode or option.
- **Window key.** A page that did not claim the window key is refused every write, `gesture.end` included. The first test page claimed the key, and later pages showed nothing moving until the server restarted.
- Verified in a headless browser against a headless engine with 14 solids, all selected:
  - The footer read "Multi-Edit: Uniform", and picking Linear from its menu changed it to "Multi-Edit: Linear".
  - A 160 px drag of the top bar gave 48, 44, 41…, 4, 0 frames.
  - The same drag with C pressed three times mid-drag ended in Multiply: 48, 24, 12, 6, 3, 2, 1, 0…, with the button following. One undo restored all 14.
  - With Multiply 0.75, scrubbing the top layer's Position Y down to 240 gave 240, 315, 371, 413…, 533 across the stack.
  - No page errors.

## Render Passes form (0.74.0)

- Kind: feature. Logged: v0.74.0 · 2026-12-12. Refers to `src/app/ctx.ts` (`FORM_FIRST`).
- (0.76.0) `file.importUsd`, `layer.usdVariant` and `layer.usdPrim` join `FORM_FIRST`; File > Import > USD Stage comes from the engine's menu table.
- (0.75.0) `material.assignComposition` joins `FORM_FIRST`, since it needs a source composition; the Composition menu's 3D Render Quality entries come from the engine's menu table.
- `render.aov` opens its command form first, since it needs an output path; the Layer menu's Mesh Recipe and Show Pass entries and Composition > Save Frame As > Render Passes come from the engine's menu table, so no panel code changed.

## Graph Editor: marquee, context menu, Keyframe Inspector, modifiers (0.81.0)

- Kind: fix and feature. Logged: v0.81.0 · 2026-12-14. Issue #55. Refers to `src/panels/graph.ts`, `src/panels/graph-side.ts`, `src/panels/keymenu.ts`, `src/panels/timeline.ts` (`tracksMenu`), `styles/vfx.css` (`fx-graph-body`, `fx-gs-*`).
- **Marquee.** A press on empty graph space used to send `keys.select []` and stop, so a drag did nothing. It now starts a `marquee` drag held in `GDrag`; `move` only updates the rectangle and redraws the canvas, and `up` sends one `keys.select` with every key whose square (value graph) or speed marker (speed graph) falls inside, `add` with Shift, Ctrl or Cmd. A click that moved under 3 px clears the selection as before (or keeps it when a modifier key is held). The box is drawn on the graph canvas, so no node is created or moved.
- **Right button.** `down` ignores every button but the primary one. Before, a right press ran the empty-space path and cleared the selection before `contextmenu` fired, and the canvas had no `contextmenu` listener, so the browser's own menu (Back, Forward, Reload) opened. The keyframe menu is now `keyframeMenu(ctx, ensure)` in `keymenu.ts`, shared word for word by the Timeline's track menu and the graph, so the two never drift. The graph adds Add Modifier, Bake Modifiers, Select All Keyframes (`keys.selectAll {visible}` with the graph's properties) and Deselect.
- **Inspector.** `GraphSide` is built once in the constructor and laid over the right of the graph body (absolute, 248 px), not beside it: the graph's x mapping is the Timeline's `toX`, and narrowing the canvas would push the late keys out of view. The bar's last button hides and shows it with `hidden`, so the canvas never resizes. `sync(data)` runs after every `ui.graph` load and patches: `setText`, `setValue` (skips a focused field), `setHidden`, `Scrub.set` (skips a field being typed in). Modifier cards are a `patchList` keyed by layer, property, id and kind, so a card is created once and its fields update in place; envelope points are a nested `patchList` keyed by index.
- Scrubs take a gesture key in `onBegin` and send it as `merge` with every write, and `onEnd` ends the gesture, so a drag of Amplitude or a key's value is one undo step.
- The key's Time field shows comp seconds and writes `keys.set {newTime}` in layer seconds, by the key's own comp to layer offset (`time - layerTime`), which is right for any layer that is not time-stretched.
- The interpolation list puts the eight interpolation kinds and the ten easing presets in two `optgroup`s. A preset choice sends `keys.easingPreset {preset, direction}`; changing the direction or a preset setting resends it with every current setting, since the engine replaces the whole easing.
- With modifiers on a property, `ui.graph` also returns `keyed` (the keyframes alone, Cycles included); it is drawn dashed at 45% under the live curve.
- New interface strings are English in every language until the translation tables get them.

## Small reports: inspector scroll, playhead keys, the comp outline (0.82.0)

- Kind: fix. Logged: v0.82.0 · 2026-12-15. Issue #58. Refers to `src/panels/graph-side.ts`, `src/ui/keys.ts` (`playheadMove`, `PLAYHEAD_PANELS`), `src/engine/pref-values.ts`, `src/ui/prefs.ts` (`steppers`), `src/panels/viewer.ts` (`draw`), `src/panels/viewer-aux.ts` (`paint`), `styles/vfx.css` (`fx-gs-top`, `fx-gs-scroll`, `fx-prefs-steps`).
- **Inspector scroll.** `.fx-gs` already had `overflow-y: auto`, but the Timeline's own `wheel` listener on its right side calls `preventDefault` for every wheel (it scrolls rows and zooms time), so the browser never scrolled the inspector. The inspector stops the wheel's propagation (passive, so the browser still scrolls it), and its sections live in `.fx-gs-scroll` under the selection line, which stays put. `scrollbar-gutter: stable` keeps the width from jumping when the bar appears.
- **Playhead keys.** The engine's command registry is the one source: Left and Right are `time.previousFrame` and `time.nextFrame`, Shift with them `time.back10` and `time.forward10` (which jump by the `timeline.shiftFrames` preference), Home and End `time.workAreaStart` and `time.workAreaEnd`, Page Up and Page Down `time.previousLayerKey` and `time.nextLayerKey`, so menus, the shortcut editor and the agents' command list show the same keys. `Keys.down` runs these eight commands from the shortcut table only while the Timeline, the Composition viewer, the Footage or the Layer viewer has focus, and leaves the keys alone elsewhere; a text field never sees them (the `Keys.down` guards stay first).
- **Steppers.** A preference row with `steppers: true` gets two small buttons beside its number field that step by one inside `min` and `max` and write the value like the field does. Only the jump uses it today.
- **Comp outline.** The edge was stroked in black at 60%, invisible on the black pasteboard of the OLED themes and close to it on the others. It is stroked in `--border-light`, the theme's own border colour, outside the comp rectangle, with the Transparency Grid on or off; the four-view panes do the same.

## Agent setup from the Start screen, providers, the dock, the titlebar, Android (0.82.0)

- Kind: fix and feature. Logged: v0.82.0 · 2026-12-15. Issues #57 and #59; sprint contracts C2, C3, C4, C5. Refers to `src/app/app.ts` (`agentSetup`), `src/ui/providers.ts`, `src/ui/titlebar.ts`, `src/ui/platform.ts`, `src/dock-adapter.ts`, `src/ui/native-menu.ts`, `index.html`.
- **Agent Activity and Setup.** It opened the Agents panel in the dock behind the Start screen, which covers the workspace, so nothing seemed to happen. `agentSetup` dismisses the Start screen first; Agent Workspace Layout and the dock's settings do the same.
- **Providers.** `ProvidersGroup` is mounted once into its own Settings section and patched in place (`paint` writes only the fields that differ; the provider list is rebuilt only when its ids change). Keys go to the engine (`/api/providers/key`) and never come back; the row shows whether one is stored and its last four characters. The Assistant panel posts one question at a time to `/api/assistant`, reserves its line before the answer arrives and writes the answer into that line.
- **Dock.** OpenCode and Ollama are further kinds in the adapter (`MoreKind`, `tabs().builtin`), with the shared dock folder untouched (its 2.2.0 contract: a kind not in its list needs no change there, and its status carries `label`). "Grok Build" is the adapter's string for the module's `grok` word. On Android the adapter offers no terminal kinds.
- **Titlebar.** `WindowControls` adds the window buttons to the existing title row and the Linux resize edges to the body, both hidden until `titlebar_get` says the window has no decorations; the class `has-own-titlebar` is set from `__FORMVFX_TITLEBAR` in `index.html` before the first paint, so the titlebar never jumps. On macOS a failed native menu build no longer brings the in-window menu bar back.
- **Android.** `__FORM_PLATFORM__` from the Android app becomes `data-form`, `data-form-os` and `data-form-keyboard` on the root before the app mounts; tablet and phone switch the control height tokens to touch sizes, and the menu row stays on every form factor (C4 as revised). A finished render's output name shares the file through the app.

## Vite 8.3.8 clears GHSA-p4f5-76q4-ffq7 (after 0.82.1, no version change)

- Kind: fix. Logged: after v0.82.1 · 2026-12-17. Refers to `package.json` (devDependencies vite) and `package-lock.json`.
- GHSA-p4f5-76q4-ffq7 (critical): Vite 8.3.0 to 8.3.6 lets a dev server exposed to the network run code sent to it, and `npm audit` failed CI on 8.3.5. Vite moves to 8.3.8, still an exact pin (`npm install --save-exact vite@8.3.8`); 8.3.8 is the newest 8.3 release, so the window stays on the minor it was built and checked with. The dev server was never exposed (`server.host` is false) and Vite does not ship in the app. The lockfile is npm's output; it also moves rolldown 1.2.15 to 1.2.19 and @rolldown/pluginutils 1.0.1 to 1.1.2.
- Verified: `npm ci`, `npm audit --audit-level=low` (0 vulnerabilities), `npm run build`, `setup/notices.py --check`.
