# formvfx MCP tools

Generated from the formvfx engine by `./formvfx agents sync`; do not edit by hand.

The `formvfx` MCP server has 43 tools. `./formvfx mcp` serves them over stdio (it starts the engine when it is not running); the engine also serves them over Streamable HTTP at `http://127.0.0.1:8250/mcp`. The shell equivalents are in the last section.

## Contents

`status` `list_commands` `describe_command` `execute` `batch` `get_comp` `get_layer` `get_property` `set_property` `set_keyframes` `apply_effect` `recipe_list` `recipe_describe` `recipe_apply` `recipe_build` `recipe_validate` `recipe_save` `proc_bind` `proc_graph` `proc_preview` `list_effects` `text_preset` `shapes_from_svg` `planar_track` `object_matte` `render_frame` `contact_sheet` `render` `run_python` `dynamic_link` `project` `import_files` `run_script` `history` `ui` `wait` `guide` `extensions_list` `extension_command` `comfy_status` `comfy_workflows` `comfy_run` `comfy_job`

## status

Start here. The open project (path, unsaved changes), the active composition (id, name, size, frame rate, duration, layer count, current time), the selection, background jobs, how many formvfx windows are watching, the engine and the extension it saves projects with, and the command and effect counts.

- no parameters

Note: read-only.

## list_commands

formvfx's commands (every menu item, button and drag is one): id, label, menu path, parameter summary, enabled now. Filter by text or namespace (layer, comp, keys, effect, mask, text, shape, camera, track, renderQueue, view, file...).

- `filter`: string
- `namespace`: string
- `enabledOnly`: boolean; default false
- `limit`: integer; default 200

Note: read-only.

## describe_command

One command in full: label, menu, parameter documentation and JSON Schema, whether it is undoable and enabled now.

- `command`: string; required

Note: read-only.

## execute

Runs one formvfx command by id with its parameters (see describe_command) and returns its result. Undoable commands are one step in the person's History. Commands that replace the open project (file.newProject, file.open, file.closeProject, file.openRecent, file.openDemoProject, templates.create) refuse while it has unsaved changes unless discard is true.

- `command`: string; required
- `params`: object; The command's parameters.
- `discard`: boolean; default false; replace an open project that has unsaved changes

## batch

Runs several commands as one undo step. Each step is {command, params}; a string "$N.key" in a later step's params is replaced by step N's result field, counting steps from 1, e.g. {"layer": "$1.layer"} is the layer the first step made. atomic (default true) undoes everything if one step fails.

- `steps`: array; required
- `label`: string
- `atomic`: boolean; default true
- `discard`: boolean; default false; replace an open project that has unsaved changes

## get_comp

A composition: size, frame rate, duration, work area, background, and its layers top to bottom (id, index, name, type, in and out points, start, stretch, switches, blend mode, parent, track matte). With flowchart, also the Flowchart graph: nodes (comps, footage, solids, layers, effects with their depth) and edges from each comp or layer to what it uses, nested comps followed.

- `comp`: id or name; Composition id or name; omit for the active composition.
- `flowchart`: boolean; default false

Note: read-only.

## get_layer

A layer's property tree: every property with its path (use it in set_property and set_keyframes), value at the time, keyframes and expression; masks, effects and text included.

- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `comp`: id or name; Composition id or name; omit for the active composition.
- `depth`: integer; default 16
- `time`: number; Composition time in seconds; omit for the current time.

Note: read-only.

## get_property

One property's value (at a time) with its keyframes and expression.

- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `path`: string; required
- `comp`: id or name; Composition id or name; omit for the active composition.
- `time`: number; Composition time in seconds; omit for the current time.

Note: read-only.

## set_property

Sets a property's value. On an animated property (it has keyframes) the value is keyed at time (default: the current time). Values: number, [x, y] or [x, y, z] (give scale all three, [sx, sy, 100], or z scale becomes 0), #rrggbb or [r, g, b(, a)] from 0 to 1 for colours, true or false, and the 0-based option index for menus (list_effects with detail shows the options in order).

- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `path`: string; required; e.g. transform/position, transform/opacity, effects/#1/blurriness, masks/#1/feather.
- `value`: any; required
- `comp`: id or name; Composition id or name; omit for the active composition.
- `time`: number; Composition time in seconds; omit for the current time.

## set_keyframes

Animates a property: one keyframe per entry at composition time (seconds) with an optional ease (linear, easyEase, easyEaseIn, easyEaseOut, hold). One undo step.

- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `path`: string; required
- `comp`: id or name; Composition id or name; omit for the active composition.
- `keys`: array; required

## apply_effect

Adds an effect (id like fx.blur.gaussian or its display name like Gaussian Blur) to a layer and sets its parameters by id ({"blurriness": 20}). Returns the effect's index for paths effects/#n/....

- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `effect`: string; required
- `params`: object
- `comp`: id or name; Composition id or name; omit for the active composition.

## recipe_list

Procedural recipes, one line each (name, description, tags, built-in or library, exposed parameter names), and the recipes already on layers. Read this before building a look by hand: one recipe_apply replaces dozens of commands.

- `search`: string
- `tag`: string

Note: read-only.

## recipe_describe

One recipe's exposed parameters (name, type, default, range or options): what recipe_apply's params accepts.

- `recipe`: string; required; a name from recipe_list or a .fvxrecipe path

Note: read-only.

## recipe_apply

Applies a recipe to layers in one undo step, with exposed parameters set by name ({"Glow": 1.4, "Bright Colour": "#38c8ff"}). It becomes one group in Effect Controls with its nodes inside, each keyframable.

- `recipe`: string; required
- `layer`: id or name; Layer id, `#n` (1 = top) or name.
- `layers`: array
- `params`: object
- `first`: boolean; default false
- `comp`: id or name; Composition id or name; omit for the active composition.

## recipe_build

Builds a whole node graph in one call and applies it as one undo step: {name, description?, nodes: [{key, effect (id or name), name?, params?}], links?: [{from: key, to: key, input?: 0|1|2|3}], output?: key, exposed?: [{node: key, param, name?}], values?: [{key, op, ...}], binds?: [{node: key, param, value: value key, component?}]}. values are number, vector, colour and path nodes (execute proc.valueKinds lists them); a bind drives an image node parameter from one each frame. Everything is checked first, socket types included; if anything is wrong nothing is applied and every problem comes back at once.

- `recipe`: object; required
- `layer`: id or name; Layer id, `#n` (1 = top) or name.
- `layers`: array
- `params`: object
- `first`: boolean; default false
- `comp`: id or name; Composition id or name; omit for the active composition.

## recipe_validate

Checks a recipe (object or name) without changing anything: unknown effects or parameters, wrong value types, bad links, loops and shader compile errors with line numbers, all at once.

- `recipe`: any; required

Note: read-only.

## recipe_save

Saves a layer's recipe (or its whole effect stack, in order) to the recipe library as a .fvxrecipe, with a name, description and tags, so it can be applied anywhere with recipe_apply.

- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `recipe`: id or name
- `name`: string; required
- `description`: string
- `tags`: array
- `overwrite`: boolean; default false
- `comp`: id or name; Composition id or name; omit for the active composition.

## proc_bind

Puts an operator (a small value graph) on any number, point, colour or path property: a mask path or feather, a shape group property, a text animator property, an effect parameter or the transform. One node with operator (wiggle, sine, random, quantise, smooth, audio, table, remap, offsetPath) and params, or a whole graph with values and output. A wrong socket type (a colour into a number) changes nothing and says so.

- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `prop`: id or name; required; a property path like masks/#1/path or contents/#1/transform/rotation, or a uid
- `operator`: string (wiggle | sine | random | quantise | smooth | audio | table | remap | offsetPath)
- `params`: object
- `values`: array
- `output`: string
- `component`: integer
- `comp`: id or name; Composition id or name; omit for the active composition.

## proc_graph

A layer's recipe graph: nodes (uid, name, effect, current parameter values, whether input 1 is taken), links, output and exposed parameters.

- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `recipe`: id or name
- `comp`: id or name; Composition id or name; omit for the active composition.

Note: read-only.

## proc_preview

Shows one node's output (default: the recipe's output) as a small image, the layer alone, without changing the project; also reports a GLSL shader error if there is one.

- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `recipe`: id or name
- `node`: id or name
- `time`: number; Composition time in seconds; omit for the current time.
- `max_size`: integer; default 320
- `comp`: id or name; Composition id or name; omit for the active composition.

Note: read-only.

## list_effects

The effects by category with ids; with detail, their parameters (id, name, default, control). Filter by name, id or category.

- `query`: string
- `category`: string
- `detail`: boolean; default false
- `limit`: integer; default 60

Note: read-only.

## text_preset

