# formvfx manual

formvfx is a motion graphics and visual effects compositor: a project of footage and compositions, layers on a timeline, properties you keyframe, effects stacked on a layer, and a Render Queue. This manual walks through the application by area. Menu paths are written as Menu > Item; every item is also a command you can search with Cmd or Ctrl+K and that agents can run (its id is in brackets where it helps).

## The window

- **Title bar** · the menus (File, Edit, Composition, Layer, Effect, Animation, View, Window, Help), the open project's name, the workspace menu, undo and redo, command search, the Agent button (the Terminal, Claude Code, Chat, Codex, Cursor, Antigravity, Grok Build, OpenCode, Ollama, the Assistant and the Agent workspace) and Settings. On Linux and Windows this is the window's only titlebar, with minimise, maximise and close at the right; on Linux, Settings > Interface > Window > Use the desktop's titlebar puts the desktop's bar back above it. On macOS the menus are in the menu bar at the top of the screen.
- **Playhead keys** · with the Timeline or the Composition viewer focused, and no text field in use: Left and Right move one frame, Shift with them 10 frames (Settings > Composition > Timeline > Shift + Arrow Jump, at least 1), Home and End go to the start and end of the work area, Page Up and Page Down to the previous and next keyframe of the selected layers, or of every layer when none is selected.
- **Providers and the Assistant** · Settings > Providers holds the language model providers (OpenCode and OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio and your own OpenAI-compatible address) with their model and key; keys stay in the system keychain, or without one in an encrypted key file in FormVFX's data folder. With the Assistant turned on there, Window > Assistant asks the chosen model to change the project with FormVFX's own commands.
- **Toolbar** · selection, hand, zoom, orbit, pan behind, the shape tools (rectangle, rounded rectangle, ellipse, polygon, star), the pen, the type tool, brush, clone stamp and eraser, Roto Paint and the puppet tools. A shape tool with a non-shape layer selected draws a mask instead.
- **Panels** · Project, Composition (the viewer), Timeline, Effect Controls, Effects & Presets, Info, Preview, Align, Character, Paragraph, Tracker, Render Queue, Template Controls, Flowchart, History, Audio, Footage, Media Browser, Brushes, Paint, Selection-Aware-Fill, Color Scopes, Markers, Metadata, Motion Sketch, Smoother, Wiggler, Progress, Learn, Chat, Terminal, Agents, Live Link and Generate with Comfy. Window > Panels opens any of them; drag a tab onto another group to dock it there, or use Undock Panel from the tab's menu; the backtick key maximises the focused panel.
- **Workspaces** · Default, Animation, Effects, Text, Motion Tracking, Agent and Minimal (Window > Workspace or the title bar). Save Changes to this Workspace and Save as New Workspace keep your layout.
- **Language** · Settings > Interface > Language: 26 languages, English by default. The whole interface changes in place, including menus and effect names.
- **Shortcuts** · Edit > Keyboard Shortcuts shows the keyboard by modifier, searches, records new shortcuts, loads presets and imports or exports a set; conflicts are flagged.

## Projects and footage

- File > New > New Project, Open Project, Save, Save As, Increment and Save, Revert. Projects are `.fvxproj` files; File > Save As > Save a Copy As XML writes a readable `.fvxprojx` twin. Projects from earlier formvfx releases (`.ecproj`, `.ecprojx`) open as imports. Auto-save runs in the background.
- File > Import > File, Multiple Files, Placeholder, Solid, Lottie, Timeline (XML, FCPXML, OTIO, EDL), Vanishing Point, Motion Graphics Template and Data. Footage covers video and audio (through FFmpeg when it is installed), stills, numbered image sequences, OpenEXR (any layer), PSD documents (merged, one layer, or a composition with its groups as precomps), PDF and .ai pages, SVG and Lottie. `.aep` projects and `.mogrt` templates open too.
- Interpret Footage sets frame rate, alpha, loops and pixel aspect; proxies are set, used and created from File > Set Proxy, Use Proxy and Create Proxy.
- File > Dependencies collects files, consolidates footage, removes unused footage and reduces the project; the Find Missing command (Cmd or Ctrl+K) lists missing footage, effects and fonts.
- The Media Browser shows folders with numbered stills grouped as sequences; the Footage panel trims a clip and edits it into the active composition (Overlay and Ripple Insert).

## Compositions and layers

