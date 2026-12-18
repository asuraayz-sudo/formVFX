# Changelog

## 0.82.3

A fix release that finishes the Discord report.

### Fixed

- Shapes: a Gradient Stroke set to Along Stroke or Across Stroke now runs from start to end with no line, fold or band anywhere. 0.82.2 still showed a pale fold where a segment shorter than the stroke is wide met its neighbours, a flat grey band in very sharp corners, and a closed path's start line off the corner. Now each corner's colour changes along the corner's bisector, a run of short segments or a tight curve folds into one point instead of overlapping, and a closed path's start and end colours meet on one straight line from the outer to the inner corner of its first point. Set Wrap Mode to Mirror with Repetitions 2 for a closed loop with no start line at all.

## 0.82.2

A small fix release, from a report on Discord.

### Fixed

- Shapes: a thick Gradient Stroke set to Along Stroke or Across Stroke is now one continuous shape. Before, it broke at every vertex: the outside of each corner was cut off, square pieces stuck out on the inside, the gradient stepped at the corners, the overlaps showed as lighter stripes below 100% opacity, and Line Join and Miter Limit did nothing. Now the corners follow Line Join (Miter up to the Miter Limit, Round or Bevel), the ends follow Line Cap, and the gradient runs smoothly by distance along the path, also round closed paths, curves and sharp turns. Tapered and wavy strokes get the same corners. The viewer and the Render Queue draw it the same.

## 0.82.1

A small fix release.

### Fixed

- Android: FormVFX for Android now carries FFmpeg, so movies and audio files work on the device. Before, there was no Android FFmpeg to carry and the Android build stopped.

## 0.82.0

Issues #57, #58 and #59.

### Added

- **FormVFX for Android** on Android 14 or newer (64-bit Arm): tablets, Samsung DeX, Chromebooks and phones. The same window and the same engine, with FormVFX's compositing engine built for Android. A wide window with a mouse gets the desktop layout; tablets and phones get touch-sized controls. A finished render's name in the Render Queue shares the file. FFmpeg ships inside the app. Claude Code, Codex, OpenCode and Grok Build start in Termux when Termux has them; the Agent button lists only those it finds, or the two steps to set Termux up. Built with `setup/build_android`.
- **Playhead keys** with the Timeline or the Composition viewer focused: Left and Right move one frame, Shift with them jumps 10 frames, Home and End go to the start and end of the work area, Page Up and Page Down go to the previous and next keyframe of the selected layers (every layer when none is selected).
- **Shift + Arrow Jump** in Settings, Composition, Timeline: the number of frames Shift moves, with up and down steppers beside the field (at least 1).
- **Providers** in Settings: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio and your own OpenAI-compatible address, each with its model and key. Keys stay in the system keychain, or on a device without one (Android, some Linux desktops) in an encrypted key file in FormVFX's data folder that only your account can read.
- **Assistant panel** (Window, Assistant): ask the chosen model to change the project; it works through FormVFX's own commands, one undo step each. It is off until you turn it on in Settings, Providers.
- **OpenCode and Ollama** in the agent dock and the Agent menu. OpenCode opens connected to FormVFX; Ollama opens your chosen local model. Agents, Set up OpenCode connects OpenCode for your account.
- **FormVFX's own titlebar on Linux and Windows**: the menus, the project name, the tools and the minimise, maximise and close buttons in one row. On Linux, Settings, Interface, Window, Use the desktop's titlebar brings the desktop's bar back.

### Changed

- Grok is now called Grok Build in the dock, the menus and the setup list.
- Page Up and Page Down now go to the previous and next keyframe instead of stepping one frame (Left and Right step frames), and Home and End go to the start and end of the work area instead of the composition; Go to Start and Go to End stay in the command search. The keyboard shortcut editor shows the new keys.
- On Android the menu row shows on every device size, touch-sized on tablets and phones.
- On macOS the menus are only in the menu bar at the top of the screen, also when that menu bar cannot be built.

### Fixed

- The installed FormVFX had no MCP server for agents FormPortal connects: `formportal app-mcp formvfx` found nothing to start. The installed app now answers `formvfx mcp` with no window.
- Agent Activity and Setup in the Agent menu did nothing from the Start screen. It now closes the Start screen and opens the Agents panel; Agent Workspace Layout does the same.
- FormVFX reads FormPortal's own setting for where apps are kept, so extensions and installs in a custom apps folder are found.
- The Keyframe Inspector beside the Graph Editor was cut off and the mouse wheel did not scroll it. Its settings now scroll under the selection line, with the wheel too.
- Left, Right, Home, End, Page Up and Page Down did not move the playhead in the Timeline.
- A black composition was invisible on the viewer's black background with Transparency Grid off. The composition's edge now always shows as a thin outline.