formvfx's text animation preset library (169 presets in 13 categories: Animate In, Animate Out, Blurs, Fill and Stroke, Lights and Optical, Mechanical, Multi-Line, Organic, Rotation, Scale, Tracking, 3D Text, Miscellaneous). list (filter by query or category) returns id, name, category, description; apply adds the preset's text animators to text layers starting at time (default the current time), one undo step. Reveal presets run about 1.5 s from that time; continuous ones loop.

- `action`: string (list | apply); required
- `preset`: string
- `query`: string
- `category`: string
- `layer`: id or name; Layer id, `#n` (1 = top) or name.
- `layers`: array
- `time`: number; Composition time in seconds; omit for the current time.
- `comp`: id or name; Composition id or name; omit for the active composition.

## shapes_from_svg

Turns SVG markup into a shape layer (paths, fills, strokes, gradients, groups and clips become editable shape contents), centred in the composition, one undo step. Use it for logos, icons and vector art you write as SVG.

- `svg`: string; required
- `name`: string
- `comp`: id or name; Composition id or name; omit for the active composition.

## planar_track

Planar tracking: follows a flat surface (a screen, a sign, a wall, a tabletop) through footage and corner-pins another layer onto it. Draw a mask around the surface on the footage layer first (mask.new or layer.addMask, in layer pixels at the reference time). track forward (reference to the end), backward (start to the reference) or both analyses the mask with the Perspective method from the reference time (a homography from features inside the mask, every frame); without track nothing is analysed: the layer's existing Perspective tracker (an earlier planar_track, or an analysed perspective track.new) is pinned onto target, which is then required, and surface is not read. held in the result lists the times of frames that did not track and hold the last tracked surface (confidence 0 on the tracker). surface is the plane's four corners at the reference time (upper left, upper right, lower left, lower right, layer pixels; default the mask's four vertices or its bounding box). With target, a Corner Pin is keyed on that layer so its corners ride the surface; the result is also kept as a Perspective tracker on the footage for re-applying to other layers. One undo step for the corner pin (tracking is its own step).

- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `mask`: id or name; Mask uid, 1-based index or name (default the first mask).
- `target`: id or name; Layer id, `#n` (1 = top) or name.
- `surface`: array
- `reference`: number; Composition time in seconds; omit for the current time.
- `track`: string (forward | backward | both)
- `start`: number
- `end`: number
- `comp`: id or name; Composition id or name; omit for the active composition.

## object_matte

Object Matte: isolates one object (a person, a car, a product) in footage from one point on it. action preview segments the object at time and returns its bounding box, coverage and the model's confidence without changing anything; action select puts a Roto Paint on the layer seeded at that point (one undo step), spans the whole layer and propagates it (direction both by default; wait true blocks until done, otherwise call wait). The layer's alpha becomes the object's matte. Needs the MobileSAM model (roto.model.download {id: mobilesam}).

- `action`: string (preview | select); required
- `layer`: id or name; required; Layer id, `#n` (1 = top) or name.
- `point`: array; required; [x, y] in the layer's pixels
- `time`: number; Composition time in seconds; omit for the current time.
- `direction`: string (both | forward | backward)
- `wait`: boolean; default false
- `comp`: id or name; Composition id or name; omit for the active composition.

## render_frame

Renders one frame of a composition and returns it as an image so you can see it. Use it after changes and at the moments that matter. For a 3D comp, view renders from a 3D view (top, front, left, right, back, bottom, default, custom1-3) instead of the active camera, to check layout in space. backend auto (default) renders on the GPU or the CPU, whichever is faster for the comp; gpu or cpu forces one (status shows the GPU).

- `comp`: id or name; Composition id or name; omit for the active composition.
- `time`: number; Composition time in seconds; omit for the current time.
- `max_size`: integer; default 960
- `transparent`: boolean; default false
- `view`: string (activeCamera | default | front | left | top | back | right | bottom | custom1 | custom2 | custom3)
- `backend`: string (auto | gpu | cpu)

Note: read-only.

## contact_sheet

Renders several frames across a time span into one image grid (each labelled with its time) to check motion and timing in one look.

- `comp`: id or name; Composition id or name; omit for the active composition.
- `start`: number
- `end`: number
- `count`: integer; default 8
- `max_size`: integer; default 320

Note: read-only.

## render

Renders a composition to a file through the Render Queue: format h264, prores, hevc, av1, webm, gif, png, jpeg, tiff, exr, wav or aiff; output is an absolute path (default: the renders folder). The render runs in the engine in the background; with wait it waits up to 10 minutes and returns the output, or running with the next step for a longer render (wait, renderQueue.list, renderQueue.stop). Sequence frame numbers are composition frames.

- `comp`: id or name; Composition id or name; omit for the active composition.
- `format`: string; default "h264"
- `output`: string
- `wait`: boolean; default true

## run_python

Runs a Python script against the open formvfx in a separate process and returns its output. `import formvfx` gives run(command, **params) for any command id, comp(), new_comp(), Comp.add_text/add_solid/add_shape/add_procedural/layers/variants, Layer.prop(path).set/key/expression, Layer.effect/recipe/anchor, render_frame. Each command is one undo step in the window, as from any agent. Use it for loops and logic over many layers (a hundred lower-thirds from a list, data-driven bars) where single tool calls would be slow; for a few changes, use the tools. Limits: a time limit (seconds, default 60, at most 600), 64 KB of output, a clean environment and the agent workspace's scripts folder as the working folder. It is not a security sandbox: the script runs as the person, with their files and network.

- `code`: string
- `path`: string; a .py file instead of code
- `seconds`: number; default 60

## dynamic_link

Live Link: another app (formcut, an editor, a script) uses a composition as a live clip with no render. export writes a .fvxlink descriptor beside the saved project (or at path) naming the project, the comp and the frame and audio URLs; the editor fetches GET /api/link/frame.png?project=&comp=&time= and /api/link/audio with the x-formvfx-local: 1 header, so every saved change shows up on its next frame (the open project serves its unsaved state too). info reads a comp's size, rate and duration from any saved project file, and frame renders one of its frames, both without opening that project in the window. Links survive a moved or renamed project (found again by its project id or file name beside the .fvxlink, in the project's old folder or among recent projects) and a renumbered comp (found again by name). check reads a .fvxlink (path), reports whether it resolves, was relinked, or was written by a newer formvfx, and with write: true rewrites it to the new location; render renders the linked comp to a movie beside the project (Render and Replace for the editor); status lists the projects being served and the recent link requests.