- Composition > New Composition sets size, frame rate, duration and background. Composition Settings changes them later; Duplicate Composition, Trim Comp to Work Area and the crop commands work on the active composition.
- Layer > New adds Text, Solid, Light, Camera, Null Object, Shape Layer, Adjustment Layer, Selection-Aware-Fill Layer and 3D Primitive (cube, sphere, plane, torus, cone, cylinder). Drag footage from the Project panel into the Timeline or viewer, or use File > Add Footage to Comp.
- With Snapping on (the checkbox at the right of the toolbar), moving a layer or dragging its scale handles in the viewer snaps its edges and centre to the composition's edges and centre, to other layers' edges and centres, and to guides, with a line in the accent colour where it snaps. This works the same for footage, solids, text and shapes. Hold Ctrl (Cmd on macOS) while dragging to turn snapping the other way for that drag. Scale handles snap when the layer is 2D and not rotated at an angle (0, 90, 180 or 270 degrees).
- Each layer has switches (video, audio, solo, lock, shy, collapse, quality, effects, frame blending, motion blur, adjustment, 3D), a blend mode (39 modes), a parent and a track matte. Layer > Pre-compose moves layers into a precomp.
- Layer > Time: time stretch, time remapping, freeze frames and time reversal. Layer > Frame Blending includes Pixel Motion.
- Layer > Layer Styles: the nine styles with Blending Options and Global Light.
- Edit > Split Layer, Lift Work Area and Extract Work Area cut layers by time. Layer > Markers and the Markers panel add markers with chapters, URLs, cue points and protected regions.

## The Flowchart

Composition > Composition Flowchart shows the composition as a graph and works as a node editor.

- Turn on **Layers** to see each layer as a node. Drag a layer's link port onto another layer to parent it; drag its matte port onto another layer to use it as the track matte. Click a link to remove or change it.
- Turn on **Effects** to see each effect as its own node between a layer's source and the layer, in stack order. Drag an effect onto another effect of the same layer to reorder the stack. Right-click a layer for Add Effect; right-click an effect for Effect Enabled, Move Earlier, Move Later, Duplicate Effect and Remove Effect.
- An effect with a layer parameter (Displacement Map, Set Matte and others) has a link port: drag it onto a layer to use that layer, and remove it from the link's menu.

## Animation