## 0.81.0

Issue #55.

### Added

- **Keyframe Inspector** in the Graph Editor: the selected keyframe's Time and Value, its interpolation (Hold, Linear, Bezier, Auto Bezier, Continuous Bezier, Catmull-Rom, Cubic Spline, Horizontal, or one of the ten easing presets with In, Out or In and Out), and the preset's settings: Strength, Overshoot for Back, Amplitude and Period for Elastic, Bounces and Bounciness for Bounce. The button at the end of the Graph Editor's bar shows and hides it.
- **Modifiers** on any number, point or colour property, live on top of its keyframes: Noise, Oscillator (sine, triangle, square, sawtooth), Envelope, Cycles (repeat, repeat with offset, mirror, before and after the keys), Limits and Audio. Each has Influence, a Dimension and an on switch, and they stack in order. The Graph Editor draws the keyframes' own curve dashed under the result. Bake Modifiers turns the result into keyframes.
- **Audio-driven properties:** the Audio modifier follows the loudness of a frequency band (bass, mids, highs, everything or your own range) of the composition's mix or one audio layer, with Multiplier, Offset, Threshold, Attack and Release, or sends a pulse on every beat its beat detector finds, with Sensitivity, Beat Gap and Beat Decay. Changing a setting changes the property at once; nothing is baked.
- Commands `prop.addModifier`, `prop.setModifier`, `prop.removeModifier`, `prop.moveModifier`, `prop.modifiers`, `prop.analyseAudio` and `prop.bakeModifiers`; `keys.easingPreset` takes `period`, `bounces`, `bounciness` and `amplitude`.

### Fixed

- Dragging on empty space in the Graph Editor did not draw a selection box. It now selects every keyframe inside the box; Shift, Ctrl or Cmd adds to the selection.
- Right-clicking in the Graph Editor cleared the keyframe selection and opened the browser's own menu (Back, Forward, Reload). It now opens the keyframe menu that the Timeline has, plus Add Modifier and Select All Keyframes.
- A layer's motion path in the Composition viewer showed no Bezier handles until a path was already curved, so a new two-keyframe path could not be bent. Every keyframe now shows its handles, and dragging one bends the path.

## 0.80.0

Issue #53.

### Added

- **Gradient Editor.** Edit Gradient... on a gradient's Colors row opens an editor with the gradient bar and its stops: click to add a stop, drag to move it or off the bar to remove it, set its Color, Opacity and Location, Reverse the stops, and preview live in the picture.
- **Gradient Offset, Repetitions, Wrap Mode (Constant, Repeat, Mirror), Invert, Bands and Band Interpolation (Linear, Nearest)** on Gradient Fills and Gradient Strokes, for all four gradient stroke types.
- **Taper Offset** slides a stroke's tapers along the path.
- **Dash 2, Gap 2, Dash 3 and Gap 3** on Gradient Strokes, as on Strokes.
- **Pick whips** in the Timeline: from a layer's Parent column onto another layer to parent it, and from any property row onto another property to link them with an expression.

### Fixed

- The taper and width profile were ignored by Gradient Strokes set to Along Stroke or Across Stroke.
- Dashes were ignored by Gradient Strokes, and by any stroke with a taper, width profile or wave.
- Trim Paths, Round Corners and the other shape operators placed below a tapered, waved or gradient stroke cut up its outline instead of its path. Such strokes are now built from the path after every operator has run.
- The Timeline's layer switches that are off (Shy, Collapse, Frame Blending, Motion Blur, Adjustment, 3D and the others) were drawn so faint they looked missing.
- Projects saved by earlier versions get the new settings when they are opened.

## 0.79.0

### Added

- **Width Offset** for variable width strokes: it slides the stroke's Width Profile along the path, and animating it makes the pattern travel. With it come **Profile Start** and **Profile End** (the part of the path the profile covers) and **Profile Repeat** (Clamp, Repeat or Mirror outside that part). They sit in each stroke's Taper group, shape Gradient Strokes along or across the stroke too, and appear in projects saved by earlier versions when they are opened.
- `shape.stroke.taper` now also sets `widthProfile`, `widthOffset`, `profileStart`, `profileEnd` and `profileRepeat`.