- `action`: string (export | info | frame | check | render | status); required
- `project`: string; absolute project path, .fvxproj or .ecproj (default the open project)
- `comp`: id or name; Composition id or name; omit for the active composition.
- `path`: string; export: where to write the .fvxlink; check and render: the .fvxlink to read
- `write`: boolean; default false
- `format`: string (prores | h264 | hevc | webm); default "prores"
- `output`: string
- `time`: number; Composition time in seconds; omit for the current time.
- `max_size`: integer; default 960

## project

Project files: new, open (path), save (path for the first save), saveAs (path), close. formvfx projects are .fvxproj JSON; projects saved as .ecproj by earlier formvfx releases open as imports. new, open, close and demo replace the open project and clear its undo history, so they refuse while it has unsaved changes: save first, or pass discard: true only when the person agreed to lose them.

- `action`: string (new | open | save | saveAs | close | demo); required
- `path`: string
- `discard`: boolean; default false; replace an open project that has unsaved changes

Note: replaces or removes.

## import_files

Imports footage, images, audio, PSD, SVG, PDF, Lottie or 3D models (absolute paths) into the project; addToComp also places them in the active composition.

- `paths`: array; required
- `addToComp`: boolean; default false

## run_script

Runs a JavaScript program against the project (app.project, items.addComp, CompItem, layers.addSolid/addText/addNull/addShape, layer.property('Transform').property('Position').setValueAtTime(t, v), effects through property('Effects').addProperty, File, app.settings, ScriptUI windows). The whole script is one undo step. Returns {ok, result, output (writeLn, alert and $.writeln), error: {message, line}}.

- `code`: string; required

## history

Undo, redo, list the history, or go to a step.

- `action`: string (undo | redo | list | goto); required
- `steps`: integer; default 1
- `index`: integer

## ui

The formvfx window: state (what the person sees: panels, tool, zoom, workspace), or show a panel, switch workspace, choose a tool, zoom the viewer.

- `action`: string (state | panel | workspace | tool | zoom); required
- `panel`: string
- `name`: string
- `tool`: string
- `value`: any

## wait

Waits until background work (rendering, tracking, stabilizing, Roto Paint, Selection-Aware-Fill) has finished, up to timeout seconds.

- `timeout`: number; default 120

Note: read-only.

## guide

formvfx know-how for agents: workflow, layers, animation, text, shapes, effects, recipes, responsive, masks, 3d, expressions, tracking, render, ui, extensions, comfy.