- Select a layer and press P (position), S (scale), R (rotation), T (opacity) or A (anchor point); click a property's stopwatch to start keyframes and change the value at another time to add one. Keyframes take linear, Bezier, hold and roving interpolation, with speed and influence eases (Animation > Keyframe Interpolation and Keyframe Velocity).
- The Graph Editor (in the Timeline) edits value and speed curves. Separate Dimensions splits position into X, Y and Z.
  - Drag on an empty part of the graph to draw a selection box around keyframes; Shift (or Ctrl, Cmd) adds to the selection, and a click on empty space clears it.
  - Right-click a keyframe for its interpolation, Easing Presets, Easy Ease, Copy, the selection commands and Delete; right-click anywhere for Select All Keyframes and Add Modifier.
  - The Keyframe Inspector on the right (the panel button at the end of the Graph Editor's bar shows and hides it; its sections scroll under the selection line, with the wheel too) sets the selected keyframe's time and value, its interpolation (Hold, Linear, Bezier, Auto Bezier, Continuous Bezier, Catmull-Rom, Cubic Spline, Horizontal, or an easing preset with its direction) and the preset's own settings: Strength, Overshoot for Back, Amplitude and Period for Elastic, Bounces and Bounciness for Bounce.
  - **Modifiers** sit on top of a property's keyframes and change the curve live; nothing is baked, and the graph shows the keyframes' own curve dashed underneath. Add them from the inspector's Add Modifier list or the graph's right-click menu: **Noise** (smooth random wobble: amplitude, frequency, detail, roughness, seed), **Oscillator** (sine, triangle, square or sawtooth wave with amplitude, frequency, phase, offset and pulse width), **Envelope** (scales the curve around a reference value through points in time), **Cycles** (loops the keyframes before and after their span: repeat, repeat with offset or mirror, a number of times or forever), **Limits** (a minimum and a maximum) and **Audio** (the loudness of a frequency band, or a pulse on each beat found in it, from the composition's mix or one audio layer, with multiplier, offset, threshold, attack, release and the beat detector's sensitivity, gap and decay). Each has Influence, a Dimension (all, or one of X, Y, Z) and an on switch, and Noise, Oscillator and Audio add to, multiply or replace the value. The stack runs from the top; Cycles always works on the keyframes first. Bake Modifiers in the right-click menu turns the result into one keyframe per frame. When the audio changes, press Analyse on the Audio modifier.
- In the Composition viewer the composition's edge always shows as a thin outline in the theme's border colour, with the Transparency Grid on or off, so a black composition stays visible on a black pasteboard.
- In the Composition viewer, a selected layer's motion path shows a handle on each side of every keyframe, also for a path that is still straight; drag one to bend the path, Alt-drag to move one side alone.
- Multi-Edit spreads one change over several selected layers. Select the layers, then drag one layer's bar in the Timeline to offset them in time, or change a property on one of them (in the Timeline or Effect Controls) to change the same property on all of them. The Multi-Edit button at the bottom of the Timeline picks how the change spreads:
  - **Uniform** gives every layer the same value. It changes only the parts of the value you edited, so setting Y leaves each layer's X alone. Time offsets move every layer by the same amount.
  - **Relative** adds the same change to each layer's own value.
  - **Linear** fades the change from the layer you drag down to none at the layer furthest away in the stack. With **Proportional** on, both end layers stay still.
  - **Additive** gives the next layer twice the change, the one after three times, and so on.
  - **Multiply** gives each layer the Multiplier times the change of the one before it. 0.5 halves it at each step, a negative value alternates direction, and a value above 1 makes the change grow.
  - **Periodic** spreads the change as a wave, with the Frequency in waves per layer.
  - **Random** gives each layer a random part of the change, set by the Seed and Amplitude.
  - **Signed** lets Periodic and Random move layers both ways. Turned off, they move only in the direction you drag.
- While you drag, C moves to the next mode and Ctrl+C to the previous one, and Up and Down change the current mode's Multiplier, Frequency or Seed. The layers update at once without releasing the mouse, and the whole drag is one undo step.
- Multi-Edit also works in the Composition viewer. With several layers selected, dragging one of them, or its scale or rotation handles, spreads the change over the others by the current mode. Uniform keeps each layer's own spacing while moving them together. The Pan Behind tool still works on one layer at a time, because it has to keep each layer's position in place.
- Dragging keyframes from several layers at once spreads the time offset too: the layer whose key you grab moves by the full amount and the others by the mode's share, rounded to whole frames. C, Ctrl+C, Up and Down work here as well.
- Layer > Time > Reset Time Offset lines the selected layers' start times up with the first selected layer again, undoing any stagger.
- Animation > Keyframe Assistant: Convert Audio to Keyframes, Easy Ease, Exponential Scale, Sequence Layers, Smart Mask Interpolation, RPF Camera Import and Time-Reverse Keyframes. The Wiggler, Smoother and Motion Sketch panels do what their names say.
- Animation > Behaviors stacks procedural motion on a property (Wiggle, Oscillate, Spring, Bounce and three loops) without baking keyframes; Link Data to Property drives a property from an imported CSV or JSON column.
- Animation > Rigging > Create Two-Bone IK builds a limb with an FK switch; Animation > Physics > Bake Physics simulates 2D bodies and bakes keyframes. Layer > Cloner > Create Cloner repeats a layer with live per-copy offsets.
- Animation presets: Save Animation Preset and Apply Animation Preset (`.fvxpreset`, and `.ffx`), and Browse Presets.

## Text

- The type tool or Layer > New > Text makes point text; drag with the type tool for paragraph text. The Character and Paragraph panels set font, size, tracking, leading, colour, stroke, OpenType features, variable font axes and alignment, by character range.
- Animation > Animate Text adds animators (position, scale, rotation, opacity, colours, tracking, blur, character offset and value, line spacing, variable axes, and for extruded text Front, Bevel and Side Color); Add Text Selector adds range, wiggly and expression selectors. Text follows a mask path from Path Options, and Enable Per-character 3D gives each character its own 3D transform.
- Effects & Presets > Animation Presets has the 169 text presets.

## Shapes, masks and paths

- Shape layers hold groups of paths, fills and strokes; Add (in the Timeline) inserts every standard shape operator: Merge Paths, Offset Paths, Pucker & Bloat, Repeater, Round Corners, Trim Paths, Twist, Wiggle Paths, Wiggle Transform and Zig Zag. Strokes can be dashed, tapered and wavy.
- Variable width strokes: each stroke's Taper group sets Start and End Length, Width and Ease for the ends, and a Width Profile for the whole length, written as position:width pairs in percent, for example `0:20, 50:100, 100:20` (thin, full in the middle, thin). Width Offset slides the profile along the path; animate it to make the pattern travel. Profile Start and Profile End set the part of the path the profile covers, and Profile Repeat chooses what happens outside it: Clamp holds the end widths, Repeat starts the profile again, and Mirror runs it backwards. The profile also shapes Gradient Strokes set to Along Stroke or Across Stroke. Taper Offset slides the start and end tapers along the path (on a closed path they wrap round).
- Gradient Strokes take everything a plain Stroke does: the taper, the width profile and offsets, Wave, and up to three dash and gap pairs, with the dashes cutting the whole tapered, coloured stroke. Shape operators below a stroke, such as Trim Paths, Round Corners or Offset Paths, act on the stroke's path, and the taper, dashes and gradient follow the result.
- Gradient Fills and Gradient Strokes share these settings: Gradient Offset slides the colours along (in percent of the gradient), Repetitions repeats them, Wrap Mode chooses Constant, Repeat or Mirror past the ends, Invert flips them, and Bands with Band Interpolation set how many colour steps there are: Linear blends between the steps, Nearest gives flat cells. Animate Gradient Offset to make stripes travel.
- Edit Gradient... (on any gradient's Colors row, in the Timeline or Effect Controls) opens the Gradient Editor: click below the bar to add a stop, drag a stop to move it or down off the bar to remove it, and set the selected stop's Color, Opacity and Location. Reverse mirrors the stops. With Preview on, the picture follows every change; Cancel puts the gradient back.
- Pick whips: drag the spiral next to a layer's Parent menu onto another layer to parent it, or drag the spiral at the end of a property's row onto another property (on the same layer or another) to link the first to the second with an expression. Escape cancels the drag.
- Paste SVG to get shape layers; Layer > Create makes shapes or masks from text and shapes from a vector layer; Layer > Auto-trace traces a layer's alpha into masks.
- Layer > Mask: new masks, modes, inversion, locking. Masks take variable feather points and their own motion blur. Window > Create Nulls from Paths links path points and nulls.

## Rotoscoping, paint and puppet

- Open a layer (Layer > Open Layer) and use the Roto Paint tool to stroke the foreground; propagation follows it through the layer, Classic, with MobileSAM, or with SAM 2.1 (which remembers earlier frames). Object Matte selects an object with one click.
- The brush, clone stamp and eraser paint on a layer; strokes keep their durations and blend modes. The Selection-Aware-Fill panel fills a masked area from the surrounding frames.
- The puppet tools place position, starch, overlap, bend and advanced pins; pins can be recorded.

## Effects

- Effect > [category] or Effects & Presets (search by name) applies one of 306 effects in 21 categories; Effect Controls edits its parameters; the effect's point parameters show handles in the viewer. Effect > Apply Last Effect and Remove All work on the selection.
- Effect > Load Plug-in... loads WebAssembly effect plug-ins and OpenFX plug-ins (`.ofx.bundle`, the effects other OpenFX hosts load); see [`PLUGINS.md`](PLUGINS.md). OpenFX effects that draw on-screen handles through the OpenFX draw suite show them in the viewer, and dragging them changes the effect as one undo step.

## 3D

- Turn on a layer's 3D switch, add a camera and lights (parallel, spot, point, ambient, environment). Layer > Material sets how layers take light: shadows, light transmission, ambient, diffuse, specular, metal, reflections (intensity, sharpness, rolloff), transparency (with rolloff) and index of refraction.
- Composition Settings > 3D Renderer chooses Classic or Advanced. Advanced intersects layers per pixel, draws models, and extrudes: Layer > Geometry Options sets bevel style and depth, extrusion depth and the bevel and side colours of text and shape layers.
- Reflective surfaces show the environment (an Environment light or an environment layer, Layer > Environment Layer) and the other 3D layers that have Appears in Reflections on. Transparent surfaces bend what is behind them by their index of refraction.
- Import glTF, GLB or OBJ models; Layer > Material > Import MaterialX... gives a model, primitive or extruded layer a MaterialX material.
- View > Switch 3D View, Look at Selected Layers and the 1, 2 and 4-view layouts; Layer > Camera has depth of field links, Create Orbit Null and Create Stereo 3D Rig; Composition > VR creates 360 environments and extracts cubemaps.

## Tracking

- Animation > Track Motion, Stabilize Motion, Track Mask, Track this Property, Wrap Stabilization and Track Camera; the Tracker panel shows the analysis and applies tracks to a target. Planar tracking, face tracking (outlines, features and measurements) and the 3D Camera Tracker (which creates cameras, nulls, solids, text and a shadow catcher on its points) run as background jobs listed in the Progress panel.

## Expressions and scripting

- Alt-click a stopwatch (or use the property's menu) to write an expression; the pick whip links properties. Expressions run on formvfx's own interpreter with the standard expression object model, `sampleImage`, regular expressions and the text style API; errors show and fall back to the keyframed value.
- File > Scripts runs `.jsx` scripts against the standard compositor scripting object model and installs ScriptUI panels; Window > Extensions installs CEP extension panels.

## Preview

- Space plays a RAM preview with audio (Composition > Preview > Audio). While you work, the work area renders into the preview cache when idle (Composition > Preview > Cache Frames When Idle); a green strip on the time ruler marks cached frames, and scrubbing shows them at once.
- View > Fast Previews > Adaptive Resolution lowers the viewer's resolution while you drag the time indicator on a heavy composition and restores it when you let go; Draft, Fast Draft and Wireframe are there too. View > Take Snapshot, Show Snapshot, guides, grid, rulers, channels, exposure and the region of interest are available; Split with New Locked Viewer keeps one view fixed.
- Color Scopes shows waveform, parade, vectorscope and histogram.

## Rendering and export

- Composition > Add to Render Queue, then Render in the Render Queue panel. Render Settings set quality, resolution, proxies, effects, motion blur, frame blending, fields and time span; each item takes several output modules (H.264, HEVC, AV1, ProRes 422 to 4444 XQ, WebM, GIF, PNG, JPEG, TIFF and EXR sequences, WAV, AIFF) with templates. Renders run in the background.
- Composition > Save Frame As writes a still, PSD layers or a layered EXR; Pre-render and Save Current Preview render to a file. File > Export writes Lottie JSON, editor timelines (XML, FCPXML, OTIO, EDL) and Slices from Guides. File > Watch Folder renders projects dropped into a folder.
- Composition > Export as Motion Graphics Template and the Template Controls panel build templates (`.fvxtemplate` and `.mogrt`) with Primary Properties and Media Replacement.

## Colour

File > Project Settings sets 8, 16 or 32 bits per channel, the working space (sRGB to ACEScg) with Linearize Working Space and 1.0-gamma blending, and the colour engine (formvfx's own or OCIO with ACES 1.3 built in or any `.ocio` config). View > Use Display Color Management and Simulate Output check the result; Interpret Footage assigns footage profiles; output modules tag HDR (PQ, HLG) renders.

## Live Link

In the Project panel, Export Live Link Clip writes a `.fvxlink` for a composition; an editor such as formcut plays it live without rendering. Links survive a moved or renamed project and a renumbered composition. Window > Live Link lists what is being served, relinks and errors.

## Generate with Comfy

Window > Generate with Comfy sends a layer to a ComfyUI server you run yourself, runs one of its workflows on it and brings the result back as footage. formvfx does not ship ComfyUI or any model; the panel only talks to the server whose address you give it.

- **Install the pack.** Put the Comfy-FormBridge-Suite pack in ComfyUI's `custom_nodes` folder and restart the server. Without it the panel says Comfy answers but the pack is not installed, and the workflow list stays empty. A server older than the pack's minimum says which version it needs.
- **Server address.** Type the address (the default is `http://127.0.0.1:8188`) and press Test or Enter. The address is saved in `comfy.json` in formvfx's data folder and is the only setting; when it works the panel reads "Connected" with the server's version, the pack's version and the graphics device. The panel fetches nothing until it is shown.
- **Workflows.** The Workflow list is whatever the pack offers: stills (erase what a mask covers, add what a prompt describes, relight from painted strokes, find an object's mask, upscale), a caption for a picture, and shots (clean a shot, carry an edited first frame through it, animate one picture, make a fluid shot from keyframes, track an object into a matte, upscale a shot, turn an SDR shot into scene-linear EXR). A line under the picker says what the chosen workflow does. Its other values (prompt, seed, strength, size as `1024x576`, points as `x,y x,y`) appear as fields and keep what you typed when you switch workflows.
- **Readiness.** Under the picker the panel says "Ready to run." or why not: node packs to install into `custom_nodes`, node types missing on the server, and each missing model with its file name, size, where it comes from (and when to accept its terms first) and the folder to put it in. Workflows that are not ready are marked "(not ready)" in the list. formvfx never downloads models for you.
- **Source.** The source is the layer selected in the Timeline over the composition's work area; the panel shows its name and frame range, or asks you to select a layer. A footage layer with no effects or masks sends its own file; anything else is rendered frame by frame from the work area first (as a PNG sequence, or EXR in a 32-bit project).
- **Masks and keyframes.** A workflow with a mask slot takes the second selected layer as the mask (select the source first, then the mask layer; the panel names both), and the mask is rendered from that layer, never from the source. A keyframe workflow sends stills of the source at frames 0, 8, 16 and so on of the work area, each a multiple of 8 from its start.
- **Run.** Run sends the plate and the values and follows the job: waiting in the queue (with the position), then Running with the step, a preview that fills its reserved space, and the seed used. A repeat of an identical job comes back at once marked as reused.
- **Results.** When the job is done the files are saved in a `Footage/comfy-<job>` folder next to the project (or in formvfx's data folder when the project is unsaved) and imported. Each result becomes a footage layer above the source layer, starting where the source starts; when a workflow returns a matte as well as a picture, the matte becomes its own layer and the picture layer uses it as a luma track matte (white keeps). The whole landing is one undo step.
- **Retry, Cancel.** Retry with another seed runs the same job again with a new seed; Cancel stops a queued or running job. Closing or hiding the panel only pauses the display; showing it again picks the job back up.
- **Agents.** `comfy_status`, `comfy_workflows` and `comfy_job` read, and `comfy_run` asks first in the window; agents use the saved address and cannot change it or pass a file path. `guide comfy` explains the loop.

## Agents

- The terminal dock sits under the panels, or at their right from the side button in its head; Cmd or Ctrl+J shows and hides it, and programs keep running while it is hidden. Its buttons open a new shell tab (plus), the Chat tab (speech bubble) and a Claude Code tab (robot), restart the current tab, or hide the dock. Window > Start Claude Code (Shift+Cmd or Ctrl+J) opens a Claude Code tab already connected to this window; the line under the dock sends it a request in plain words. Window > Chat with Claude (Alt+Cmd or Ctrl+J) opens the Chat tab, which streams the answer in formatted text with each tool it uses, shows how much of Claude's memory the conversation uses and what it cost, and moves a conversation to or from a Claude Code tab. Every change an agent makes is an ordinary undo step.
- Codex and Cursor start from the dock's More agents button when they are installed; the Agents panel sets the clients up for your account. Outside agents ask once in the window before their first change. See the wiki's Agents page and `.claude/skills/formvfx-harness`.

## Extensions

- Form extensions add panels and commands. Install them with FormPortal (Extensions > Manage in FormPortal) or run one you are making in form.ext; formvfx notices either within two seconds while its window has focus, or at once with Extensions > Reload Extensions.
- The Extensions menu, between Window and Help, lists each extension's commands as `Name: Command`, then Extensions Panel, Reload Extensions and Manage in FormPortal. The command palette lists the same commands under Extensions.
- The Extensions panel shows one row per extension: version, source (Catalogue, File or Development), what it may do, and its state. Ready runs; Needs Permission asks the first time you open or run it; Refused says why (made for another app, a newer extension API, a newer formvfx needed). A development row shows its folder. Below the rows are the HTML panels from Window > Extensions and the effect plug-ins, so everything that extends formvfx is in one place.
- The first time a version is opened, formvfx lists what it asks for (read and change the open project, open files you choose, save files where you choose) and you choose Allow or Not Now; a new version that asks for more asks again. Its changes are ordinary undo steps, named after what it did.
- Extension panels open as tabs in the right-hand panels (move, undock and close them like any other) or as dialogs. They cannot reach your files or the internet except through formvfx's own open and save dialogs.
- Agents see extensions too: the `extensions_list` and `extension_command` tools, and `./formvfx extensions` and `./formvfx extension ID COMMAND` on the command line. Writing one: [`EXTENSIONS.md`](EXTENSIONS.md).

## Learning

Help > In-App Tutorials opens the Learn panel, whose tutorials advance as you do each step; Help > Open Demo Project opens a ready composition. Help > formvfx Help and formvfx Manual open these pages; [`PARITY.md`](PARITY.md) says, row by row, how formvfx compares with the reference compositor.