### Fixed

- The Width Profile, the taper lengths and Wave had no effect along straight segments: the width was only worked out at the ends of each straight piece, so a profile on a straight line drew a constant width and a 100 px taper stretched over the whole line. Strokes are now sampled every 3 px. Present since variable width strokes were added.

## 0.78.1

### Fixed

- Snapping did not work when resizing a layer in the viewer, which made it impossible to fit footage exactly to the composition (#51). Dragging a corner or side handle now snaps the handle to the composition's edges and centre, other layers' edges and centres, and guides, with the snap guide line, and Shift-proportional corner drags snap too. Ctrl (Cmd) turns it the other way, as for moves. The handle now follows the pointer from where you grabbed it, so a resize lands on exact values.

## 0.78.0

### Added

- **Multi-Edit in the Composition viewer.** With several layers selected, dragging one of them, or its scale or rotation handles, spreads the change over the others by the current Multi-Edit mode. Uniform moves them together and keeps each layer's own spacing. C, Ctrl+C, Up and Down work during the drag, as in the Timeline.
- **Multi-Edit for keyframes.** Dragging keys from several layers spreads the time offset by the mode: the layer whose key you grab moves by the full amount, the others by their share, rounded to whole frames. One undo step per drag.
- **Layer > Time > Reset Time Offset** (`layer.resetOffset`) lines the selected layers' start times up with the first selected layer again.
- For agents and scripts: `keys.transform` takes `active`, and `prop.multiSet` takes `deltas` (a change per layer).

## 0.77.0

### Added

- **Multi-Edit.** Select several layers, then drag one layer's bar in the Timeline to offset them all in time, or change a property on one of them to change the same property on all of them.
  - The Multi-Edit button at the bottom of the Timeline chooses how the change spreads: Uniform, Linear, Relative, Additive, Multiply, Periodic or Random.
  - The options are Proportional, Multiplier, Frequency, Signed, Seed and Amplitude.
  - While dragging, C picks the next mode and Ctrl+C the previous one, and Up and Down change the mode's setting. The layers update without releasing the mouse, and each drag is one undo step.
  - Agents and scripts use the same spreading through `multiEdit.set`, `layer.offset` and `prop.multiSet`.

## 0.76.1

### Fixed

- The macOS desktop build: the frozen engine could not unpack, because the bundled `python` folder clashed with the Python library file `Python` on the case-insensitive Mac disk, so `--selfcheck` exited 255 on both Apple silicon and Intel. The folder now ships as `formvfx_python`. Present since 0.71.0; Windows and Linux were not affected.

## 0.76.0

The release that completes the upgrade plan begun in 0.67.0: the rest of Phase 2 (0.73.0), Phase 3 (0.72.0), Phase 4 (0.74.0, 0.75.0) and Phase 5 (this release).

### Added

- USD stages (File > Import > USD Stage, `file.importUsd`): `.usd`, `.usda`, `.usdc` and `.usdz`, with sublayers, references and payloads from the stage's own folder, variant selections, point instancers and implicit shapes composed, and the stage's cameras and lights turned into formvfx cameras and lights. `stage.prims` lists what is in a stage; `layer.usdVariant` and `layer.usdPrim` switch variants and hide prims on the stage layer.

### Fixed

- Path-traced frames with parallel lights, or with no lights at all, came back empty.

See `docs/THREE_D.md`.

## 0.75.0

### Added

- 3D render tiers (Composition > 3D Render Quality, `render.quality3d`): Draft is formvfx's own 3D renderer, as before; Preview and Final path-trace the 3D layers with FormShot's renderer, with transparency, reflections, soft shadows and bounce light, denoised. Compositions and older projects start in Draft.
- Compositions as textures (Layer > Material > Composition as Texture, `material.assignComposition`): another composition's frame on a model, primitive or extrusion, lit or glowing, in every tier. Loops are refused.

See `docs/THREE_D.md`.

## 0.74.0

### Added

- FBX import, through FormShot's model reader: meshes, node transforms, materials and base colour textures.
- Mesh recipes (Layer > Mesh Recipe, `mesh.setGraph`): Catmull-Clark or bilinear subdivision, transform, copies on points or a grid, added primitives or models, texture coordinates projected from the camera, and smooth normals, on any model or primitive layer. Recipes carry them.
- Render passes (Composition > Save Frame As > Render Passes, `render.aov`): float EXR with depth, normals, motion, object ID and coverage, and Cryptomatte by layer name, for one frame or a range. Layer > Show Pass (`layer.aov`) and `comp.aovList` read them back; Vector Blur uses a motion pass when the footage has one.
- Live Link `frame.exr` with a `pass` list.

### Changed

- The engine now builds FormShot's `fsh-io` and `fsh-scene` from a pinned revision of its repository, fetched with the system git.

See `docs/THREE_D.md`.

## 0.73.0

### Added

- Typed sockets in recipes: besides pictures, value nodes carry numbers, points, colours and paths (math, sine, remap, clamp, quantise, smooth, wiggle, random, time and timecode, audio, tables, colour mixes, paths and path offsets). A recipe binds them to node settings; a wrong type is refused with nothing applied.
- Operators on any property (Animation > Add Operator, `proc.bind`): wiggle, sine, random, quantise, smooth, audio, table, remap or offset path on a mask, a shape group, a text animator, an effect or the transform, or a whole value graph. Remove Operator takes it off.
- Audio bands: Convert Audio to Keyframes takes a number of frequency bands and adds a slider for each; audio value nodes read them.
- Table sources: a data item's column drives a number or a colour over time, and two columns make a path (a line chart).
- GLSL Shader nodes read four inputs (`iChannel0` to `iChannel3`) and name their parameters with `// @param name default min max` lines.
- Layer > Replace Source with Procedural (`proc.replaceSource`).
- Effect Controls shows a Procedural section with each recipe's exposed settings; Effects & Presets lists the recipe library with thumbnails (`recipe.thumbnail`); the Composition Flowchart opens a recipe in the Recipe Editor on double-click; the Recipe Editor colours sockets by type and marks driven settings.
- Agents: a `proc_bind` tool, `recipe_build` with `values` and `binds`, and two new sub-skills in `formvfx-recipes` (node catalogue, token-lean patterns).

See `docs/RECIPES.md`.

## 0.72.0

### Added

- Layout panel (Window > Layout, `layer.layout`): align layers to the composition with a margin, to the selection or to a key layer, and space them evenly or with a fixed gap.
- Responsive Rules (Composition, `comp.responsive`): anchor groups of layers at once, matched by layer, name or label colour. Recipes can carry an anchor, so a responsive lower-third applies in one step.
- Vertical text (Paragraph panel > Vertical, or `direction` in `layer.setText`): columns from right to left, with Chinese, Japanese and Korean characters upright and Latin text turned sideways.
- Gradient strokes along the stroke and across it (Gradient Stroke > Type).
- Variable-width strokes: a Width Profile in every stroke's Taper group, such as `0:10, 0.5:100, 1:10`.
- Mesh Gradient Fill for shape layers: nine colours blended over the shape.
- Planar tracking: transform and stabilize modes beside corner pin, a confidence per frame with its inlier count, frames suggested for a keyframe by hand, and `track.planarAnalyze` and `track.planarApply`. Tracker Status shows the confidence over time.
- Live Link `audio` accepts `variant`.

See `docs/TYPE_AND_STROKES.md` and `docs/RESPONSIVE.md`.

## 0.71.0

The release that brings 0.67.0 to 0.70.0 together: plug-in hosting made solid, procedural recipes and nodes, responsive compositions, new model formats, and Python.

### Added

- Python: a `formvfx` package (standard library only) that drives the open project, and a `run_python` tool for agents, which runs a script in a separate process with a time limit and returns its output. See `docs/PYTHON.md`.
- The desktop engine runs scripts with `formvfx-engine --python script.py`, with the package ready to import.

## 0.70.0

### Added

- 3D model layers read STL (ASCII and binary), PLY (ASCII and binary, with vertex colours) and 3MF (with its base colour), beside glTF and OBJ. STL and 3MF are turned from Z-up to Y-up on import. Opening an FBX says it is not supported yet.

## 0.69.0

### Added

- Anchor to Frame (Layer > Transform, `layer.anchorToFrame`): a layer keeps its distance to the left, right, top or bottom edge, its offset from the centre, or its relative place when the frame size changes, with a minimum margin and optional scaling with the frame. Nothing moves at the size you anchored at.
- Aspect Variants (Composition, `comp.aspectVariants`): other sizes of the same composition, from presets (16:9, 9:16, 1:1, 4:5, 4:3) or your own, with per-variant changes to a layer's visibility, position, scale or text size.
- Render Variants (Composition, `comp.renderVariants`): one Render Queue item per variant. `renderQueue.add` takes `variant` too.
- Live Link: `variants` in `/api/link/info`, and `variant` on `info` and `frame.png`. FormEncoder 0.16.0 queues one row per variant.
- Vector Blur (Blur & Sharpen): blurs along the optical flow from each frame to the next, or shows the motion vectors. Extract Motion Vectors (Animation, `track.extractMotionVectors`).
- Track Planar Surface (Animation, `track.planar`) is a registered command, so agents and scripts can use it; its answer lists the frames to key by hand.
- A `responsive` guide topic for agents. See `docs/RESPONSIVE.md`.

### Fixed

- Layer > New > Procedural Layer, Effect > Apply Recipe and Effect > Effects to Recipe were registered in 0.68.0 but missing from the menus.
- Composition Settings no longer moves anchored layers a second time when the size changes.

## 0.68.0

### Added

- Procedural recipes: a graph of effects that sits on a layer as one effect, saves with the project and undoes in one step. Any effect is a node; new recipe nodes are Solid Colour, Transparent, Layer Input (another layer of the composition, with no precomposition), Blend Inputs, Matte From Input, Displace By Input, Transform Image and GLSL Shader. Effect > Apply Recipe applies one from a form. See `docs/RECIPES.md`.
- Layer > New > Procedural Layer, and Effect > Effects to Recipe, which turns a layer's effects into one recipe without changing the picture.
- The Recipe Editor panel (Window > Show Recipe Editor): the selected layer's recipe as nodes and links, wiring by clicking ports, a live preview of any node, and the recipe library with Apply. A recipe's menu in Effect Controls has Edit Recipe Graph.
- 21 built-in recipes (backgrounds, textures, lightning, film and retro looks, glows, duotone, distortions, reveals, a shader plasma, mosaic tiles), and a recipe library of your own in `~/.formvfx/recipes` with save, export, import and compare.
- The GLSL Shader node runs a fragment shader on the graphics card, with the layer and a second input as textures, four keyframable parameters and a colour; mistakes are reported with their line number.
- Commands `recipe.list`, `.describe`, `.apply`, `.build`, `.validate`, `.save`, `.export`, `.import`, `.diff`, `.fromSelection`, `layer.newProcedural` and `proc.nodeKinds`, `.graph`, `.preview`, `.add`, `.remove`, `.connect`, `.disconnect`, `.set`, `.expose`.
- Agents: MCP tools `recipe_list`, `recipe_describe`, `recipe_apply`, `recipe_build`, `recipe_validate`, `recipe_save`, `proc_graph` and `proc_preview`, a `recipes` guide topic, and the `formvfx-recipes` skill, installed with the formvfx-harness skill by `./formvfx agents install` and in the agent workspace.

### Changed

- The Generate effect category is now called Procedural. Effect ids are unchanged, so projects and scripts keep working.

## 0.67.0

### Added

- OpenFX plug-ins that render with OpenGL work on Linux, macOS and Windows: formvfx opens an offscreen OpenGL context from the system's own libraries and hosts the OpenFX OpenGL render suite. Preferences, Plug-ins, OpenGL Plug-ins chooses when it is used: only when a plug-in needs it (the default), whenever a plug-in offers it, or never.
- Check Plug-ins (Window > Extensions, `effect.plugins.check` and `effect.plugins.checkStatus`, `./formvfx plugins check [PLUGIN]`): renders every OpenFX plug-in in its own process at three sizes and with each parameter moved once, and reports what works, what fails and why, and which parameters change the picture. It runs in the background and a plug-in that crashes or hangs cannot stop formvfx.
- OpenFX plug-ins installed at more than one version show once, at the newest; an effect remembers the major version it was made with and keeps using it, so a new major version of a plug-in does not change older projects. `effect.plugins.list` lists every installed version and what each plug-in last rendered with.
- The Extensions panel lists OpenFX plug-ins with their versions.
- Load Time Limit and Check Time Limit in Preferences, Plug-ins.

### Fixed

- Drag and drop works in the Windows desktop app again: footage into the Timeline and viewer, effects onto layers, and files from the file manager.
- OpenFX bundles are loaded and described in a separate process with a time limit before they load in formvfx, so a bundle that hangs or crashes while loading no longer stops formvfx from starting; it is listed with the reason.
- Plug-ins built on the OpenFX support library, such as a large set of image, text and distortion effects, loaded none of their effects (status 4); formvfx now sets the standard parameter properties they read. Shader-based plug-ins that needed a host property formvfx did not set load too.
- A plug-in that crashes on its test render holds back only itself, not every other effect in its bundle.
- Reasons for plug-ins that failed inside a bundle that otherwise loaded were lost; `effect.plugins.list` shows them again.
- A Linux plug-in built for a newer system C library says which version it needs and which the computer has.

## 0.66.0

### Added

- Interpolation modes Catmull-Rom, Cubic Spline, Horizontal, Broken Tangents and custom tangents (`keys.interpolation`), in the Timeline keyframe menu under More Interpolation.
- Named easing presets: Sine, Quad, Cubic, Quart, Quint, Expo, Circ, Back, Elastic and Bounce, each In, Out or In and Out, with strength and, for Back and Elastic, overshoot (`keys.easingPreset`, `keys.easingInfo`). Animation > Easing Presets and the keyframe menu. A preset saves with the project and exports to Lottie as a key per frame.
- Plug-in Library Folders in Preferences, Plug-ins: where OpenFX bundles find libraries that are not inside them.
- `./formvfx agents install` and the Agents panel set Grok up for your account (`~/.grok/config.toml` and `~/.grok/skills`); the panel also gains Set up Antigravity.

### Fixed

- OpenFX bundles copied out of another program's folder load again: libraries they link into that program's `lib` folder are found there, beside the bundle, or in the new preference, and a library found nowhere is named in the error.
- An OpenFX plug-in that crashes on its first render no longer stops formvfx: the first render is tried in a separate process, and a plug-in that dies there is refused with the reason and skipped at the next start.
- OpenFX images go to plug-ins bottom row first, with a positive row stride, in 64-byte aligned memory, which plug-ins with aligned SIMD loops or that ignore the stride expect.
- A plug-in that refuses to load with status 4 now says what it needed, such as OpenGL rendering, which formvfx does not host yet.

## 0.65.0

### Added

- Grok (Grok Build's `grok` program) is the fifth agent program: a dock tab with its own MCP entry, Start Grok in the Window menu and the Agent button's menu, and the finder knows its install folders.
- An Install button for each agent program that is not on the computer, in the dock's More agents row and in Claude Code's note, and Install commands for all five in the command palette. One click runs the maker's own installer for this system in a terminal tab with the command shown, and the program opens when the install ends.
- The dock opens on Claude Code when it is installed (shared dock module 2.3.0; shared finder 1.2.0).
- Interface size: 75, 90, 100, 110, 125 and 150% or a custom value from 50 to 200% in Preferences, Interface; Zoom In, Zoom Out and Actual Size under View, Interface Size, in the command palette and on Ctrl or Cmd with + - 0. The desktop app uses the window's own page zoom and applies the saved size before the window paints.
- 26 themes: FORM-DARK and the light Paper, Mist, Sage and Blossom are new. New users start on FORM-DARK with the FormVFX accent. Existing users keep their saved theme and accent and can switch at any time; themes no longer offered stay exactly as they were for anyone who chose them.
- Text on the accent colour turns black or white by contrast, so buttons, chips and highlights stay readable with any accent.
- Linux AppImage: FormVFX adds itself to the applications menu with its icons on first start, says so once with a Remove button, and Preferences, General can turn it off at any time.
- The Home side panel opens with the FormVFX mark, its name and "by nodemode.ai".

### Fixed

- Linux AppImage no longer crashes at start on Wayland desktops; it uses the system's Wayland libraries when present; FORMVFX_BUNDLED_WAYLAND=1 keeps the AppImage's own copies; deb, rpm and Flatpak are not affected.
- Windows: Claude Code and Chat start when `claude` is a batch file: the system note goes through a file, paths with spaces fall back to short or relative names, and a first prompt the command interpreter would refuse is typed into the tab when it is ready.
- Chat sends your message to Claude Code on standard input, never as a command-line word, so quotes, `&`, `%` and brackets arrive as typed.
- Windows: the Terminal tab starts your shell when COMSPEC is quoted or missing.
- Windows: the installer ends a running engine before it replaces or removes its files.
- AMOLED Black is true black on every surface.
- Start Antigravity is translated in all 23 languages.