- `topic`: string

Note: read-only.

## extensions_list

The Form extensions loaded in formvfx (installed through FormPortal or run from form.ext): id, name, version, source (catalogue, sideload, development), state (ready, needs-permission, refused with the reason), permissions and the commands each one contributes. With no window open it lists what the window would load.

- no parameters

Note: read-only.

## extension_command

Runs a command an extension contributes (ids from extensions_list) in the open formvfx window and returns what the extension reports when it finishes. The first run of an extension version asks the person in the window to allow its permissions; if they choose Not Now the call fails. Changes it makes are undoable steps in History.

- `id`: string; required; The extension id.
- `command`: string; required; The command id within the extension.
- `args`: object; default {}; Arguments passed to the extension with the command.

## comfy_status

Whether the ComfyUI server saved in formvfx's settings answers and has the FormBridge pack: the address, whether the pack is installed, the contract, the server version and a plain message when something is missing. The address is the person's setting; it cannot be changed from here.

- no parameters

Note: read-only.

## comfy_workflows

The workflows the FormBridge pack offers on that ComfyUI server: id, title, task, media, the slots to fill (name, type, required, default, choices) and whether each is ready to run, with the missing nodes or models in plain words.

- no parameters

Note: read-only.

## comfy_run

Runs a FormBridge workflow on that ComfyUI server and lands the result in the project as footage above the source layer (one undo step; a matte output also becomes a track matte). Returns the job at once; follow it with comfy_job. slots holds the non-media values (prompt, seed, strength...). Media slots are filled from sources: {slotName: {layer, comp?, range?}} where range is [first frame, last frame] of the composition; leave sources out to use the selected layer and the composition's work area, as the ComfyUI panel does. The first plate is rendered from the project, so the project must be open.

- `workflow`: string; required; A workflow id from comfy_workflows.
- `slots`: object; Values for the non-media slots by slot name.
- `sources`: object; Optional. For each media slot name, the layer to send.
- `reuse`: boolean; default true; Let the server reuse an earlier identical result; false forces a fresh run.

## comfy_job

A ComfyUI job started by comfy_run in this formvfx session: its state (queued, running, done, failed, cancelled), progress, whether a preview exists, and once done the layers and footage that landed in the project. Poll it every few seconds until the state is done, failed or cancelled.

- `job`: string; required; The job id comfy_run returned.

Note: read-only.

## Guide topics

The `guide` tool returns these texts.

### responsive

One composition, many sizes. execute layer.anchorToFrame {layers, horizontal: left|center|right|relative, vertical: top|center|bottom|relative, margin?, scaleWith?: none|width|height|fit|fill} pins a layer to an edge of the frame; at the current size nothing moves, and when the size changes (Composition Settings or a variant) it keeps its distance to that edge. execute comp.aspectVariants {presets: ["9:16", "1:1", "4:5", "4:3"]} adds sizes (or add {name, width, height, overrides: [{layer, visible?, position?, scale?, textSize?}]} for a custom one). Look at a variant with render_frame-style frames by passing variant to the Live Link frame, or render all of them with execute comp.renderVariants {output: folder}: one Render Queue item per variant, then render. Anchor the logo, titles and lower-thirds first, check each variant, then override what still does not fit. For many layers at once, execute comp.responsive {rules: [{name, nameStartsWith: "LT ", horizontal, vertical, scaleWith}]} (by layers, name start or label colour; a layer's own anchor wins). A recipe can carry an anchor, so recipe_apply can place and anchor a lower-third in one call. execute layer.layout {layers, align, distribute, to: composition|selection|key, key, margin, spacing} lines layers up and spaces them.

### recipes

Procedural recipes: a graph of nodes saved with chosen parameters exposed. Any effect is a node; Recipe Nodes add Solid Colour (the start for noise, gradients and other drawn pictures, which draw only where their input is opaque), Transparent (a clear start for lightning and similar), Layer Input (another layer by id, no precomp), Blend Inputs, Matte From Input, Displace By Input (each takes a second image on input 1), Transform Image and GLSL Shader (shader-toy style mainImage, iTime, iResolution, iChannel0 to iChannel3, params.xyzw, color). The cheap path: recipe_list (one line each), recipe_describe for the exposed parameters, recipe_apply {layer, recipe, params} in one call. To make something new, send the whole graph once with recipe_build {layer, recipe: {name, nodes: [{key, effect, params}], links: [{from, to, input}], output, exposed: [{node, param, name}]}}: it checks everything first and applies nothing unless all of it is valid, returning every problem at once (recipe_validate checks without applying). A node's input 0 is the image it changes (the layer when unlinked). Look with proc_preview {layer, node} (that node's output, small) or render_frame. Keep what works with recipe_save {layer, name, description, tags}. A procedural layer: execute layer.newProcedural {recipe}. Node parameters are ordinary effect properties (keyframes, expressions); proc_graph lists them, and execute proc.set / proc.connect / proc.add / proc.expose edit a graph. Sockets are typed: image (links), number, vector, colour and path (value nodes). Put value nodes in the recipe's values ({key, op}: const, vector, colour, time, timecode, math {fn}, sine, remap, clamp, quantise, smooth, wiggle, random, self, audio {band or channel}, table, tableColour, tablePath {item, x, y}, mixColour, path, selfPath, offsetPath, pathPoint) and drive node parameters with binds [{node, param, value}]; a colour into a number comes back as an error. A GLSL Shader names its four parameters with lines like // @param speed 1 0 4, and inputs 2 and 3 are iChannel2 and iChannel3. Operators work on any property, not only recipes: proc_bind {layer, prop: masks/#1/path, operator: offsetPath, params: {by: [20, 0]}}. Audio: execute keys.audioToKeyframes {bands: 8} first, then an audio value node reads Band n. Tables: data.import a CSV, then table, tableColour and tablePath nodes read it by item and column. execute proc.replaceSource {layer, recipe} makes an existing layer procedural; recipe.thumbnail shows a recipe on a test picture.

### comfy

Generative workflows on the person's ComfyUI server through the FormBridge pack. comfy_status says whether the server answers and the pack is installed (if not, tell the person to install Comfy-FormBridge-Suite into ComfyUI's custom_nodes and restart it). comfy_workflows lists the workflows with their slots and whether each is ready; a workflow that is not ready names the missing nodes or models, so tell the person instead of running it. comfy_run {workflow, slots} asks the person first, sends the selected layer over the composition's work area (or sources {slotName: {layer, comp, range: [first frame, last frame]}}), and returns a job. Poll comfy_job {job} every few seconds until the state is done, failed or cancelled; a done job has landed footage above the source layer in one undo step (a matte output also becomes a track matte), and render_frame shows the result. Retry with a new seed by calling comfy_run again with a different seed slot and reuse false. The server address is the person's setting in the ComfyUI panel; no tool can change it.

### extensions

Form extensions add panels and commands to formvfx (FormPortal installs them, form.ext makes them). extensions_list shows each one's state and commands; extension_command {id, command, args} runs a command in the open window, asking the person once per extension version to allow its permissions. A refused extension shows why (wrong product, newer API, a newer formvfx needed). Their edits are ordinary formvfx commands, one undo step each.

### layers

Create: layer.newSolid {name, color, width, height}, layer.newText {text, size, fill}, layer.newShape {kind, size:[w,h], position:[x,y], fill, stroke, strokeWidth}, layer.newNull, layer.newAdjustment, layer.newCamera, layer.newLight {kind: point|spot|parallel|ambient}. Footage: import_files then layer.addItem {item, time, position}. Arrange: layer.arrange {layers, to: front|forward|backward|back, above}. Time: layer.timing {layers, in, out, start, delta}; layer.sequence {layers, overlap, duration, transition}. Multi-edit (one change spread over many layers): multiEdit.set {mode: uniform|linear|relative|additive|multiply|periodic|random, multiplier, frequency, signed, seed, amplitude, proportional}; layer.offset {layers, active, delta} staggers start times by the mode; prop.multiSet {layer, path, value, targets?, deltas?} sets one layer's property and spreads the change over the selected layers' same property (deltas: {layerId: [dx, dy, ...]} gives each layer its own change, as a viewer move does); keys.transform {timeOffset, active} spreads a keyframe time offset over the selected keys' layers by the mode; layer.resetOffset {layers, active?} lines the layers' start times up with the active one. Parent: layer.setParent {layers, parent}. Switches: layer.setSwitch {layers, switch: video|audio|solo|lock|shy|collapse|fx|motionBlur|adjustment|threeD, value}. Blend: layer.setBlendMode {layers, mode}. Matte: layer.setTrackMatte {layer, matte, kind: alpha|alphaInverted|luma|lumaInverted}. Precompose: layer.precompose {layers, name}.

### animation

set_keyframes converts composition seconds to layer time for you. Raw commands take LAYER seconds: prop.addKey {layer, path, time, value} adds a key, keys.set {layer, path, time, newTime?, value?} edits an existing one, keys.select {keys: [{layer, path, time}]} then keys.easyEase {which}, keys.interpolation {interpolation: linear|bezier|continuousBezier|autoBezier|hold}, keys.velocity, keys.move {delta}, keys.delete. Motion along a path: keyframe transform/position; layer.autoOrient {mode: alongPath}. Sequence layers: layer.sequence {layers, overlap, duration}. Wiggle keys: keys.wiggle. Time remap: layer.enableTimeRemap; speed: layer.timeStretch {percent}.

### text

layer.newText {text, font, size, fill, justify, position}; edit with layer.setText {layer, text?, font?, size?, fill?, stroke?, strokeWidth?, tracking?, leading?, justify?, box?}. Fonts: execute text.fonts {query}. Animators: layer.addTextAnimator {layer, properties: [position|scale|rotation|opacity|fillColor|tracking|blur...]} then key its range selector (get_layer shows the paths). Variable fonts: text.animatorFontAxes {layer} lists the axes; {layer, axis: wght|Weight|all, animator?} adds them as axis_[tag] animator properties that the selector blends per character. Presets: layer.applyTextPreset {layer, preset: typewriter|fadeUpCharacters|bounceInWords|trackingIn|scramble|blurIn|jitter|dropInLines}.

### shapes

layer.newShape {kind: rect|rounded|ellipse|polygon|star, size, position, fill, stroke, strokeWidth}. Free paths: shape.newPath {vertices, inTangents, outTangents, closed, fill, stroke}. Add items and operators with layer.addShapeItem {layer, kind: group|rect|ellipse|star|polygon|fill|stroke|gfill|trim|repeater|round|offset|pucker|twist|zigzag|wiggle|merge, group?} (returns {uid, path}). Trim Paths end keyed 0 to 100 is a write-on. Variable width: shape.stroke.taper {layer, prop: stroke uid, startLength, endLength, startWidth, endWidth, taperOffset (slides the tapers), widthProfile: "0:20, 50:100, 100:20" (position:width in %), widthOffset (% of the path; key it to make the pattern travel), profileStart, profileEnd, profileRepeat: clamp|repeat|mirror}; shape.stroke.wave {layer, prop, amount, wavelength|cycles, phase}. Gradient fills and strokes: prop.set on their colors ([[pos, r, g, b, a], ...]), type (gradient strokes: 0 Linear, 1 Radial, 2 Along Stroke, 3 Across Stroke), gradOffset (%), repetitions, wrap (0 Constant, 1 Repeat, 2 Mirror), invert, bands and bandInterp (0 Linear, 1 Nearest); gradient strokes also take dash, gap, dash2, gap2, dash3, gap3 and dashOffset. Link two properties: prop.pickWhip {layer, prop, target: {layer, prop}}.

### effects

list_effects {query} finds effects (blur, color correction, distort, generate, keying, matte, noise, perspective, simulation, stylize, time, transition, audio...). apply_effect {layer, effect, params: {paramId: value}} adds and sets one; get_layer shows effects/#n/... paths. Common ids: fx.blur.gaussian (Gaussian Blur: blurriness), fx.stylize.glow (Glow), fx.generate.fill (Fill: color), fx.color.curves, fx.keying.keylight. Layer styles: execute layer.style.add {layers, style: dropShadow|outerGlow|stroke|bevelEmboss...}.

### masks

layer.addMask {layer, shape: rect|ellipse, rect: [x, y, w, h] in layer pixels}; mask.new {layer, vertices: [[x,y]...]} for a polygon; mask properties: masks/#1/feather, masks/#1/opacity, masks/#1/expansion (or layer.mask.set {layer, mask, field, value}); mode with layer.mask.mode {layer, mask, mode: None|Add|Subtract|Intersect|Lighten|Darken|Difference}, invert with layer.mask.invert. Roto Paint: roto.stroke {layer, kind: fg|bg, points (layer px)} then roto.propagate {direction, wait: true}.

### 3d

layer.setSwitch {layers, switch: threeD, value: true} makes a layer 3D (transform/position becomes [x,y,z]; transform/orientation, xRotation, yRotation, zRotation). layer.newCamera {preset or zoom}, layer.newLight {kind, color, intensity}. Primitives: layer.new3dPrimitive {kind: cube|sphere|plane|torus|cone|cylinder}; models: layer.newModel {path} (glTF, GLB, OBJ, STL, PLY, 3MF or FBX). Views: execute view.set3DView {view: activeCamera|front|top|left|custom1}. Depth of field: layer.cameraSettings {dof, focusDistance, aperture}. Mesh recipes: execute mesh.setGraph {layer, nodes: [{op: subdivide, scheme: catmullClark, levels: 2}, {op: instance, grid: [3, 1, 1]}, {op: cameraProject}]} on a model or primitive layer (mesh.nodeKinds lists the nodes; [] removes); recipes carry them as `mesh`. Passes: execute render.aov {output: /path/passes.####.exr, frames: [0, 48], aovs: [depth, normal, motion, objectId, cryptomatte]} writes float EXRs with Z, N, motion, objectId and coverage, and a Cryptomatte layer named by layer; import one and execute layer.aov {layer, aov: depth} or {aov: cryptomatte, object: "Card"} to use it; comp.aovList lists what there is. Live Link: /api/link/frame.exr?comp=...&pass=depth,objectId. Path tracing: execute render.quality3d {tier: preview|final, samples?, bounces?, denoise?} switches the composition to FormShot's path tracer for its 3D layers (transparency, reflections, soft shadows and bounce light; draft is the fast formvfx renderer, and the answer reports the last path-tracer error); check with render_frame, which takes seconds at final. Compositions as textures: execute material.assignComposition {layer, source: comp, slot: baseColor|emission} on a model, primitive or extrusion; a loop is refused. USD: execute stage.prims {path} to look first (prims, variant sets, cameras, lights, notes), then file.importUsd {path, variants?, hidden?} makes a stage layer plus formvfx cameras and lights; layer.usdVariant {layer, set, choice} and layer.usdPrim {layer, prim, visible} change it afterwards. Sublayers, references and payloads load only from inside the stage's own folder.

### expressions

prop.setExpression {layer, path, expression}. The language is JavaScript with the standard expression object model: time, value, wiggle(freq, amp), loopOut('cycle'), linear(t, a, b, c, d), ease(), thisComp.layer('Name').transform.position, effect('Slider Control')('Slider'). Errors: execute expr.errors. Scripts: run_script {code} runs compositor scripting JavaScript (app.project, comp.layers.addText, property(...).setValueAtTime) as one undo step, for loops and data.

### tracking

Point track: track.new {layer, kind: transform|stabilize|affine|perspective, target?} then track.analyze {layer, direction: forward, wait: true}, then track.apply {layer}. Stabilize: track.warpStabilizer {layer, wait: true}. 3D camera: track.camera {layer, wait: true}, then camera.createFromSolve {kind: text|solid|null|shadowCatcher|camera}. Masks: track.mask {layer, mask, method}. Planar surface (a screen, a sign): mask around it, then planar_track {layer, track: both, target}. Without wait, use the wait tool.

### render

render {comp, format: h264|prores|hevc|av1|webm|gif|png|jpeg|tiff|exr|wav, output: absolute path, wait: true}. Or renderQueue.add {comp, format, output} then renderQueue.render {wait: true}. Renders run in the engine in the background: render waits up to 10 minutes, then returns running with the next step; wait or renderQueue.list follows it, renderQueue.stop cancels. A relative output resolves from the saved project's folder. Sequence frame numbers are composition frames: rendering 3 to 4 s at 30 fps writes _00090 to _00119. Single frame: execute comp.saveFrameAs {path, time}. Lottie: execute file.exportLottie {comp, path}.

### ui

ui {action: state} reports what the person sees (panels, tool, zoom, workspace). ui {action: panel, panel: timeline|effectControls|project|composition|character|renderQueue|terminal...} shows a panel; ui {action: workspace, name}; ui {action: tool, tool: selection|pen|type|rectangle...}; ui {action: zoom, value: fit|100|200}. Selecting layers (layer.select) and moving the time (time.set {time}) also show in the window.

## The same surface from a shell

- `formvfx state` · the open project, active composition, selection and time (like `status`)
- `formvfx commands FILTER` · list commands (like `list_commands`)
- `formvfx describe ID` · one command with its schema (like `describe_command`)
- `formvfx exec ID 'JSON'` · run one command (like `execute`)
- `formvfx batch '[{"command": ID, "params": {}}]'` · several as one undo step (like `batch`)
- `formvfx frame OUT.png --time S --comp C --max N` · save a rendered frame (like `render_frame`)
- `formvfx render --wait` · render the Render Queue
