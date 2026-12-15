# formvfx commands

Generated from the formvfx engine by `./formvfx agents sync`; do not edit by hand.

771 commands in 67 namespaces. Every menu item, button and drag in formvfx is one of these. Run one with `execute {command, params}` over MCP, inside `batch` for several as one undo step, or `formvfx exec ID 'JSON'` from a shell. `describe_command ID` returns the JSON Schema. In the parameter summaries `?` marks an optional parameter, `a|b` lists the accepted values, and `layers?`/`layer?` default to the selected layers. Times are composition seconds unless the summary says layer seconds.

## Contents

`file` (60) `edit` (26) `project` (11) `item` (1) `footage` (9) `comp` (32) `layer` (123) `prop` (25) `keys` (36) `anim` (8) `time` (17) `markers` (5) `effect` (20) `mask` (17) `path` (7) `paths` (3) `shape` (6) `text` (15) `camera` (19) `light` (3) `material` (7) `track` (26) `warp` (3) `roto` (14) `paint` (6) `puppet` (10) `liquify` (2) `contentFill` (2) `face` (5) `essential` (27) `expr` (2) `script` (1) `scriptui` (7) `render` (6) `renderQueue` (22) `playback` (6) `view` (61) `window` (8) `editor` (1) `scopes` (1) `cache` (2) `jobs` (3) `mediaBrowser` (7) `templates` (5) `prefs` (5) `shortcuts` (7) `storage` (3) `app` (12) `engine` (1) `command` (2) `motion` (1) `learn` (5) `help` (7) `behavior` (4) `clipboard` (1) `cloner` (2) `color` (2) `data` (3) `export` (1) `extensions` (5) `mesh` (3) `multiEdit` (1) `physics` (1) `proc` (14) `recipe` (11) `rig` (2) `stage` (1)

## file

- `file.newProject` New Project · File > New · Cmd+Alt+N
- `file.open` Open Project · File · Cmd+O
  `{path (a .fvxproj, or an .ecproj to import)}`
- `file.openDemoProject` Open Demo Project · Help
- `file.closeProject` Close Project · File
- `file.save` Save · File · Cmd+S
  `{path? (.fvxproj; needed the first time)}`
- `file.saveAs` Save As · File > Save As · Cmd+Shift+S
  `{path (.fvxproj)}`
- `file.saveCopy` Save a Copy · File > Save As
  `{path (.fvxproj)}`
- `file.incrementAndSave` Increment and Save · File · Cmd+Alt+Shift+S
- `file.revert` Revert · File
- `file.import` File · File > Import · Cmd+I
  `{paths: [string] (absolute paths: video, stills, image sequences, EXR, PSD, PDF, .ai, SVG, audio, Lottie or a project to bring in), importAs?: footage|composition|compositionLayerSizes (PSD, PDF and .ai files), layer? (a PSD or EXR layer name or index: footage of that layer), page?: number from 1 (PDF / .ai page), sequence?: bool (numbered stills as one sequence, default true), sequenceFrameRate?: fps (default 30), addToComp?: bool, time? (s), position? [x, y]}`
- `file.importMultiple` Multiple Files · File > Import · Cmd+Alt+I
  `{paths: [string], importAs?: footage|composition|compositionLayerSizes, layer? (a PSD or EXR layer name or index), page?: number from 1, sequence?: bool, sequenceFrameRate?: fps}`
- `file.projectSettings` Project Settings · File · Cmd+Alt+Shift+K
  `{bitDepth?: 8|16|32, timeDisplay?: timecode|frames, frameStart?, audioRate?, colorEngine?: profiles|ocio, ocioConfig? (.ocio path, empty for the built-in ACES config), workingSpace? (none, srgb, rec709, rec2020, p3, acescg ... or an OCIO colour space), linearize?: bool, blendLinear?: bool, anchor? 0-8 (default anchor for composition resizes, 4 = centre), display?, view? (OCIO), hdr?: clip|toneMap, outputSpace?, renderer?: gpu|cpu}`
- `file.cycleBitDepth` Cycle Bit Depth
- `file.interpretFootage` Interpret Footage · File > Interpret Footage · Cmd+Alt+G
  `{items?: [id], frameRate?, alpha?: straight|premultiplied|ignore, loops?, pixelAspect?, colorProfile? (auto, a profile id or an OCIO colour space), preserveRgb?: bool}`
- `file.replaceFootage` Replace Footage · File > Replace Footage · Cmd+H
  `{path, items?: [id]}`
- `file.reloadFootage` Reload Footage · File · Cmd+Alt+L
  `{items?: [id]}`
- `file.newCompFromSelection` New Comp from Selection · File
  `{items?: [id]}`
- `file.importSolid` Solid · File > Import
  `{name?, color?, width?, height?}`
- `file.importLottie` Lottie · File > Import
  `{path (.json or .lottie)} -> a composition with shape, solid, image, text, null and precomp layers, keyframes and easing`
- `file.importAep` AEP Project · File > Import
  `{path (.aep), open?: bool} -> {folder, comps, warnings} · folders, compositions, solids and footage; text, shape, solid, null, adjustment, camera and light layers with their timing, switches, parents, transforms, keyframes, expressions, effects, text animators and template controls; warnings name what was not read`
- `file.exportLottie` Lottie JSON · File > Export
  `{comp?, path (.json or .lottie), includeExpressions?: bool (otherwise expressions are baked to keyframes), textAsShapes?: bool}`
- `file.setProxy` File · File > Set Proxy
  `{path (a still, sequence or movie), items?|item? (default: the selected footage or compositions)}`
- `file.setProxyNone` None · File > Set Proxy
  `{items?|item?}`
- `file.useProxy` Use Proxy · File
  `{items?|item?, on?: bool (toggles)}`
- `file.interpretProxy` Proxy · File > Interpret Footage
  `{items?|item?, alpha?: straight|premultiplied|ignore, frameRate?, loop?, pixelAspect?, colorProfile?, preserveRgb?}`
- `file.createProxy` Create Proxy · File > Create Proxy
  `{kind: still|movie, comp?|item? (default: the selected item), path?|output?, resolution? (default 0.5), time? (s, stills)}`
- `file.runScript` Run Script File · File > Scripts
  `{path (.jsx or .js) | name (an installed script)}`
- `file.installScript` Install Script File · File > Scripts
  `{path (.jsx or .js)} · copies it into the Scripts folder so it appears in File > Scripts`
- `file.installScriptUIPanel` Install ScriptUI Panel · File > Scripts
  `{path (.jsx or .js)} · copies it into ScriptUI Panels so it appears in the Window menu`
- `file.scripts.list` Installed Scripts
- `file.uninstallScript` Uninstall Script
  `{name (an installed script or ScriptUI panel)}`
- `file.executeFile` Execute File
  `{path (.jsx, .js or .jsonl command file), confirmed?: bool (needed for a file outside the Scripts folder)}`
- `file.close` Close · File · Cmd+W
  `{comp?} · closes the active composition's viewer`
- `file.openRecent` Open Recent
  `{index? (0 is the latest) | path?}`
- `file.clearRecent` Clear Recent Projects · File > Open Recent
- `file.importRecent` Import Recent Footage
  `{index? (0 is the latest) | path?}`
- `file.clearRecentFootage` Clear Recent Footage · File > Import Recent Footage
- `file.autoSave` Auto-Save Now
  `{} · writes a numbered copy of the project in the Auto-Save folder (Settings > General), never over the project`
- `file.recoveryInfo` Auto-Save Status
  `{} -> {enabled, minutes, versions, folder, lastSave, lastPath, saves, error, dirty, nextIn (s), copies}`
- `file.rememberInterpretation` Remember Interpretation · File > Interpret Footage
  `{item? (default: the selected footage)}`
- `file.applyInterpretation` Apply Interpretation · File > Interpret Footage · Cmd+Alt+V
  `{items?: [id] (default: the selected footage)}`
- `file.saveCopyAsXml` Save a Copy As XML · File > Save As
  `{path (.fvxprojx)} · the project as XML; File > Open reads it like .fvxproj and Save keeps it XML`
- `file.revealInFinder` Reveal in Finder · File
  `{item? (default: the selected footage, else the project file)}`
- `file.importPlaceholder` Placeholder · File > Import
  `{name?, width?, height?, frameRate?, duration? (s)} · a footage item that shows colour bars until File > Replace Footage gives it a file`
- `file.replaceWithPlaceholder` Placeholder · File > Replace Footage
  `{item?, name?, width?, height?, frameRate?, duration? (s)}`
- `file.replaceWithSolid` Solid · File > Replace Footage
  `{item?, name?, color? #hex|[r,g,b], width?, height?}`
- `file.replaceWithLayeredComp` With Layered Comp · File > Replace Footage
  `{item? (a PSD, PDF or .ai footage item)} · the layers using it then use a composition of its layers`
- `file.importVanishingPoint` Vanishing Point (.vpe) · File > Import
  `{} · declined: the .vpe format has no public description`
- `file.timelineFormats` Timeline Interchange Formats
  `{} -> [{id, name, extensions, import, export, note}]`
- `file.importTimeline` Timeline (XML, FCPXML, OTIO, EDL) · File > Import
  `{path (.xml, .fcpxml, .otio or .edl), format?: auto|xml|fcpxml|otio|edl|aaf|omf (AAF and OMF are refused), edlFrameRate? (default 30)} -> a composition with a footage layer per clip, cut where the timeline cut it; media not found comes in as placeholders`
- `file.exportTimeline` Timeline (XML, FCPXML, OTIO, EDL) · File > Export
  `{comp?, path (.xml, .fcpxml, .otio or .edl), format?: auto|xml|fcpxml|otio|edl, prerender?: none|unsupported|all (render the layers a timeline cannot hold, or every layer, to ProRes 4444 movies beside the file), precomps?: nest|prerender}`
- `file.watchFolder` Watch Folder · File
  `{folder, stop?: bool} · renders each .fvxproj or .fvxprojx dropped in the folder through its Render Queue, into [project] Output, and writes [project].status.json`
- `file.watchFolder.poll` Poll Watch Folder
  `{folder? (with no watch running there, renders what is waiting now)} -> {watching, rendered: [{project, state: done|failed, items: [{comp, status, output}]}]}`
- `file.newFromTemplate` New Project from Template · File > New
  `{} · opens the template gallery`
- `file.importUsd` USD Stage · File > Import
  `{path: .usd, .usda, .usdc or .usdz, comp?, name?, cameras?: bool (default true), lights?: bool (default true), variants?: {set: choice}, hidden?: [prim paths]} -> {layer, item, prims, made: [{layer, prim, kind}], variantSets, notes} · a stage layer for the stage's meshes (with sublayers, references and payloads inside the stage's folder, variant selections, point instancers and implicit shapes composed), plus a formvfx camera for each camera and a light for each light; anything not read is listed once in notes`
- `file.collectFiles` Collect Files · File > Dependencies
  `{folder}`
- `file.consolidateFootage` Consolidate All Footage · File > Dependencies
- `file.removeUnusedFootage` Remove Unused Footage · File > Dependencies
- `file.reduceProject` Reduce Project · File > Dependencies
  `{} (keeps the selected comps and what they use)`
- `file.findMissing` Find Missing
  `{what: footage|effects|fonts}`

## edit

- `edit.copyExpressionOnly` Copy Expression Only · Edit
- `edit.undo` Undo · Edit · Cmd+Z
- `edit.redo` Redo · Edit · Cmd+Shift+Z
- `edit.history.list` History
- `edit.history.goto` Go to History State
  `{index? | steps?}`
- `edit.cut` Cut · Edit · Cmd+X
  `{layers?}`
- `edit.copy` Copy · Edit · Cmd+C
  `{layers?}`
- `edit.paste` Paste · Edit · Cmd+V
- `edit.clear` Clear · Edit · Delete
  `{layers?}`
- `edit.duplicate` Duplicate · Edit · Cmd+D
  `{layers?}`
- `edit.selectAll` Select All · Edit · Cmd+A
- `edit.deselectAll` Deselect All · Edit · Cmd+Shift+A
- `edit.label` Label
  `{layers?|items?, label: None|Red|Yellow|... or 0-16}`
- `edit.splitLayer` Split Layer
  `{layers?, time?}`
- `edit.copyWithPropertyLinks` Copy with Property Links · Edit · Cmd+Alt+C
  `{layers? | props from the selection} · pasted layers or properties follow the originals by expression`
- `edit.copyWithRelativePropertyLinks` Copy with Relative Property Links · Edit
  `{layers?} · links use thisComp, so they follow the composition they are pasted into`
- `edit.pasteReversedKeyframes` Paste Reversed Keyframes
  `{} · pastes copied keyframes in reverse time order`
- `edit.pasteTextFormattingOnly` Paste Text Formatting Only · Edit > Paste Text
  `{layers?} · the copied text layer's character and paragraph style, keeping each layer's words`
- `edit.pasteTextMatchFormatting` Paste Text Matching Formatting · Edit > Paste Text
  `{layers?, text? (default the copied layer's text)} · inserted at the caret while editing (replacing the selection), otherwise appended, in the layer's own style`
- `edit.history` History · Edit
  `{steps?: undo n, redo?: redo n} · with neither, lists the history`
- `edit.purge` Purge · Edit > Purge
  `{what?: all|memory|memoryAndDisk|disk|image|snapshot|3d}`
- `edit.purgeUndo` Purge Undo · Edit > Purge
- `edit.selectLabelGroup` Select Label Group · Edit > Label
  `{comp?} · selects every layer sharing the selected layers' labels`
- `edit.editOriginal` Edit Original · Edit · Cmd+E
  `{dryRun?: bool} · opens the selected footage (or footage layer's) file in the application the system uses for it`
- `edit.liftWorkArea` Lift Work Area · Edit
  `{layers?} · removes the work area from the layers and leaves a gap`
- `edit.extractWorkArea` Extract Work Area · Edit
  `{layers?} · removes the work area from the layers and closes the gap`

## project

- `project.duplicate` Duplicate Project Items
  `{items? (default: the selection)} -> {items}`
- `project.setLabel` Item Label
  `{items?, label: name (Red, Yellow, Aqua ...) | index 0-16}`
- `project.setProjectComment` Project Comment
  `{comment}`
- `project.summary` Project Summary
- `project.select` Select Project Items
  `{items: [id|name], add?: bool}`
- `project.rename` Rename Item
  `{item: id|name, name}`
- `project.delete` Delete Items
  `{items?: [id|name] (default: selected)}`
- `project.newFolder` New Folder · File > New · Cmd+Alt+Shift+N
  `{name?}`
- `project.move` Move to Folder
  `{items?: [id|name], folder: id|name|null}`
- `project.setComment` Set Comment
  `{items?: [id], comment}`
- `project.usage` Item Usage
  `{items?: [id]}`

## item

- `item.metadata` Metadata
  `{item?: id|name}`

## footage

- `footage.open` Open in Footage Panel
  `{item: id|name (footage)}`
- `footage.info` Footage Panel State
  `{} -> {item, name, time, frameRate, duration, still, in, out, range} | null`
- `footage.setTime` Footage Panel Time
  `{time? (s, source) | frame?}`
- `footage.setIn` Set In Point
  `{time? | frame? (default: the panel's time)}`
- `footage.setOut` Set Out Point
  `{time? | frame? (default: the panel's time)}`
- `footage.clearInOut` Clear In and Out
- `footage.overlayEdit` Overlay Edit
  `{item?, comp?, in? (s), out? (s), at? (comp s; default the current time)} · the trimmed footage as a new top layer at the time`
- `footage.rippleInsertEdit` Ripple Insert Edit
  `{item?, comp?, in? (s), out? (s), at? (comp s; default the current time)} · layers crossing the time are split and everything after it moves later by the clip's length`
- `footage.check` Check Footage
  `{items?: [id], wait?: bool} · looks for every footage file (in the background unless wait) and marks missing items`

## comp

- `comp.setPosterTime` Set Poster Time · Composition
  `{comp?, time? (s; default the current time)}`
- `comp.revealInProject` Reveal Composition in Project · Layer > Reveal
  `{comp?}`
- `comp.new` New Composition · Composition · Cmd+N
  `{name?, preset? (an id or name from comp.presets; width, height and frameRate given beside it win), width?, height?, frameRate?, duration? (s), background? [r,g,b]|#hex, pixelAspect?, startTime? (s), shutterAngle?, shutterPhase?, motionBlurSamples?, adaptiveSampleLimit? 16-256, preserveFrameRate?: bool, preserveResolution?: bool, renderer? (classic3d or advanced3d), open?: bool}`
- `comp.open` Open Composition
  `{comp: id|name}`
- `comp.close` Close Composition
  `{comp?}`
- `comp.aspectVariants` Aspect Variants · Composition
  `{comp?, variants?: [{name, width, height, overrides?: [{layer, visible?, position?: [x, y], scale? (percent of the layer's own), textSize?}]}] (replaces the list), presets?: [16:9|9:16|1:1|4:5|4:3] (adds), add?: {name|preset, width?, height?, overrides?}, remove?: name} -> {base, variants, presets} · other sizes of the same composition; layers anchored with layer.anchorToFrame follow each size; no params reads the list`
- `comp.renderVariants` Render Variants · Composition
  `{comp?, variants?: [names] (default all), output?: folder, format?: h264|hevc|prores|webm|gif|png|exr..., template?, outputModule?, start?, end?} -> {items: [{variant, item}]} · one Render Queue item per variant, each named `Comp Variant``
- `comp.responsive` Responsive Rules · Composition
  `{comp?, rules?: [{name?, layers?: [layer], nameStartsWith?, label? (label colour index), horizontal, vertical, margin?, scaleWith?, enabled?}] (replaces the list), enabled?: bool (turns every rule on or off)} -> {rules: [{name, anchor, matches: [layer ids]}]} · anchors for groups of layers, matched by id, name or label; a layer's own Anchor to Frame wins over a rule; no params reads the rules`
- `comp.settings` Composition Settings · Composition
  `{comp?, name?, preset? (an id or name from comp.presets; width, height and frameRate given beside it win), width?, height?, anchor? 0-8 (default: the project's anchor, 4 = centre), frameRate?, duration?, background?, pixelAspect?, startTime?, shutterAngle?, shutterPhase?, motionBlurSamples?, adaptiveSampleLimit? 16-256, preserveFrameRate?: bool, preserveResolution?: bool, renderer? (classic3d or advanced3d)}`
- `comp.presets` Composition Presets
  `{} -> {presets: [{id, name, width, height, pixelAspect, frameRate}], pixelAspects: [{value, name}]} · the presets comp.new and comp.settings take as preset`
- `comp.info` Composition Info
  `{comp?}`
- `comp.list` Compositions
  `{} -> {comps: [{id, name, width, height, frameRate, duration, workArea, layers, active}]}`
- `comp.workArea` Set Work Area
  `{start?, end?, set?: begin|end, merge?}`
- `comp.setSwitch` Composition Switch
  `{switch: motionBlur|frameBlending|draft3d|hideShy, value?: bool}`
- `comp.duplicate` Duplicate Composition · Edit
  `{comp?}`
- `comp.addMarker` Add Marker · Layer
  `{comp?, time?, comment?, duration?}`
- `comp.saveFrameAs` File · Composition > Save Frame As · Cmd+Alt+S
  `{path (.png|.jpg|.tif|.exr; with queue: an output path or template), time?, scale?, queue?: bool (add a Render Queue item from the still templates instead of writing now)}`
- `comp.saveFrameAsPsd` PSD Layers · Composition > Save Frame As
  `{path (.psd), comp?, time?, scale?} -> a layered PSD: one layer per visible comp layer (blend mode, opacity) and the merged frame`
- `comp.saveFrameAsExr` Layered EXR · Composition > Save Frame As
  `{path (.exr), comp?, time?, scale?, float?: bool (32-bit float, default half)} -> a multi-layer OpenEXR: the composite R, G, B, A and `[layer].R/G/B/A` per layer (scene-linear, premultiplied)`
- `comp.aovList` Passes
  `{comp?} -> {render: [{pass, planes, about}], footage: [{layer, name, planes, cryptomatte: [{name, objects}]}]} · the passes render.aov writes, and the passes in the composition's EXR footage`
- `comp.flowchart` Composition Flowchart · Composition · Cmd+Shift+F11
- `comp.renderer` Renderer
  `{renderer?: advanced3d|classic3d (omit to read)}`
- `comp.trimToWorkArea` Trim Comp to Work Area · Composition · Cmd+Shift+X
  `{comp?}`
- `comp.responsiveTime` Responsive Design
  `{op: intro|outro|workArea}`
- `comp.miniFlowchart` Composition Mini-Flowchart · Composition · Tab
- `comp.openInEssentialGraphics` Open in Template Controls · Composition
  `{comp?}`
- `comp.vr.createEnvironment` Create VR Environment · Composition > VR
  `{comp? (a 3D composition), width? (equirectangular, default 2048), faceSize? (cube face px), name?, yaw?, pitch?, roll?} -> {comp} · a 2:1 composition that renders the scene around the active camera`
- `comp.vr.environments` VR Environments
  `{} -> {environments: [{comp, source, width, height, faceSize, yaw, pitch, roll}]}`
- `comp.vr.extractCubemap` Extract Cubemap · Composition > VR
  `{comp? (VR environment or 3D composition), time?, faceSize?, layout?: faces|strip, folder?, import?: bool} -> {paths}`
- `comp.vr.setView` VR View Orientation
  `{comp? (VR environment), yaw?, pitch?, roll? (degrees), faceSize?}`
- `comp.cropToRegionOfInterest` Crop Comp to Region of Interest · Composition
  `{comp?, rect? [x, y, w, h] (default the viewer's region of interest)}`
- `comp.cropToLayerBounds` Crop Comp to Selected Layer(s) Bounds · Composition
  `{comp?, layers?}`

## layer

- `layer.openSource` Open Layer Source · Layer
  `{layer?} · a precomp opens its composition, footage opens in the Footage panel`
- `layer.revealInFinder` Reveal in Finder · Layer
  `{layer?}`
- `layer.layout` Layout · Layer > Transform
  `{layers?, align?: left|hcenter|right|top|vcenter|bottom or a list, distribute?: horizontal|vertical, to?: composition|selection|key (default selection for several layers, composition for one), key?: layer (the layer the others line up to), margin?: px or [x, y] (inset from the composition edges), spacing?: px (a fixed gap between layers; without it the gaps are even)} -> {target, layers: [{layer, box}]} · one undo step; moves positions only (a key at the current time when position is animated)`
- `layer.anchorToFrame` Anchor to Frame · Layer > Transform
  `{layers?|layer?, horizontal: left|center|right|relative|none, vertical: top|center|bottom|relative|none, margin?: px or [x, y] (the least distance kept from an anchored edge), scaleWith?: none|width|height|fit|fill} · keeps the layer's distance to that edge (or its relative place) when the composition size changes, in Composition Settings and in aspect variants; none removes it; the current size is the design size`
- `layer.usdVariant` Set Variant
  `{layer?, set, choice? (left out: no selection)} · a variant selection on the stage layer; the stage is composed again with it`
- `layer.usdPrim` Prim Visibility
  `{layer?, prim: a prim path, visible: bool} · shows or hides one prim and everything under it on the stage layer`
- `layer.aov` Show Pass
  `{layer?, aov: depth|objectId|uv|normal|coverage|motion|cryptomatte, object? (a Cryptomatte name, with aov cryptomatte), matteOnly?} · shows one pass of a multi-channel EXR layer by adding the matching 3D Channel effect (or Vector Blur for motion, Cryptomatte for an object by name)`
- `layer.newSolid` Solid · Layer > New · Cmd+Y
  `{name?, color? #hex|[r,g,b], width?, height?}`
- `layer.newText` Text · Layer > New · Cmd+Alt+Shift+T
  `{text?, name?, position? [x,y], box? [x,y,w,h], font?, style?, size?, fill?, stroke?, strokeWidth?, applyFill?, applyStroke?, tracking?, leading?, justify?: left|center|right, fauxBold?, fauxItalic?, allCaps?, edit?: bool}`
- `layer.newNull` Null Object · Layer > New · Cmd+Alt+Shift+Y
  `{name?, position? [x,y]}`
- `layer.newShape` Shape Layer · Layer > New
  `{kind?: rect|rounded|ellipse|star|polygon|none, name?, size? [w,h], fill?, stroke?, strokeWidth?, position? [x,y]}`
- `layer.newAdjustment` Adjustment Layer · Layer > New · Cmd+Alt+Y
  `{name?}`
- `layer.newCamera` Camera · Layer > New · Cmd+Alt+Shift+C
  `{name?, focalLength?, zoom?, type?: twoNode|oneNode}`
- `layer.newLight` Light · Layer > New · Cmd+Alt+Shift+L
  `{kind?|type?: Parallel|Spot|Point|Ambient|Environment (default Spot), name?, color?, intensity?, coneAngle?, coneFeather?, falloff?: None|Smooth|Inverse Square Clamped, radius?, falloffDistance?, castsShadows?, shadowDarkness?, shadowDiffusion?, source? (Environment: the layer used as the environment image), environmentRotation?, position? [x,y,z], poi? [x,y,z]}`
- `layer.cameraSettings` Camera Settings · Layer > Camera
  `{layer?, name?, type?: oneNode|twoNode, preset?: 15mm..200mm, zoom?, focalLength? mm, angleOfView? deg, dof?, focusDistance?, aperture?, fStop?, blurLevel?, lockToZoom?, position?, poi?}`
- `layer.lightSettings` Light Settings · Layer > Light
  `{layer?, name?, kind?, color?, intensity?, coneAngle?, coneFeather?, falloff?, radius?, falloffDistance?, castsShadows?, shadowDarkness?, shadowDiffusion?, source?, environmentRotation?, position?, poi?}`
- `layer.newModel` 3D Model Layer
  `{item?: id or name of a 3D model footage item, path?: a .gltf, .glb, .obj, .stl, .ply, .3mf or .fbx file to import, name?, time? (s), index? (1-based stack position), position? ([x, y] comp px)}`
- `layer.new3dPrimitive` 3D Primitive · Layer > New
  `{kind: cube|sphere|plane|torus|cone|cylinder, name?, width?, height?, depth?, radius?, tubeRadius?, segments?, rings?, position? [x,y,z], baseColor?, metallic? (0..1 or %), roughness? (0..1 or %), emissive?, castsShadows?: off|on|only, acceptsShadows?: off|on|only, acceptsLights?}`
- `layer.newPrimitive` New 3D Primitive
  `{kind: cube|sphere|plane|torus|cone|cylinder, ... as layer.new3dPrimitive}`
- `layer.environment` Environment Layer · Layer
  `{layers?, on?} · the layer becomes the environment image for reflections and environment lights and is not drawn`
- `layer.addItem` Add Footage to Comp · File · Cmd+/
  `{item: id|name, time? (s), index? (1-based), position? [x,y], duration? (s, stills)}`
- `layer.select` Select Layers
  `{layers: [id|name|#n], add?: bool, toggle?: bool}`
- `layer.invertSelection` Invert Selection
  `{comp?} · selects every layer that is not selected, and deselects the rest`
- `layer.selectChildren` Select Children
  `{layers?} · adds every layer parented to the selected layers, at any depth, to the selection`
- `layer.rename` Rename Layer
  `{layer?, name}`
- `layer.setComment` Layer Comment
  `{layers?, comment}`
- `layer.copyToComp` Copy to Composition
  `{layers?, target (comp id or name)} → {comp, layers}`
- `layer.setSwitch` Layer Switch
  `{layers?, switch: video|audio|solo|lock|shy|collapse|quality|fx|frameBlend|motionBlur|adjustment|threeD|guide|preserveTransparency, value?: bool}`
- `layer.setParent` Parent
  `{layers?, parent: layer|null}`
- `layer.setBlendMode` Blending Mode
  `{layers?, mode (Normal, Add, Multiply, Screen, Overlay...)}`
- `layer.setTrackMatte` Track Matte
  `{layer?, matte: layer|null, kind?: alpha|alphaInverted|luma|lumaInverted}`
- `layer.timing` Layer Timing
  `{layers?, op?: moveInToTime|moveOutToTime|trimInToTime|trimOutToTime, delta?, start?, in?, out?, stretch?, merge?}`
- `layer.offset` Multi-Edit Layer Offset
  `{layers?, active?, delta (seconds the active layer has moved since the drag began), merge?} spreads the offset over the layers by the Multi-Edit mode`
- `layer.resetOffset` Reset Time Offset · Layer > Time
  `{layers?, active?} moves the layers so each starts when the active (first) one does`
- `layer.addMask` New Mask · Layer > Mask · Cmd+Shift+N
  `{layer?, shape?: rect|ellipse, rect? [x,y,w,h] (layer px), path?, mode?: add|subtract|intersect|lighten|darken|difference|none}`
- `layer.setMask` Mask Mode
  `{layer?, mask: uid|index|name, mode?, inverted?: bool, locked?: bool, name?}`
- `layer.setText` Edit Text
  `{layer?, text?, font?, style?, size?, fill?, stroke?, strokeWidth?, applyFill?, applyStroke?, tracking?, leading?, justify?, fauxBold?, fauxItalic?, allCaps?, smallCaps?, baselineShift?, hScale? (%), vScale? (%), tsume? (0 to 100 %), lineJoin?: miter|round|bevel, strokeOverFill?: bool, kerning?: metrics|optical|none, ligatures?: bool, superscript?: bool, subscript?: bool, direction?: horizontal|vertical (vertical: lines become columns from right to left, CJK, kana, Hangul, full-width forms and symbols stand upright and other characters turn sideways; point text), box?}`
- `layer.precompose` Pre-compose · Layer · Cmd+Shift+C
  `{layers?, name?, open?: bool}`
- `layer.arrange` Arrange
  `{layers?, to?: front|forward|backward|back, index?, above?: layer}`
- `layer.bringToFront` Bring Layer to Front · Layer > Arrange · Cmd+Shift+]
  `{layers?}`
- `layer.bringForward` Bring Layer Forward · Layer > Arrange · Cmd+]
  `{layers?}`
- `layer.sendBackward` Send Layer Backward · Layer > Arrange · Cmd+[
  `{layers?}`
- `layer.sendToBack` Send Layer to Back · Layer > Arrange · Cmd+Shift+[
  `{layers?}`
- `layer.align` Align Layers
  `{edge: left|hcenter|right|top|vcenter|bottom, to?: composition|selection, layers?}`
- `layer.distribute` Distribute Layers
  `{mode: left|hcenter|right|top|vcenter|bottom, layers?}`
- `layer.split` Split Layer · Edit · Cmd+Shift+D
  `{layers?, time?}`
- `layer.solidSettings` Solid Settings · Layer · Cmd+Shift+Y
  `{layer?, name?, color?, width?, height?}`
- `layer.autoOrient` Auto-Orient · Layer > Transform · Cmd+Alt+O
  `{layers?, mode: off|alongPath|towardsCamera|towardsPointOfInterest}`
- `layer.tree` Layer Property Tree
  `{layer?, comp?, depth?, time? (comp s)}`
- `layer.addMarker` Add Layer Marker
  `{layer?, time?, comment?}`
- `layer.expressions` Enable/Disable Expressions
  `{layers?, enabled: bool}`
- `layer.revealExpressionErrors` Reveal Expression Errors
  `{comp?}`
- `layer.newProcedural` Procedural Layer · Layer > New
  `{name?, recipe?: name|object (default: an empty recipe that starts transparent), params?, comp?} -> {layer} · a layer whose picture is made by its recipe`
- `layer.newContentAwareFill` Selection-Aware-Fill Layer · Layer > New
  `{layer?, method?: object|surface|edgeBlend, range?: workArea|entire, alphaExpansion? (px), lightingCorrection?: none|subtle|moderate|strong, referenceLayer?, referenceTime? (s), outputDir?, wait?: bool}`
- `layer.mask.featherFalloff` Mask Feather Falloff
  `{layer?, mask?, falloff: smooth|linear}`
- `layer.mask.motionBlur` Mask Motion Blur
  `{layer?, mask?, mode: sameAsLayer|on|off}`
- `layer.addShapeItem` Add Shape Item
  `{layer?, kind: (see shape.add), group? (uid), name?, path?}`
- `layer.create` Create · Layer > Create
  `{op: shapesFromText|masksFromText|shapesFromVector|editableText, layers?}`
- `layer.addTextAnimator` Animate Text · Animation
  `{layer?, properties: [anchor|position|scale|skew|rotation|opacity|transformAll|lineAnchor|lineSpacing|characterOffset|characterValue|blur|fillColor|fillHue|fillSaturation|fillBrightness|fillOpacity|strokeColor|strokeHue|strokeSaturation|strokeBrightness|strokeOpacity|strokeWidth|frontColor|bevelColor|sideColor|backColor|tracking] | property, name?}`
- `layer.addTextAnimatorProperty` Add Property
  `{layer?, animator?: uid|index, property: (see layer.addTextAnimator)}`
- `layer.addTextSelector` Add Text Selector
  `{layer?, animator?: uid|index, kind: range|wiggly|expression}`
- `layer.enablePerChar3D` Enable Per-character 3D · Animation
  `{layer?, enabled?: bool, toggle?: bool}`
- `layer.applyTextPreset` Apply Text Animation Preset
  `{layer?, layers?, preset: typewriter|fadeUpCharacters|bounceInWords|trackingIn|scramble|blurIn|jitter|dropInLines}`
- `layer.style.add` Add Layer Style
  `{style: dropShadow|innerShadow|outerGlow|innerGlow|bevelEmboss|satin|colorOverlay|gradientOverlay|stroke (or display name), layers?}`
- `layer.style.dropShadow` Drop Shadow · Layer > Layer Styles
  `{layers?}`
- `layer.style.innerShadow` Inner Shadow · Layer > Layer Styles
  `{layers?}`
- `layer.style.outerGlow` Outer Glow · Layer > Layer Styles
  `{layers?}`
- `layer.style.innerGlow` Inner Glow · Layer > Layer Styles
  `{layers?}`
- `layer.style.bevelEmboss` Bevel and Emboss · Layer > Layer Styles
  `{layers?}`
- `layer.style.satin` Satin · Layer > Layer Styles
  `{layers?}`
- `layer.style.colorOverlay` Color Overlay · Layer > Layer Styles
  `{layers?}`
- `layer.style.gradientOverlay` Gradient Overlay · Layer > Layer Styles
  `{layers?}`
- `layer.style.stroke` Stroke · Layer > Layer Styles
  `{layers?}`
- `layer.style.remove` Remove Layer Style
  `{layer?, style: id|name|uid|layerStyles}`
- `layer.style.removeAll` Remove All · Layer > Layer Styles
  `{layers?}`
- `layer.style.toggle` Toggle Layer Style
  `{layer?, style: id|name|uid|layerStyles, value?}`
- `layer.style.showAll` Show All · Layer > Layer Styles
  `{layers?}`
- `layer.style.convertToEditable` Convert to Editable Styles · Layer > Layer Styles
  `{layers?}`
- `layer.style.globalLight` Global Light
  `{comp?, angle? (deg), altitude? (deg, 0..90)} · no values returns the current setting`
- `layer.style.list` List Layer Styles
  `{layer?}`
- `layer.style.options` Layer Style Options · Layer > Layer Styles
  `{layer?, style?: blendingOptions|dropShadow|…}`
- `layer.timeStretch` Time Stretch · Layer > Time
  `{layers?, percent?|duration? (s), hold?: in|current|out, op?: reverse}`
- `layer.timeReverse` Time-Reverse Layer · Layer > Time · Cmd+Alt+R
  `{layers?}`
- `layer.enableTimeRemap` Enable Time Remapping · Layer > Time · Cmd+Alt+T
  `{layers?, value?}`
- `layer.freezeFrame` Freeze Frame · Layer > Time
  `{layers?}`
- `layer.freezeOnLastFrame` Freeze On Last Frame · Layer > Time
  `{layers?}`
- `layer.sequence` Sequence Layers · Animation > Keyframe Assistant
  `{layers? (in order), overlap?: bool, duration? (s), transition?: off|dissolveFront|crossDissolve}`
- `layer.setTransform` Transform Value
  `{layers?, prop: anchor|position|scale|orientation|rotation|opacity, value}`
- `layer.settings` Layer Settings · Layer
  `{layer?, name?, color?, width?, height?, pixelAspect?, affectAll?: bool (default true; false gives this layer its own copy of a solid other layers use)} → {layer, solid?}`
- `layer.revealSource` Reveal Layer Source in Project · Layer > Reveal
  `{layer?}`
- `layer.quality` Quality
  `{layers?, quality: best|draft|wireframe}`
- `layer.frameBlending` Frame Blending
  `{layers?, mode: off|frameMix|pixelMotion} (turns the composition's Frame Blending switch on)`
- `layer.mask.shape` Mask Shape · Layer > Mask · Cmd+Shift+M
  `{layer?, mask?, rect: [x, y, w, h], shape?: rect|ellipse}`
- `layer.mask.set` Mask Settings
  `{layer?, mask?, field: feather|opacity|expansion, value}`
- `layer.mask.reset` Reset Mask · Layer > Mask
  `{layer?, mask?}`
- `layer.mask.remove` Remove Mask · Layer > Mask
  `{layer?, mask?}`
- `layer.mask.removeAll` Remove All Masks · Layer > Mask
  `{layers?}`
- `layer.mask.mode` Mask Mode
  `{layer?, mask?, mode: None|Add|Subtract|Intersect|Lighten|Darken|Difference}`
- `layer.mask.invert` Inverted · Layer > Mask · Cmd+Shift+I
  `{layer?, mask?, value?}`
- `layer.mask.lock` Locked · Layer > Mask
  `{layer?, mask?, value?}`
- `layer.mask.unlockAll` Unlock All Masks · Layer > Mask
  `{layers?}`
- `layer.mask.lockOthers` Lock Other Masks · Layer > Mask
  `{layer?, mask?}`
- `layer.openLayer` Open Layer · Layer
  `{layer?}`
- `layer.selectNext` Select Next Layer · Cmd+ArrowDown
  `{comp?, add?: bool}`
- `layer.selectPrevious` Select Previous Layer · Cmd+ArrowUp
  `{comp?, add?: bool}`
- `layer.hideOtherVideo` Hide Other Video · Layer > Switches · Cmd+Alt+Shift+V
  `{layers?} · turns the video switch off on every other layer`
- `layer.showAllVideo` Show All Video · Layer > Switches
  `{comp?}`
- `layer.unlockAll` Unlock All Layers · Layer > Switches · Cmd+Shift+L
  `{comp?}`
- `layer.sampling` Sampling · Layer > Quality
  `{layers?, sampling: bilinear|bicubic}`
- `layer.deleteAllMarkers` Delete All Markers · Layer > Markers
  `{layers?}`
- `layer.markersLock` Lock Markers · Layer > Markers
  `{layers?, value?: bool (default toggle)}`
- `layer.updateMarkersFromSource` Update Markers From Source · Layer > Markers
  `{layers?} · copies the source composition's markers onto its layers`
- `layer.mask.hideLocked` Hide Locked Masks · Layer > Mask
  `{value?: bool (default toggle)}`
- `layer.slip` Slip Edit
  `{layers?, delta? (s) | frames?} · moves the source under fixed in and out points`
- `layer.slipBack` Slip Back One Frame · Alt+PageUp
  `{layers?}`
- `layer.slipForward` Slip Forward One Frame · Alt+PageDown
  `{layers?}`
- `layer.trackMatte` Track Matte · Layer > Track Matte
  `{layers?, op: none|alpha|alphaInverted|luma|lumaInverted|above|below}`
- `layer.transform` Transform · Layer > Transform
  `{layers?, op: reset|center|fit|fitWidth|fitHeight|flipH|flipV}`
- `layer.centerAnchor` Center Anchor Point in Layer Content · Layer > Transform · Cmd+Alt+Home
  `{layers?} · keeps the layer in place`
- `layer.alignVideoToData` Align Video to Data · Layer > Time
  `{layer?, data (a CSV or JSON file with timestamps), key? (the timestamp column), videoStart? (clock time of the video's first frame, or the footage's creation time), dataStart? (s)}`
- `layer.autoTrace` Auto-trace · Layer
  `{layer?, timeSpan?: currentFrame|workArea, channel?: alpha|red|green|blue|luminance, invert?, blur? (px), tolerance? (px), threshold? (%), minimumArea? (px), cornerRoundness? (%), applyToNewLayer?: bool}`
- `layer.sceneEditDetection` Scene Edit Detection · Layer
  `{layer?, mode?: markers|split|splitPrecompose, threshold?: 0..1 (default 0.25), wait?: bool} · finds the cuts in a footage layer (a background job)`
- `layer.geometryOptions` Geometry Options · Layer
  `{layers? (text or shape), bevelStyle?: none|angular|concave|convex, bevelDepth? (px), holeBevelDepth? (%), extrusionDepth? (px), sideColor?, sidesUseFill?: bool, bevelColor?, bevelUsesFront?: bool} · extrudes in the Advanced 3D renderer (turns it on)`

## prop

- `prop.get` Get Property
  `{layer?, path|prop, time? (comp s)}`
- `prop.set` Set Property Value
  `{layer?, path|prop, value, time? (layer s; sets a key when animated), merge?}`
- `prop.multiSet` Multi-Edit Property
  `{layer?, path|prop, value, targets?: [[layer, prop uid]], deltas?: {layer: [d...]} (each target's own full change, weighted by the mode; Uniform then moves each by its own delta), merge?} sets the property and spreads the change over the selected layers' matching properties by the Multi-Edit mode`
- `prop.addKey` Add Keyframe
  `{layer?, path|prop, time? (layer s), value?}`
- `prop.removeKey` Remove Keyframe
  `{layer?, path|prop, time (layer s)}`
- `prop.toggleKey` Add or Remove Keyframe · Animation
  `{layer?, prop}`
- `prop.toggleAnimation` Toggle Stopwatch
  `{layer?, prop}`
- `prop.reset` Reset
  `{layer?, prop}`
- `prop.select` Select Property
  `{layer?, path|prop, add?: bool, selectKeys?: bool}`
- `prop.setExpression` Expression · Animation
  `{layer?, prop, expression?, enabled?: bool}`
- `prop.pickWhip` Pick Whip
  `{layer?, path|prop, target: {layer, path|prop}} → sets an AE reference expression`
- `prop.convertExpressionToKeyframes` Convert Expression to Keyframes · Animation > Keyframe Assistant
  `{layer?, path|prop}`
- `prop.removeGroup` Remove
  `{layer?, prop (a mask, effect, shape item or animator uid)}`
- `prop.duplicateGroup` Duplicate
  `{layer?, prop}`
- `prop.renameGroup` Rename
  `{layer?, prop, name}`
- `prop.addModifier` Add Modifier
  `{layer?, path|prop, kind: noise|oscillator|envelope|cycles|limits|audio, params?, dim? (one dimension, or all), influence? (0-100)} adds a live modifier on top of the keyframes; nothing is baked. noise {amplitude, frequency (Hz), octaves, roughness, seed, offset (s), blend: add|multiply|replace}; oscillator {wave: sine|triangle|square|sawtooth, amplitude, frequency (Hz), phase (deg), offset, duty (%, square), blend}; envelope {reference, points: [[layer s, gain]]}; cycles {before|after: none|repeat|offset|mirror, countBefore, countAfter (0 forever)}; limits {useMin, min, useMax, max}; audio {layer? (the composition's mix when absent), lowHz, highHz, mode: amplitude|beat, gain, offset, threshold (0-1), attack (s), release (s), sensitivity, minInterval (s), decay (s), blend} -> {id, modifiers}`
- `prop.setModifier` Edit Modifier
  `{layer?, path|prop, id, params? (merged), enabled?, influence?, dim? (null for all), merge?} · an Audio modifier listens again when its layer or band changes`
- `prop.removeModifier` Remove Modifier
  `{layer?, path|prop, id}`
- `prop.moveModifier` Reorder Modifier
  `{layer?, path|prop, id, index (0-based)} · Cycles always works on the keyframes first`
- `prop.modifiers` Property Modifiers
  `{layer?, path|prop} -> {modifiers: [{id, kind, enabled, dim, influence, params, analysed, beats}], kinds}`
- `prop.analyseAudio` Analyse Audio for Modifier
  `{layer?, path|prop, id} · listens to the composition (or params.layer) again after the audio changed -> {beats}`
- `prop.bakeModifiers` Bake Modifiers
  `{layer?, path|prop, start?, end? (comp s; the layer's span in the work area)} · one keyframe per frame of the evaluated value, then removes the modifiers`
- `prop.separateDimensions` Separate Dimensions · Animation
  `{layer?, value?}`
- `prop.moveGroup` Move Group
  `{layer?, prop (group uid), index (1-based)} · reorders an effect, mask, shape or animator`
- `prop.setGroupEnabled` Enable Group
  `{layer?, prop (group uid), value: bool}`

## keys

- `keys.select` Select Keyframes
  `{keys: [{layer, prop|path, time (layer s)}], add?: bool, toggle?: bool}`
- `keys.set` Edit Keyframe
  `{layer?, path|prop, time (layer s), newTime?, value?, merge?}`
- `keys.move` Move Keyframes
  `{delta (s), merge?}`
- `keys.transform` Transform Keyframes
  `{timeOffset?, valueOffset?, dim?, active? (layer: spread timeOffset over the layers' keys by the Multi-Edit mode), merge?}`
- `keys.delete` Delete Keyframes
- `keys.easyEase` Easy Ease · Animation > Keyframe Assistant · F9
  `{which?: both|in|out}`
- `keys.easyEaseIn` Easy Ease In · Animation > Keyframe Assistant · Shift+F9
- `keys.easyEaseOut` Easy Ease Out · Animation > Keyframe Assistant · Cmd+Shift+F9
- `keys.interpolation` Keyframe Interpolation · Animation · Cmd+Alt+K
  `{interpolation?: linear|bezier|continuousBezier|autoBezier|catmullRom|cubic|horizontal|broken|custom|hold, in?, out?, inSpeed?, inInfluence?, outSpeed?, outInfluence? (custom), spatial?: linear|autoBezier, roving?: bool}`
- `keys.easingPreset` Easing Preset
  `{preset: sine|quad|cubic|quart|quint|expo|circ|back|elastic|bounce|none, direction?: in|out|inOut, strength? (0-100, 100), overshoot? (back, elastic; amplitude is the same), period? (elastic, 0.05-2, 0.3), bounces? (bounce, 0-12), bounciness? (bounce, 0-0.95), applyTo?: out|in|both, merge?} shapes the span from each selected keyframe to the next`
- `keys.easingInfo` Keyframe Easing Info
  `{layer?, path|prop, time (layer s)} or the selected keyframes -> {keys: [{prop, time, in, out, continuous, outEasing, inEasing}]}`
- `keys.velocity` Keyframe Velocity · Animation · Cmd+Shift+K
  `{inSpeed?, inInfluence?, outSpeed?, outInfluence?}`
- `keys.setEase` Set Keyframe Ease
  `{layer?, path|prop, time (layer s), side: in|out, dim?, speed?, influence?, merge?}`
- `keys.setSpatialTangents` Set Spatial Tangents
  `{layer?, path|prop, time (layer s), in? [x,y,z], out? [x,y,z], merge?}`
- `keys.info` Keyframe Info
- `keys.toggleHold` Toggle Hold Keyframe · Animation · Cmd+Alt+H
- `keys.copy` Copy Keyframes
- `keys.paste` Paste Keyframes
  `{layers?, prop?|path?, time?}`
- `keys.selectAll` Select All Keyframes · Cmd+Alt+A
  `{layers?, visible?: [{layer, prop}] (every key of these properties)}`
- `keys.nudge` Nudge Keyframes
  `{frames, merge?}`
- `keys.nudgeForward` Move Keyframes 1 Frame Later · Alt+ArrowRight
- `keys.nudgeBackward` Move Keyframes 1 Frame Earlier · Alt+ArrowLeft
- `keys.nudgeForward10` Move Keyframes 10 Frames Later · Alt+Shift+ArrowRight
- `keys.nudgeBackward10` Move Keyframes 10 Frames Earlier · Alt+Shift+ArrowLeft
- `keys.selectEqual` Select Equal Keyframes
- `keys.selectPrevious` Select Previous Keyframes
- `keys.selectFollowing` Select Following Keyframes
- `keys.timeReverse` Time-Reverse Keyframes · Animation > Keyframe Assistant
- `keys.wiggle` Wiggler
  `{apply?: spatial|temporal, noise?: smooth|jagged, dimensions?: one|same|independent, dimension? (index for `one`), frequency? (keys/s, 5), magnitude?, seed?}`
- `keys.smooth` Smoother
  `{tolerance? (property units, 1)}`
- `keys.exponentialScale` Exponential Scale · Animation > Keyframe Assistant
  `{} · two selected Scale keys`
- `keys.setLabel` Keyframe Label
  `{label: name|none|0-16}`
- `keys.selectLabelGroup` Select Keyframe Label Group
  `{scope: selected|all|visibleSelected|visibleAll, visible?: [prop uid]}`
- `keys.audioToKeyframes` Convert Audio to Keyframes · Animation > Keyframe Assistant
  `{comp?, bands? (0 to 32 frequency bands, log spaced), minFrequency? (Hz, 40), maxFrequency? (Hz, 12000), bandGain? (400)} -> {layer, frames, bands: [{name, hz}]} · an Audio Amplitude null with Left, Right and Both Channels sliders, plus Band 1 to n sliders; the audio value node reads them`
- `keys.toggleTransform` Add or Remove Transform Keyframe
  `{layers?, prop: anchor|position|scale|rotation|opacity}`
- `keys.rpfCameraImport` RPF Camera Import · Animation > Keyframe Assistant
  `{comp?, path (JSON frames or CSV of time,x,y,z,rx,ry,rz,fov)} · a keyed camera`

## anim

- `anim.addKeyframe` Add Keyframe · Animation
  `{} · keys the selected properties at the current time`
- `anim.savePreset` Save Animation Preset · Animation
  `{path, name?} · saves the selected properties, effects and layer styles`
- `anim.applyPreset` Apply Animation Preset · Animation
  `{path | preset (a preset document), layers?}`
- `anim.applyRecentPreset` Recent Animation Presets
  `{index? | path?, layers?}`
- `anim.clearRecentPresets` Clear Recent Presets
- `anim.recentPresets` Recent Animation Preset List
- `anim.browsePresets` Browse Presets · Animation
- `anim.reveal` Reveal Properties
  `{comp?, layers?, kind?: keyframes|animation|expressions|modified} · opens those properties in the Timeline (U and UU)`

## time

- `time.set` Go to Time · View · Alt+Shift+J
  `{time? (s) | frame? | timecode?}`
- `time.go` Go To
  `{to: start|end|workStart|workEnd|layerIn|layerOut|nextKey|prevKey, layer?, prop?}`
- `time.nextFrame` Next Frame · ArrowRight
  `{frames?}`
- `time.previousFrame` Previous Frame · ArrowLeft
  `{frames?}`
- `time.forward10` Jump Forward · Shift+ArrowRight
  `{} · by the Shift + Arrow Jump preference (timeline.shiftFrames, 10 by default)`
- `time.back10` Jump Back · Shift+ArrowLeft
  `{} · by the Shift + Arrow Jump preference (timeline.shiftFrames, 10 by default)`
- `time.start` Go to Start
- `time.end` Go to End
- `time.workAreaStart` Go to Work Area Start · Home
  `{comp?}`
- `time.workAreaEnd` Go to Work Area End · End
  `{comp?}`
- `time.previousLayerKey` Previous Keyframe of the Selected Layers · PageUp
  `{comp?} · every layer when none is selected`
- `time.nextLayerKey` Next Keyframe of the Selected Layers · PageDown
  `{comp?} · every layer when none is selected`
- `time.layerIn` Go to Layer In Point · I
  `{comp?} · the selected (or top) layer's in point`
- `time.layerOut` Go to Layer Out Point · O
  `{comp?} · the selected (or top) layer's out point`
- `time.step` Step Frames
  `{comp?, frames: number (negative steps back)}`
- `time.nextKey` Go to Next Keyframe · K
  `{comp?} · next visible keyframe, marker or layer edge`
- `time.previousKey` Go to Previous Keyframe · J
  `{comp?}`

## markers

- `markers.list` Markers
  `{layer? (omit for composition markers), comp?}`
- `markers.nested` Nested Comp Markers
  `{layer: a precomp layer, comp?}`
- `markers.set` Marker Settings
  `{layer? (omit: comp marker), index? (0-based) | at? (comp s) | new?: true, time? (comp s), duration? (s), comment?, chapter?, url?, frameTarget?, cuePoint?: {name, navigation?, params?: [[name, value]…]} | null, protected?, label?}`
- `markers.delete` Delete Marker
  `{layer?, index? | at? (comp s)}`
- `markers.convert` Convert Marker
  `{layer? (layer marker to comp marker), index? | at?, toLayer? (comp marker to layer marker)}`

## effect

- `effect.editDropdown` Edit Dropdown Menu
  `{layer, path?|prop?, items: [string]}`
- `effect.apply` Apply Effect
  `{effect: id|name (e.g. Gaussian Blur), layers?}`
- `effect.plugins.list` Effect Plug-ins
  `{} -> loaded WebAssembly plug-ins (id, name, category, vendor, version, path, params), OpenFX plug-ins (`ofx`: id, name, identifier, context, path, params), the OpenFX folders searched, plug-in messages, load errors and the Plug-ins folder`
- `effect.plugins.check` Check Plug-ins
  `{plugin? (an OpenFX effect id, identifier or name; all loaded OpenFX plug-ins when left out, every installed version), sizes?: [[w, h]] (default 320x180, 1920x1080 and 640x360 at half render scale), sweep?: bool (default true: moves each parameter once and renders again), stop?: bool (stops a running check)} -> {started, total} · starts the check in the background and returns at once; effect.plugins.checkStatus reports it. Each plug-in runs in a separate formvfx process with a time limit (plugins.ofxCheckSeconds, default 120 s), so a plug-in that crashes or hangs is reported and cannot stop formvfx; use it before relying on a plug-in`
- `effect.plugins.checkStatus` Plug-in Check Status
  `{} -> {running, total, done, failed, plugins: one row per plug-in checked so far: id, plugin, identifier, version, context, error?, renders (size, scale, ms, error, finite, black, changedInput, meanDifference), sweep (param, changedFromDefault, error)}`
- `effect.plugins.load` Load Plug-in
  `{path (.wasm or .wat, or an OpenFX .ofx.bundle or the .ofx inside one), install?: bool (copy it into the Plug-ins folder so it loads at every start)} · a WebAssembly effect plug-in (ABI in docs/PLUGINS.md), sandboxed, or an OpenFX image effect (filter, general or generator context), which runs native code in the engine; its effects appear in the Effect menu and Effects & Presets`
- `effect.plugins.reload` Reload Plug-ins
  `{} · loads the Plug-ins folder again, and OpenFX bundles from OFX_PLUGIN_PATH and the system OpenFX folder (a bundle that stopped formvfx while loading is skipped until Load Plug-in loads it on purpose)`
- `effect.ofxOverlay` OpenFX Overlay
  `{layer?, action?: draw|down|motion|up, effect? (uid; required for pen actions), x?, y? (layer pixels), pixelScale? (layer pixels per screen pixel), merge?} -> {overlays: [{effect, name, captured, prims: [{kind: lines|strip|loop|rect|polygon|ellipse|text, pts (layer pixels), color, width?, dash?, text?, align?}]}]} · draws the overlays of the layer's OpenFX effects that offer one (draw suite) and passes pen events to them; values a plug-in changes are set on the effect (undoable, `merge` joins a drag)`
- `effect.remove` Remove Effect
  `{layer?, effect: uid|index|name}`
- `effect.removeAll` Remove All · Effect · Cmd+Shift+E
  `{layers?}`
- `effect.reset` Reset Effect
  `{layer?, effect}`
- `effect.toggle` Effect On/Off
  `{layer?, effect, enabled?: bool}`
- `effect.reorder` Reorder Effect
  `{layer?, effect, index (1-based)}`
- `effect.list` Effects
  `{filter?}`
- `effect.manage` Manage Effects · Effect
- `effect.copy` Copy Effects
  `{layer?, effect? | effects?: [uid|name] (default selected effects)}`
- `effect.paste` Paste Effects
  `{layers?} · the copied effects, with fresh ids`
- `effect.duplicate` Duplicate Effect
  `{layer?, effect? | effects?} · the copy lands right below`
- `effect.applyLast` Apply Last Effect · Effect · Cmd+Alt+Shift+E
  `{layers?}`
- `effect.pickColor` Pick Color
  `{layer?, effect?, param? | prop?, x, y (layer px), time?, average?: px radius} · sets an effect colour from the layer's pixels`

## mask

- `mask.setVertex` Set Mask Vertex
  `{layer?, mask, index, point?, in?, out?, merge?}`
- `mask.moveVertices` Move Mask Vertices
  `{vertices?: [{layer, mask, index}], delta: [dx,dy], merge?}`
- `mask.selectVertices` Select Vertices
  `{vertices: [{layer, mask, index}], add?: bool}`
- `mask.insertVertex` Add Vertex
  `{layer?, mask, segment, t?: 0..1}`
- `mask.deleteVertices` Delete Vertices
  `{vertices?: [{layer, mask, index}]}`
- `mask.convertVertex` Convert Vertex
  `{layer?, mask, index}`
- `mask.setClosed` Closed
  `{layer?, mask, closed: bool}`
- `mask.featherPoint.add` Add Feather Point
  `{layer?, mask, segment (0-based), t?: 0..1, radius? (px, + outward, - inward), tension? (%)} → {index}`
- `mask.featherPoint.set` Move Feather Point
  `{layer?, mask, index, segment?, t?, radius?, tension?, merge?}`
- `mask.featherPoint.remove` Delete Feather Point
  `{layer?, mask, index | all: true}`
- `mask.featherPoint.list` Feather Points
  `{layer?, mask}`
- `mask.interpolate` Smart Mask Interpolation · Animation > Keyframe Assistant
  `{layer?, mask?, from? (layer s), to? (layer s), rate? (keys/s, default comp rate), linearVertexPaths?, bendingResistance? (0..100), addVertices?, firstVerticesMatch?} → keys between two Mask Path keyframes`
- `mask.interpolationOptions` Smart Mask Interpolation Options
  `{rate?, keyframeFields?, linearVertexPaths?, bendingResistance?, quality?, addVertices?, vertexSpacing?, firstVerticesMatch?} → the options (sets the given ones)`
- `mask.new` New Mask (Pen)
  `{layer?, vertices: [[x,y]...] (layer px), in?, out?, closed?, mode?, name?} → {mask}`
- `mask.addVertex` Add Vertex
  `{layer?, mask (mask or shape path uid), point [x,y], index?, in?, out?} → {index}`
- `mask.remove` Remove Mask
  `{layer?, mask?: uid|name|index (default selected or first)}`
- `mask.removeAll` Remove All Masks
  `{layer?}`

## path

- `path.freeTransform` Free Transform Points · Layer > Mask and Shape Path
  `{layer?, mask? (a mask or shape path group uid), scale?: % | [x%, y%], rotation?: deg, offset?: [dx, dy], anchor?: [x, y]}`
- `path.rotoBezier` RotoBezier · Layer > Mask and Shape Path
  `{layer?, mask?, value?: bool (default toggle)} · automatic tangents on every vertex`
- `path.closed` Closed · Layer > Mask and Shape Path
  `{layer?, mask?, value?: bool (default toggle)} · opens or closes the path of the selected vertex, else the selected or first mask or shape path`
- `path.setFirstVertex` Set First Vertex · Layer > Mask and Shape Path
  `{layer?, mask?, index? (0-based; default the selected vertex)} · the path must be closed`
- `path.convertToBezier` Convert to Bezier Path · Layer > Mask and Shape Path
  `{layer?, prop? (a rectangle, ellipse or star group; default selected or all), mask? (a mask: turns RotoBezier off)} · replaces a parametric shape with a Path`
- `path.groupShapes` Group Shapes · Layer · Cmd+G
  `{layer?, items?: [uid] (default selected shape groups)}`
- `path.ungroupShapes` Ungroup Shapes · Layer · Cmd+Shift+G
  `{layer?, items?: [uid]}`

## paths

- `paths.nullsFollowPoints` Create Nulls from Path: Nulls Follow Points · Window > Create Nulls from Paths
  `{layer?, mask? | path?}`
- `paths.pointsFollowNulls` Create Nulls from Path: Points Follow Nulls · Window > Create Nulls from Paths
  `{layer?, mask? | path?} · each vertex follows a null by expression`
- `paths.tracePath` Create Nulls from Path: Trace Path · Window > Create Nulls from Paths
  `{layer?, mask? | path?, loop?: bool} · a null that travels the path, with a Progress slider`

## shape

- `shape.add` Add Shape Item
  `{layer?, kind: group|rect|ellipse|star|polygon|path|fill|stroke|gradientFill|gradientStroke (Type: Linear, Radial, Along Stroke, Across Stroke)|meshFill (a 3 x 3 grid of colours blended over the shape's bounds)|trim|repeater|roundCorners|offsetPaths|twist|wiggle|mergePaths|puckerBloat|zigZag|wiggleTransform|front|bevel|side|back, group? (uid), name?, path?, property? (front, bevel, side and back only: color|ambient|diffuse|specularIntensity|specularShininess|metal|reflectionIntensity|reflectionSharpness|reflectionRolloff|transparency|transparencyRolloff|indexOfRefraction; all of them when left out)}`
- `shape.newPath` Pen Tool (Shape Path)
  `{layer?, vertices: [[x,y]…], inTangents?, outTangents?, closed?, space?: comp|layer, fill?: [r,g,b]|#hex|false, stroke?, strokeWidth?, name?} → {layer, path}`
- `shape.dashes.add` Add Dash or Gap
  `{layer?, prop?: stroke uid}`
- `shape.dashes.remove` Remove Dash or Gap
  `{layer?, prop?: stroke uid}`
- `shape.stroke.taper` Stroke Taper
  `{layer?, prop?: stroke uid, units?: pixels|percent, startLength?, endLength?, startWidth? (%), endWidth? (%), startEase? (%), endEase? (%), taperOffset? (in the Length Units: slides the start and end tapers along the path; a closed path wraps round), widthProfile? ("position:width, ..." in %, e.g. "0:20, 50:100, 100:20"), widthOffset? (% of the path, slides the profile along it; animate it to make the pattern travel), profileStart? (%), profileEnd? (%) (the part of the path the profile covers), profileRepeat?: clamp|repeat|mirror (outside that part)}`
- `shape.stroke.wave` Stroke Wave
  `{layer?, prop?: stroke uid, amount? (%), units?: pixels|cycles, wavelength?, cycles?, phase? (°)}`

## text

- `text.edit` Edit Text
  `{layer?, caret?}`
- `text.endEdit` End Text Editing
- `text.insert` Type
  `{text}`
- `text.delete` Delete Characters
  `{direction?: backward|forward, word?: bool}`
- `text.moveCaret` Move Caret
  `{to: left|right|up|down|home|end|start|all, extend?: bool}`
- `text.fonts` Fonts
- `text.addSelector` Add Text Selector
  `{layer?, animator?: uid|index, kind: range|wiggly|expression}`
- `text.removeAllAnimators` Remove All Text Animators · Animation
  `{layers?}`
- `text.animatorProperties` Text Animator Properties
- `text.fontFeatures` OpenType Features
  `{layer?, font?, style?} → {family, style, features: [tags], axes, options: {smallCaps, superscript, stylisticSets: [n], fractions, …}}`
- `text.animatorFontAxes` Variable Font Axes · Animation
  `{layer?, axis?: tag|name|all (omit to list the font's axes; all adds every axis), animator?: uid|index|new (default the last animator, or a new one)} · each axis becomes an animator property `axis_[tag]`; the range selector blends it per character and the spacing follows the varied glyphs`
- `text.setSelection` Set Text Selection
  `{layer?, start, end?} | {anchor, caret} | {select: "all"} (character indices)`
- `text.presets` Text Animation Presets
- `text.library` Text Animation Preset Library
  `{category?, query?}`
- `text.applyLibraryPreset` Apply Text Preset
  `{preset: id|name (text.library), layers?, layer?, time? (s)}`

## camera

- `camera.fromView` Create Camera from 3D View · Layer > Camera
  `{comp?, switch?: bool (default true)}`
- `camera.orbit` Orbit Camera
  `{yaw|dx deg, pitch|dy deg, layer?, merge?} · current 3D view (the camera layer in Active Camera)`
- `camera.pan` Pan Camera
  `{dx, dy (comp px), layer?, merge?}`
- `camera.dolly` Dolly Camera
  `{amount (px, + = forward), layer?, merge?}`
- `camera.orbitNull` Create Orbit Null · Layer > Camera
  `{comp?, layer?: camera (default selected/active)}`
- `camera.fromModel` Create Cameras from 3D Model · Layer > Camera
  `{comp?, layers?: 3D model layers (default selected)}`
- `camera.linkFocusToPoi` Link Focus Distance to Point of Interest · Layer > Camera
  `{comp?, camera?}`
- `camera.linkFocusToLayer` Link Focus Distance to Layer · Layer > Camera
  `{comp?, camera?, layer?}`
- `camera.setFocusToLayer` Set Focus Distance to Layer · Layer > Camera
  `{comp?, camera?, layer?}`
- `camera.analyze` Analyze
  `{layer?, effect?: uid, wait?}`
- `camera.cancel` Cancel
- `camera.solveStatus` 3D Camera Tracker Status
  `{layer?, effect?}`
- `camera.points` 3D Camera Tracker Points
  `{layer?, effect?, time? (comp s)} → the solved points visible at that time, in comp px`
- `camera.selectPoints` Select Track Points
  `{points: [id], add?, toggle?}`
- `camera.createFromSolve` Create from Camera Solve
  `{kind: text|solid|null|shadowCatcher|camera, points?: [id] (default selected), target?: {center, normal, size?} (comp world), multiple?, layer?, effect?}`
- `camera.create` Create Camera
  `{layer?, effect?}`
- `camera.setGroundPlane` Set Ground Plane and Origin
  `{points?: [id] (default selected), layer?, effect?}`
- `camera.deletePoints` Delete Selected Points
  `{points?: [id] (default selected), layer?, effect?, wait?}`
- `camera.stereoRig` Create Stereo 3D Rig · Layer > Camera
  `{comp? (a 3D composition), view?: anaglyph|sideBySide|left|right|balanced, sceneDepth? (% of width), convergence?: bool} -> {left, right, output, controls}`

## light

- `light.fromModel` Create Lights from 3D Model · Layer > Light
  `{comp?, layers?: 3D model layers (default selected)}`
- `light.controlWithCamera` Control Light with Camera · Layer > Light
  `{comp?, layers?: lights (default selected), camera? (default active), on?: bool (default toggle)}`
- `light.environmentBackground` Create Environment Light Background Layer · Layer > Light
  `{comp?, layer?: environment light (default selected / first)}`

## material

- `material.assignComposition` Composition as Texture · Layer > Material
  `{layer?|layers?, source: the composition to use (id or name; null removes), slot?: baseColor|emission, comp? (the layers' composition)} · the composition's frame at the layer's time becomes the texture of a 3D model, primitive or extrusion: baseColor is lit by the scene, emission shows it as it is; a composition that already shows this one is refused (a loop)`
- `material.set` Material Options
  `{layers?, castsShadows?: off|on|only, acceptsShadows?: off|on|only, acceptsLights?, appearsInReflections?, lightTransmission?, ambient?, diffuse?, specularIntensity?, specularShininess?, metal?, reflectionIntensity?, reflectionSharpness?, reflectionRolloff?, transparency?, transparencyRolloff?, indexOfRefraction? (1 to 5), overrideMaterial?, baseColor?, metallic?, roughness?, emissive?, time?}`
- `material.revealSource` Reveal Material Source in Project · Layer > Material
  `{layer?}`
- `material.importMaterialX` Import MaterialX · Layer > Material
  `{path (.mtlx), material? (name; the first by default), layers?, time?} · reads a MaterialX material (standard_surface, open_pbr_surface, UsdPreviewSurface or gltf_pbr: base colour or its image with tiling, metalness, roughness, emission, opacity, transmission and IOR) into the layers' Material Options with Override Material on; an input driven by anything but an image is reported in `notes` and left at its default`
- `material.listMaterialX` MaterialX Materials
  `{path (.mtlx)} -> {materials: names}`
- `material.reset` Reset Material · Layer > Material
  `{layers?}`
- `material.duplicateAssign` Duplicate and Assign Material · Layer > Material
  `{layers? (first = source)}`

## track

- `track.motion` Track Motion · Animation
  `{layer?}`
- `track.stabilize` Stabilize Motion · Animation
  `{layer?}`
- `track.new` New Tracker
  `{layer?, kind?: transform|stabilize|affine|perspective|raw, position?, rotation?, scale?, target?: layer}`
- `track.property` Track this Property · Animation
  `{layer?, source?: layer}`
- `track.select` Current Track
  `{layer?, tracker?: uid|name|#n}`
- `track.setType` Track Type
  `{layer?, tracker?, kind?: transform|stabilize|affine|perspective|raw, position?, rotation?, scale?}`
- `track.setTarget` Edit Target
  `{layer?, tracker?, target: layer|null}`
- `track.options` Motion Tracker Options
  `{layer?, tracker?, name?, channel?: rgb|luminance|saturation, blur? (px, 0 = off), enhance?, subpixel?, adaptEveryFrame?, threshold? (%), action?: continue|stop|extrapolate|adapt, trackShape?}`
- `track.setPoint` Move Track Point
  `{layer?, tracker?, point: n (1-based), center?: [x,y], featureSize?: [w,h], searchOffset?: [x,y], searchSize?: [w,h], attachOffset?: [x,y], move?: [dx,dy], time? (s), merge?}`
- `track.analyze` Analyze
  `{layer?, tracker?, direction?: forward|backward|frameForward|frameBackward, start? (s), end? (s), wait?: block until done}`
- `track.stop` Stop Analysis
  `{kind?: track|mask|warp|camera}`
- `track.apply` Apply
  `{layer?, tracker?, dimensions?: xy|x|y}`
- `track.reset` Reset
  `{layer?, tracker?}`
- `track.delete` Delete Tracker
  `{layer?, tracker?}`
- `track.editTargetDialog` Edit Target
- `track.optionsDialog` Options
- `track.extractMotionVectors` Extract Motion Vectors · Animation
  `{layers?|layer?, output?: pixels|colour} · applies Vector Blur set to show the layer's optical-flow motion vectors from each frame to the next (red = x, green = y; pixels keep float values for EXR, colour maps ±32 px to 0..1); Vector Blur set to Blurred blurs along the same vectors`
- `track.planar` Track Planar Surface · Animation
  `{layer?, mask?: uid|index|name (the surface: a four-point mask, or its bounds), surface?: [[x,y] x4], track?: forward|backward|both (leave out to reuse the layer's Perspective tracker), target?: layer, mode?: cornerPin|transform|stabilize (cornerPin pins the target to the four corners; transform moves, turns and scales the target with the surface; stabilize holds the tracked layer still), confidenceThreshold? (default 40), reference? (s), start?, end?, comp?} -> {frames, applied, mode, tracker, targetName, held: [times where the surface was lost and the last good fit was held], confidence: [{time, confidence (share of the surface's details that still fit, %), inliers}], suggestKeyframes: [times below the threshold: set a keyframe there by hand]} · one undo step; runs on the engine thread`
- `track.planarAnalyze` Analyze Planar Surface
  `{layer?, mask?, surface?, track?: forward|backward|both (default forward), confidenceThreshold?, reference?, start?, end?} -> as track.planar · tracks into a Perspective tracker on the layer without applying it`
- `track.planarApply` Apply Planar Track
  `{layer?, target? (not needed for stabilize), mode?: cornerPin|transform|stabilize} · applies the layer's Perspective tracker`
- `track.status` Tracker Status
  `{layer?, tracker?, confidenceThreshold? (default 40)} -> {tracker: {points, confidence: [{time, confidence}] (from the first point), lowConfidence: [times below the threshold, where a keyframe by hand helps]}, ...}`
- `track.warpStabilizer` Wrap Stabilization · Animation
  `{layer?, wait?: block until analyzed} → adds a Wrap Stabilization (or reuses the layer's) and analyzes the footage`
- `track.camera` Track Camera · Animation
  `{layer?, shotType?: fixed|variable|specify, aov?: degrees, solveMethod?: auto|typical|flat|tripod, detailed?, wait?} → adds a 3D Camera Tracker (or reuses the layer's), tracks features and solves the camera`
- `track.mask` Track Mask · Animation
  `{layer?, mask?: uid|index|name, method?: position|positionScale|positionScaleRotation|positionScaleRotationSkew|perspective|faceOutline|faceDetailed, direction?: forward|backward|frameForward|frameBackward, start? (s), end? (s), wait?: block until done}`
- `track.maskMethod` Mask Tracking Method
  `{method: position|positionScale|positionScaleRotation|positionScaleRotationSkew|perspective|faceOutline|faceDetailed}`
- `track.extractFaceMeasurements` Extract & Copy Face Measurements
  `{layer?} → keys a Face Measurements effect from the layer's Face Track Points (one key per tracked frame) and copies those keys`

## warp

- `warp.analyze` Analyze
  `{layer?, effect?: uid, wait?}`
- `warp.cancel` Cancel
- `warp.status` Wrap Stabilization Status
  `{layer?, effect?: uid}`

## roto

- `roto.models` Roto Paint Models
- `roto.model.select` Use Roto Paint Model
  `{id: classical|mobilesam, wait?} (Roto Paint and Object Matte use it; wait: loaded before returning)`
- `roto.model.install` Install Roto Paint Model
  `{path: weights file, id?, wait?} · verified against the official SHA-256`
- `roto.model.download` Download Roto Paint Model
  `{id, wait?} · the official weights, verified (uses the system curl)`
- `roto.model.remove` Remove Roto Paint Model
  `{id}`
- `roto.stroke` Roto Paint Stroke
  `{layer?, kind?: fg|bg|refine|refineErase, points: [[x, y], ...] (layer pixels), frame? (layer frame; default current), radius? (layer px; default the tool's diameter / 2), effect?, noPropagate?}`
- `roto.propagate` Propagate Roto Paint
  `{layer?, effect?, direction?: forward|backward|both, to? (layer frame: extend the span), wait?: block until done}`
- `roto.span` Set Segmentation Span
  `{layer?, effect?, start?, end? (layer frames)}`
- `roto.freeze` Freeze
  `{layer?, effect?, wait?}`
- `roto.unfreeze` Unfreeze
  `{layer?, effect?}`
- `roto.clearStrokes` Remove Roto Paint Strokes
  `{layer?, effect?, frame? (only this layer frame), kind?}`
- `roto.cancel` Stop Roto Paint
- `roto.options` Roto Paint Options
  `{diameter?, refineDiameter?, view?: alphaBoundary|alpha|alphaOverlay|none, overlayColor?: [r,g,b], overlayOpacity?, boundaryColor?: [r,g,b], autoPropagate?}`
- `roto.status` Roto Paint Status
  `{layer?, effect?, frame? (layer frame: also report its matte), matte?: include the matte (RLE, base64), compute?: compute the frame if needed, compareTo?: RLE matte to report the IoU against}`

## paint

- `paint.stroke` Paint Stroke
  `{layer?, kind?: brush|clone|eraser, points: [[x,y,pressure?],...] (layer space), time? (s) | frame?, duration? (s, drawing time for Write On), color?: [r,g,b,a], diameter?, angle?, hardness?, roundness?, spacing?, opacity?, flow?, mode?, channels?: RGBA|RGB|Alpha, durationMode?: constant|writeOn|singleFrame|custom, customFrames?, eraseMode?: layerSourceAndPaint|paintOnly|lastStrokeOnly, cloneSource?: layer id, clonePosition?: [x,y], cloneTimeShift? (s), lockSourceTime?, cloneTime? (s), sizePressure?, minSize?, opacityPressure?, flowPressure?}`
- `paint.options` Paint Options
  `{color?, background?, opacity?, flow?, mode?, channels?, durationMode?, customFrames?, eraseMode?, diameter?, angle?, roundness?, hardness?, spacing?, preset?, sizePressure?, minSize?, opacityPressure?, flowPressure?, clonePreset?, cloneSource?, clonePoint?, cloneOffset?, aligned?, lockSourceTime?, cloneTimeShift?, cloneTime?, showOverlay?, overlayOpacity?, overlayDifference?, reset?}`
- `paint.brushPreset` Brush Preset
  `{preset?: index | name}`
- `paint.setCloneSource` Set Clone Source
  `{layer?, point: [x,y]}`
- `paint.removeStroke` Delete Paint Stroke
  `{layer?, stroke: uid | name}`
- `paint.presets` Brush Presets

## puppet

- `puppet.addPin` Add Puppet Pin
  `{layer?, kind?: position|advanced|bend|starch|overlap, position: [x,y] (layer space), time? (s) | frame?, mesh?: uid, newMesh?, density?, expansion?, triangles?}`
- `puppet.movePin` Move Puppet Pin
  `{layer?, pin: uid | name, position: [x,y], time? | frame?, merge?}`
- `puppet.setPin` Edit Puppet Pin
  `{layer?, pin: uid | name, position?, scale? (%), rotation? (deg), amount? (%), extent? (px), inFront?, time? | frame?, merge?}`
- `puppet.removePin` Delete Puppet Pin
  `{layer?, pin?: uid | name, pins?: [uid | name...]} (default: the selected pins)`
- `puppet.selectPins` Select Puppet Pins
  `{layer?, pins: [uid | name...] ([] deselects), add?, toggle?}`
- `puppet.mesh` Puppet Mesh Options
  `{layer?, mesh?: uid, density?, expansion?, triangles?, showMesh?, time?, merge?}`
- `puppet.info` Puppet Mesh Info
  `{layer?, time? | frame?}`
- `puppet.recordPin` Record Puppet Pin
  `{layer?, pin: uid | name, samples: [[t, x, y]...] (t = seconds since the drag began, layer space), pins?: [uid | name...] (more pins that move by the same displacement), start? (s, default current time), speed? (%, Record Options), smoothing? (Record Options)}`
- `puppet.follow` Follow-Through
  `{layer?, leader?: uid | name (default: the first selected pin), pins?: [uid | name...] (default: the other selected pins), delay? (s, 0.1), amount? (%, 100), cascade? (true: the k-th nearest pin trails k x delay)}`
- `puppet.recordOptions` Record Options
  `{speed? (%, 100), smoothing? (0-100), useDraftDeformation?, showMesh?}`

## liquify

- `liquify.stroke` Liquify Stroke
  `{layer?, effect?, points: [[x, y]] (layer px), tool?: warp|turbulence|twirlClockwise|twirlCounterclockwise|pucker|bloat|shiftPixels|reflection|clone|reconstruction, brushSize?, brushPressure?, jitter?, cloneOffset? [dx, dy]}`
- `liquify.clear` Clear Liquify Mesh
  `{layer?, effect?}`

## contentFill

- `contentFill.set` Selection-Aware-Fill Settings
  `{method?: object|surface|edgeBlend, range?: workArea|entire, alphaExpansion? (px), lightingCorrection?: none|subtle|moderate|strong, referenceLayer?: layer|null, referenceTime? (s)}`
- `contentFill.generate` Generate Fill Layer
  `{layer?, method?: object|surface|edgeBlend, range?: workArea|entire, alphaExpansion? (px), lightingCorrection?: none|subtle|moderate|strong, referenceLayer?, referenceTime? (s), outputDir?, wait?: bool}`

## face

- `face.models` Face Tracking Models
  `{} -> the classical detector and the learned MediaPipe Face Landmarker (detector and 478-point mesh), which is installed and which one face tracking uses`
- `face.model.select` Use Face Tracking Model
  `{id: classical|facelandmarker, wait?}`
- `face.model.install` Install Face Tracking Model
  `{path: face_landmarker.task, id?} · verified against the official SHA-256`
- `face.model.download` Download Face Tracking Model
  `{id?: facelandmarker} · the official Face Landmarker bundle (Apache-2.0), verified against its SHA-256 (uses the system curl)`
- `face.model.remove` Remove Face Tracking Model
  `{id?}`

## essential

- `essential.addProperty` Add Property to Template Controls · Animation
  `{layer?, path|prop, comp?, name? (controller name, default the property's), group? (a group controller id)} · the property becomes a controller of the composition's template; every precomp layer of the composition gets it under Primary Properties`
- `essential.addComment` Add Comment
  `{comp?, text}`
- `essential.addGroup` Add Group
  `{comp?, name}`
- `essential.remove` Remove Controller
  `{comp?, controller (id, name or 1-based index)}`
- `essential.rename` Rename Controller
  `{comp?, controller, name?, text? (a comment's text)}`
- `essential.move` Move Controller
  `{comp?, controller, index (1-based), group? (a group controller id, or "" for none)}`
- `essential.setTemplateName` Set Template Name
  `{comp?, name}`
- `essential.open` Open in Template Controls
  `{comp?}`
- `essential.list` Template Controllers
  `{comp? (default: the composition open in Template Controls, else the active one)} -> {comp, templateName, controllers: [{id, name, kind: property|comment|group, group, layer, path, value, ui}], instances}`
- `essential.revertToMaster` Revert to Master
  `{layers?, controller? (default: all)} · precomp layers: Primary Properties follow the master values again`
- `essential.exportTemplate` Export as Motion Graphics Template · Composition
  `{comp?, path? (.fvxtemplate), folder? (default the Templates folder; the file is named after the template), name?, overwrite?: bool} · formvfx's own template: the composition, what it uses, its media and a poster frame in one file`
- `essential.importTemplate` Motion Graphics Template · File > Import
  `{path (.fvxtemplate), addToComp?: bool, comp?, time?} -> {comp, folder, layer}`
- `essential.templates` Installed Templates
  `{} -> templates in the Templates folder with name, size, duration, controller count and poster`
- `essential.installTemplate` Install Motion Graphics Template
  `{path (.fvxtemplate)} · copies it into the Templates folder`
- `essential.addMedia` Add Media Replacement
  `{layer (a footage or precomp layer in the primary composition), comp?, name?, group?} · each instance can swap that layer's source`
- `essential.addMirror` Add Mirror
  `{comp?, controller} · a second control for the same property`
- `essential.canAdd` Can Add Property to Template Controls
  `{layer?, path|prop} -> {can, reason?}`
- `essential.instance` Primary Properties of a precomp layer
  `{layer (a precomp layer), comp?} -> {source, properties: [{controller, name, kind, value, master, overridden}]}`
- `essential.linkProperty` Link Property to Control
  `{comp?, controller, layer?, path|prop} · the property follows the control by expression`
- `essential.unlinkProperty` Unlink Property
  `{layer?, path|prop}`
- `essential.pushToComp` Push Override Values to Source
  `{layer (an instance), comp?, controller?} · the instance's overrides become the master values`
- `essential.revert` Revert
  `{layers?, controller?} · instances follow the master values again`
- `essential.set` Set Primary Property
  `{layer (an instance), comp?, controller (id or name), value (a media control takes an item id or name)}`
- `essential.setName` Template Controls Name
  `{comp?, name}`
- `essential.setPrimary` Primary Composition
  `{comp}`
- `essential.soloSupported` Solo Supported Properties
  `{comp?, layers?} · shows in the Timeline only the properties Template Controls can take`
- `essential.templateInfo` Template Information
  `{path (.fvxtemplate or .mogrt)} -> {name, madeIn, opens, size, duration, controls, poster}`

## expr

- `expr.errors` Expression errors (the error bar)
  `{comp?, time? (s)}`
- `expr.languageMenu` Expression Language Menu
  `{} -> {categories: [{name, items}]}`

## script

- `script.run` Run Script
  `{code (JavaScript with the standard compositor scripting object model: app.project, CompItem, layers, properties, File, ScriptUI), file? (shown as $.fileName)} → {ok, result, output, error: {message, line}}; the whole script is one undo step`

## scriptui

- `scriptui.list` ScriptUI Windows
- `scriptui.event` ScriptUI Event
  `{window, control, event: click|change|changing|doubleclick, text?, value?, selection?} · runs the control's handler`
- `scriptui.close` Close ScriptUI Window
  `{window}`
- `scriptui.openPanel` Open ScriptUI Panel
  `{name (an installed ScriptUI panel)}`
- `scriptui.get` Script Window Controls
  `{window? (id or title; default all)} -> each control's id, type, text, value, items and selection`
- `scriptui.set` Set Script Window Control
  `{window?, control (id, name or text), text?, value?, selection?, notify?: bool (run onChange, default true)}`
- `scriptui.click` Click Script Window Control
  `{window?, control (id, name or text)} · a button's onClick, or OK and Cancel closing a dialog`

## render

- `render.aov` Render Passes · Composition > Save Frame As
  `{output: .exr path (#### for the frame number), comp?, time?, frames?: [first, last] (composition frames), aovs?: [depth, normal, motion, objectId, cryptomatte] (default all), scale?, beauty?: bool (default true: R, G, B, A too)} -> {files, passes, objects} · 32-bit float EXR with Z, N.X/Y/Z, motion.X/Y (pixels to the next frame), objectId and coverage (formvfx/objectIds names them) and a CryptoObject layer with a manifest of layer names; formvfx reads them back with layer.aov and the 3D Channel effects`
- `render.quality3d` 3D Render Quality · Composition
  `{comp?, tier?: draft|preview|final, samples? (0 = the tier's own: preview 16 in the viewer and 64 when rendering, final 256), bounces? (6), denoise?: bool} -> the settings and the last path-tracer error, if any · draft is formvfx's own 3D renderer; preview and final path-trace the composition's 3D layers with FormShot (models, primitives and extrusions as meshes, other 3D layers as cards, formvfx lights, ambient light as the environment, the active camera) and switch it to the advanced 3D renderer`
- `render.addOutputModule` Add Output Module · Composition
  `{item?|index? (default: the last item), format?, output?, channels?, quality?, bitrate?, proresProfile?, audio?, template?}`
- `render.preRender` Pre-render · Composition
  `{comp?, output?: path|template, format?} -> a Render Queue item with the Pre-render templates that imports the result and replaces the composition's usage`
- `render.saveCurrentPreview` Save Current Preview · Composition
  `{comp?, path (.mp4 or .mov), resolution?} -> renders the work area now`
- `render.backend` Video Rendering and Effects
  `{backend?: gpu|cpu (omit to read)} -> {backend, gpu, gpuAvailable}`

## renderQueue

- `renderQueue.add` Add to Render Queue · Composition · Cmd+M
  `{comp?, template? (Render Settings template), outputModule? (Output Module template), format?: h264|hevc|av1|prores|webm|gif|png|jpeg|tiff|exr|wav|aiff, output? (path or template like [compName].[fileExtension]), log?: errorsOnly|plusSettings|plusPerFrameInfo, quality?: best|draft or 1-100, resolution?: full|half|third|quarter|scale, timeSpan?: workArea|comp|custom, start? (s), end? (s), duration? (s), frameRate?, colorDepth?, motionBlur?, channels?: rgb|rgba|alpha, bitrate? (kbps), proresProfile?, audio?: auto|on|off, outputSpace?, depth?: 8|16|32 (values as in setRenderSettings and setOutputModule)}`
- `renderQueue.list` Render Queue Items
- `renderQueue.remove` Remove from Render Queue
  `{item?|index?}`
- `renderQueue.setOutput` Output To
  `{item?|index?, module?: n (1 = first), path (or a template like [compName]_[#####].[fileExtension])}`
- `renderQueue.setRender` Render Checkbox
  `{item?|index?, render?: bool (toggles)}`
- `renderQueue.setFormat` Output Module Format
  `{item?|index?, module?, format}`
- `renderQueue.setRenderSettings` Render Settings
  `{item?|index?, template?: name, quality?: best|draft|current, resolution?: full|half|third|quarter|scale, proxyUse?: current|all|comp|none, effects?: current|allOn|allOff, solo?: current|allOff, guideLayers?: current|allOff, colorDepth?: current|8|16|32, frameBlending?: current|onForChecked|offForAll, fieldRender?: off|upper|lower, pulldown?: off|WSSWW|SSWWW|SWWWS|WWWSS|WWSSW, motionBlur?: bool|current|onForChecked|offForAll, timeSpan?: workArea|comp|custom, start?: s, end?: s, duration?: s, frameRate?: fps|null, skipExisting?: bool, storageOverflow?: bool}`
- `renderQueue.setOutputModule` Output Module Settings
  `{item?|index?, module?: n (1 = first), template?: name, format?: h264|hevc|av1|prores|webm|png|jpeg|tiff|exr|gif|wav|aiff, channels?: rgb|rgba|alpha, color?: straight|premultiplied, quality?: 1-100, bitrate?: kbps, webmBitrate?: bool, keyframeInterval?: frames (0 = auto), proresProfile?: proxy|lt|standard|hq|4444|4444xq, profile?: main|main10|high, rateControl?: bitrate|quality, webmCodec?: vp9|av1, audioBitrate?: kbps, crop?: bool|{top?, left?, bottom?, right?}, cropTop?, cropLeft?, cropBottom?, cropRight?, resize?: bool|{width, height}, resizeWidth?, resizeHeight?, postRenderAction?: none|import|importAndReplace|setProxy, audio?: auto|on|off, sampleRate?, audioChannels?: mono|stereo, audioFormat?: 16|24|32, outputSpace?, depth?: 8|16|32, loop?: bool, output?}`
- `renderQueue.move` Move in Render Queue
  `{item?|index?, to: n (1-based)}`
- `renderQueue.duplicate` Duplicate Render Item
  `{item?|index?}`
- `renderQueue.templates` Render Templates
- `renderQueue.saveTemplate` Save Template
  `{kind: renderSettings|outputModule, name, item?|index? (save from this item), from?: template to copy, module?, params?: {setRenderSettings / setOutputModule keys}}`
- `renderQueue.deleteTemplate` Delete Template
  `{kind: renderSettings|outputModule, name}`
- `renderQueue.setTemplateDefault` Set Template Default
  `{kind: renderSettings|outputModule, slot: movie|still|preRender|movieProxy|stillProxy, name}`
- `renderQueue.applyTemplate` Apply Template
  `{item?|index?, renderSettings?: template name, outputModule?: template name, module?: n}`
- `renderQueue.setLog` Render Queue: Log
  `{item?|index?, log: errorsOnly|plusSettings|plusPerFrameInfo}`
- `renderQueue.setNotify` Notify When Done
  `{notify?: bool (toggles)}`
- `renderQueue.setOverflowFolders` Storage Overflow Folders
  `{folders: [path, ...] (used in order when the output volume fails)}`
- `renderQueue.render` Render
  `{wait?: bool}`
- `renderQueue.stop` Stop Rendering
- `renderQueue.formats` Output Formats
- `renderQueue.setColor` Output Module Color
  `{item, outputSpace? (working, srgb, rec709, rec2020, p3, rec2100pq, rec2100hlg ... or an OCIO colour space or `Display | View`), depth?: 8|16 (16-bit PNG, TIFF, ProRes and 10-bit HEVC)}`

## playback

- `playback.toggle` Play / Stop · Space
- `playback.audio` Audio · Composition > Preview
  `{value?: include audio in previews}`
- `playback.cacheWhenIdle` Cache Frames When Idle · Composition > Preview
  `{value?}`
- `playback.scrubAudio` Scrub Audio · Composition > Preview
  `{value?: bool} · plays a short slice of audio while dragging the time`
- `playback.settings.get` Preview Settings
  `{} -> {includeAudio, loop, cacheBeforePlayback, range, resolution, frameRate, skip, fullScreen, scrubAudio, fastPreviews}`
- `playback.settings.set` Change Preview Settings
  `{includeAudio?, loop?, cacheBeforePlayback?, range?: workArea|workAreaExtended|comp|aroundCurrent|playFromCurrent, resolution?: auto|full|half|third|quarter, frameRate?: auto|fps, skip?: frames, fullScreen?, scrubAudio?}`

## view

- `view.channel` Show Channel
  `{channel: RGB|Red|Green|Blue|Alpha}`
- `view.snapping` Snapping · View
  `{value?: bool}`
- `view.layout` View Layout
  `{views: 1|2|4}`
- `view.set3DView` Switch 3D View
  `{view: activeCamera|default|front|left|top|back|right|bottom|custom1|custom2|custom3, comp?}`
- `view.3d.activeCamera` Active Camera · View > Switch 3D View · F12
  `{comp?}`
- `view.3d.default` Default · View > Switch 3D View
  `{comp?}`
- `view.3d.front` Front · View > Switch 3D View · F10
  `{comp?}`
- `view.3d.left` Left · View > Switch 3D View
  `{comp?}`
- `view.3d.top` Top · View > Switch 3D View
  `{comp?}`
- `view.3d.back` Back · View > Switch 3D View
  `{comp?}`
- `view.3d.right` Right · View > Switch 3D View
  `{comp?}`
- `view.3d.bottom` Bottom · View > Switch 3D View
  `{comp?}`
- `view.3d.custom1` Custom View 1 · View > Switch 3D View · F11
  `{comp?}`
- `view.3d.custom2` Custom View 2 · View > Switch 3D View
  `{comp?}`
- `view.3d.custom3` Custom View 3 · View > Switch 3D View
  `{comp?}`
- `view.3d.last` Switch to Last 3D View · View
  `{comp?}`
- `view.reset3DView` Reset 3D View · View
  `{comp?, view?}`
- `view.set3DViewCamera` Set 3D View Camera
  `{view?, eye? [x,y,z], poi? [x,y,z], zoom? (orthographic views: scale)}`
- `view.get3D` 3D View State
  `{comp?} → current 3D view, view camera, active camera layer, lights`
- `view.lookAtSelected` Look at Selected Layers · View · Cmd+Alt+Shift+\
  `{comp?, layers?}`
- `view.lookAtAll` Look at All Layers · View
  `{comp?}`
- `view.setRegionOfInterest` Region of Interest
  `{rect? [x,y,w,h]|null}`
- `view.resetExposure` Reset Exposure
  `{value?}`
- `view.addGuide` Add Guide
  `{orientation: horizontal|vertical, position}`
- `view.clearGuides` Clear Guides · View
- `view.zoomIn` Zoom In · View · .
- `view.zoomOut` Zoom Out · View · ,
- `view.fit` Resolution and Fit · View · Shift+/
- `view.fullScreen` Full Screen · View
- `view.newViewer` New Viewer · View · Alt+Shift+N
  `{} · another Composition viewer of the active comp; the one in use is locked`
- `view.splitLockedViewer` Split with New Locked Viewer · View
  `{comp?, view?: 3D view id}`
- `view.closeLockedViewer` Close Locked Viewer
- `view.takeSnapshot` Take Snapshot · View · Shift+F5
  `{comp?, scale?: 0.05..1}`
- `view.showSnapshot` Show Snapshot · View
  `{value?}`
- `view.displayColorManagement` Use Display Color Management · View
  `{value?: bool}`
- `view.simulateOutput` Simulate Output · View
  `{profile: none|srgb|rec709|rec2020|p3|dciP3|mac18|rec2100pq|rec2100hlg|..., preserveRgb?: bool}`
- `view.exportGuides` Export Guides · View
  `{path}`
- `view.importGuides` Import Guides · View
  `{path}`
- `view.grid` Show Grid · View · Cmd+'
  `{value?}`
- `view.guides` Show Guides · View · Cmd+;
  `{value?}`
- `view.lockGuides` Lock Guides · View · Cmd+Alt+Shift+;
  `{value?}`
- `view.snapToGrid` Snap to Grid · View · Cmd+Shift+'
  `{value?}`
- `view.snapToGuides` Snap to Guides · View · Cmd+Shift+;
  `{value?}`
- `view.rulers` Show Rulers · View · Cmd+R
  `{value?}`
- `view.options` View Options · View · Cmd+Alt+U
- `view.layerControls` Show Layer Controls · View · Cmd+Shift+H
  `{value?}`
- `view.panelBackground` Panel Background Color
  `{color?: black|darkGray|mediumGray|lightGray|white|custom|#hex, pick?: true}`
- `view.res.full` Full · View > Resolution · Cmd+J
- `view.res.half` Half · View > Resolution · Cmd+Shift+J
- `view.res.third` Third · View > Resolution
- `view.res.quarter` Quarter · View > Resolution · Cmd+Alt+Shift+J
- `view.res.custom` Custom · View > Resolution
  `{factor?: 1..40 (render every n-th pixel)}`
- `view.exposure` Adjust Exposure
  `{value? (stops) | delta?} · the viewer only, never the render`
- `view.customRgb` My Custom RGB
  `{red?, green?, blue?: bool, show?: bool (default true: switches the viewer to Custom)}`
- `view.displayColor` Viewer Color State
  `{} -> {channel, customRgb, exposure, displayColorManagement, simulateOutput, fastPreviews, workingSpace}`
- `view.extendedViewer` Extended Viewer · View
  `{value?: bool (default toggle)} · the composition frame alone in its own window, for a second display`
- `view.fastPreviewMode` Fast Previews
  `{mode: off|adaptive|draft|fastDraft|wireframe}`
- `view.moveGuide` Move Guide
  `{comp?, index (0-based), position (px)}`
- `view.removeGuide` Remove Guide
  `{comp?, index}`
- `view.shareViewOptions` Share View Options · View > Switch View Layout
  `{value?: bool}`
- `view.assign3dShortcut` Assign Shortcut to 3D View · View > Assign Shortcut
  `{view (front, left, top, back, right, bottom, custom1-3, activeCamera), key: F10|F11|F12}`

## window

- `window.panel` Show Panel
  `{panel}`
- `window.workspace` Workspace
  `{name}`
- `window.resetWorkspace` Reset Workspace · Window > Workspace
- `window.saveWorkspace` Save Changes to this Workspace · Window > Workspace
- `window.saveWorkspaceAs` Save as New Workspace · Window > Workspace
  `{name}`
- `window.editWorkspaces` Edit Workspaces · Window > Workspace
  `{name, rename?: new name, delete?: bool}`
- `window.assignWorkspaceShortcut` Assign Shortcut to Workspace · Window > Assign Shortcut
  `{name (workspace), key: Shift+F10|Shift+F11|Shift+F12}`
- `window.scriptPanel` ScriptUI Panel
  `{name (an installed ScriptUI panel)}`

## editor

- `editor.state` Editor State
  `{} -> {project, activeComp, openComps, time, selection, viewer, footagePanel, mediaBrowser, learn, jobs, undo, redo}`

## scopes

- `scopes.analyze` Color Scopes
  `{comp?, time?, scope?: all|histogram|waveform|parade|vectorscope, maxSide?, columns?, levels?, vectorscopeSize?} -> Rec. 709 histograms, waveform, parade, vectorscope and luma stats of the frame`

## cache

- `cache.diskStats` Disk Cache Statistics
  `{} · folder, size, frame count, limit, hits`
- `cache.cleanDisk` Empty Disk Cache · Edit > Purge

## jobs

- `jobs.list` Background Jobs
  `{} -> [{id (render | task:[n] | watch), kind, label, done, total, cancellable}]`
- `jobs.wait` Wait for Background Jobs
  `{timeout? (s, default 600)} -> {waited, timedOut?, running}`
- `jobs.cancel` Cancel Job
  `{job?: render|track|maskTrack|warp|camera|roto|fill|footageCheck|watch|task:[n]|all (default all)}`

## mediaBrowser

- `mediaBrowser.list` List Folder
  `{path?, importableOnly?: bool} -> {path, parent, entries: [{name, path, kind: folder|file|sequence, frames?, size, modified, importable}], favorites, actions}`
- `mediaBrowser.go` Go to Folder
  `{path?: folder | ".." (default: home), importableOnly?}`
- `mediaBrowser.addFavorite` Add to Favorites
  `{path? (default: the current folder)}`
- `mediaBrowser.removeFavorite` Remove from Favorites
  `{path? (default: the current folder)}`
- `mediaBrowser.fileInfo` File Info
  `{path} -> {name, size, modified, width, height, duration, frameRate, codec, hasVideo, hasAudio, sequenceFrames?}`
- `mediaBrowser.import` Import
  `{paths (files, a sequence's first frame, or folders: a folder of numbered stills comes in as one sequence), addToComp?, comp?, time?, position?}`
- `mediaBrowser.action` Media Browser Action
  `{action: refresh|home|reveal|importAll}`

## templates

- `templates.list` Project Templates
  `{thumbnails?: bool} -> [{id, name, description, category, builtin, width, height, frameRate, duration, controls, thumbnail? (hex RGB 256x144)}]`
- `templates.thumbnail` Template Thumbnail
  `{id} -> {id, width, height, rgb (hex)}`
- `templates.create` New Project from Template
  `{id | path (.fvxprojt), projectPath? (.fvxproj to save the new project as), footageDir?} -> an untitled copy with its embedded footage extracted`
- `templates.saveAs` Save as Template · File
  `{name, description?, category?, overwrite?: bool (default true), embedFootage?: bool (default true), embedLimitMB? (default 256)} · the whole project as a .fvxprojt in the Project Templates folder`
- `templates.delete` Delete Template
  `{id (user/[file] from templates.list)}`

## prefs

- `prefs.open` Open Settings
  `{page?: general|previews|disk|memory|roto|face|interface}`
- `prefs.reset` Reset Settings
  `{page? (default: every page)} -> {reset: [keys]}`
- `prefs.pages` Settings Pages
- `prefs.get` Get Setting
  `{key}`
- `prefs.set` Change Setting
  `{key, value}`

## shortcuts

- `shortcuts.list` Keyboard Shortcuts
- `shortcuts.set` Set Shortcut
  `{command, keys: [string]}`
- `shortcuts.reset` Reset Shortcut
  `{command?}`
- `shortcuts.conflicts` Shortcut Conflicts
- `shortcuts.preset` Keyboard Shortcut Preset
  `{op: select|new|duplicate|delete|rename, name?, from?, newName?}`
- `shortcuts.export` Export Keyboard Shortcuts
  `{preset?, path?}`
- `shortcuts.import` Import Keyboard Shortcuts
  `{path? | preset?: exported document, name?}`

## storage

- `storage.info` Browser Storage
  `{} -> {available, backend, usage, quota, persisted, folders, files: {count, bytes, media, projects, autoSaves}, diskCache}`
- `storage.persist` Request Persistent Storage
  `{} -> {requested, persisted} (disk storage is always persistent)`
- `storage.clear` Clear Browser Storage
  `{what: diskCache|media|autoSaves|all} -> {cleared, entries, bytes, keptInUse} (imported media the open project uses is kept; saved projects are never deleted)`

## app

- `app.about` About formvfx · Help
- `app.settings` Settings · Edit · Cmd+,
  `{page?}`
- `app.commandPalette` Command Palette · Window
  `{query?}`
- `app.keyboardShortcuts` Keyboard Shortcuts · Edit · Cmd+Alt+'
- `app.capabilities` App Capabilities
- `app.find` Find · File · Cmd+F
  `{query?}`
- `app.quit` Quit formvfx · Cmd+Q
- `app.gpuInfo` GPU Information
- `app.hide` Hide formvfx
- `app.hideOthers` Hide Others
- `app.showAll` Show All
- `app.templates` Templates
  `{kind: renderSettings|outputModule}`

## engine

- `engine.batch` Run Commands (Batch)
  `{steps: [{command, params?}], label?, atomic?: bool} (a string "$N" or "$N.key" is step N's result, 1-based)`

## command

- `command.list` Commands
  `{filter?, schemas?: bool}`
- `command.describe` Describe Command
  `{command}`

## motion

- `motion.sketch` Motion Sketch
  `{layer?, points: [[t, x, y]…] (t = capture seconds) | [[x, y]…] (one per frame), start? (s), captureSpeed? (%, 100), smoothing? (px, 1)}`

## learn

- `learn.list` Learn Tutorials
  `{} -> [{id, title, summary, minutes, steps}]`
- `learn.start` Start Tutorial
  `{id}`
- `learn.state` Tutorial State
  `{} -> {tutorial, step, steps, done, current: {title, text, target, accepts}} | null`
- `learn.step` Tutorial Step
  `{action?: next|back|showMe|goto, index?} · a step also completes when one of its `accepts` commands runs`
- `learn.stop` Close Tutorial

## help

- `help.docs` formvfx Help · Help · F1
  `{page?: help|manual|start|scripting|expressions|effects|commands|agents|parity|plugins} -> {url}`
- `help.systemInfo` System Information
  `{} -> {formvfx, os, arch, cpus, gpu, ffmpeg, engineData, userData, diskCache, ...}`
- `help.systemReport` System Compatibility Report · Help
  `{quiet?: bool} -> {path, checks, ok} · also written to System Report.txt in the data folder`
- `help.enableLogging` Enable Logging · Help
  `{on?: bool (toggles)} · every command, its result and its time are appended to logs/formvfx.log`
- `help.revealLogFile` Reveal Logging File · Help
- `help.inAppTutorials` In-App Tutorials · Help
  `{} · opens the tutorials; learn.* drives them`
- `help.openDemo` Open a Demo
  `{demo: coastline|keying|motion} · the window builds that demo as a new unsaved project from the media it ships (coastline: the title sequence on real footage; keying: Keylight, a track, roto and stabilizing; motion: 3D cards, a camera, kinetic type and expressions)`

## behavior

- `behavior.add` Add Behavior · Animation > Behaviors
  `{layer?, property? (a path like transform/position or a uid; default the selected property), kind: wiggle|oscillate|spring|bounce|loopCycle|loopPingPong|loopContinue, params?: {wiggle: frequency=2 amplitude=20 octaves=1 multiplier=0.5 · oscillate: frequency=1 amplitude=50 angle=0 phase=0 decay=0 start=0 waveform=sine|triangle|square|saw · spring: amplitude=0.1 frequency=2 decay=2 · bounce: elasticity=0.7 gravity=4000 maxBounces=8 · loops: direction=out|in|both keyframes=0}} -> {index, behaviors} · a live expression kept on the property; behaviors stack in order and loops run first`
- `behavior.list` List Behaviors
  `{layer?, property?} -> [{index, kind, params}]`
- `behavior.remove` Remove Behavior · Animation > Behaviors
  `{layer?, property?, index (0-based)} · with none left the plain value returns`
- `behavior.clear` Clear Behaviors · Animation > Behaviors
  `{layer?, property?}`

## clipboard

- `clipboard.pasteSvg` Paste Vector as Shapes
  `{svg (markup), name?, comp?} → {layer, shapes}`

## cloner

- `cloner.create` Create Cloner · Layer > Cloner
  `{layer?, mode?: linear|grid|radial (default linear), count (copies including the original; 2 to 2000), rows?, columns?, radius? (radial; default 200), offset?: {position: [x, y] (step or grid spacing), rotation (deg per copy), scale (percent factor per copy; default 100), opacity (percent change per copy), time (s per copy when the layer has time remapping)}} -> {controller, layers} · a controller null holds the controls; every copy reads them through expressions`
- `cloner.remove` Remove Cloner · Layer > Cloner
  `{controller (the controller layer)} · deletes the copies and the controller and frees the original`

## color

- `color.spaces` Colour Spaces
  `{config? (.ocio path; empty for the project's)} · working spaces, profiles, OCIO colour spaces, displays, views, looks and roles`
- `color.convert` Convert Colours
  `{values: [[r,g,b]...], src?, dst?, display?, view?, looks?, inverse?: bool, config?} · converts through formvfx's profiles or the OCIO config`

## data

- `data.import` Data · File > Import
  `{path (.csv .tsv or .json; JSON may be an array of objects or arrays or an object of arrays), name?} -> {item, name, columns, rows}`
- `data.link` Link Data to Property · Animation > Behaviors
  `{item (id or name), column (name or index; a list of them for point or colour properties), layer?, property?, mode?: keyframes|expression (default keyframes), start? (comp s of the first row; default 0), rate? (rows per second; default the comp frame rate), scale? (default 1), offset? (default 0)} -> {mode, keys|rows} · keyframes bake the rows; expression embeds them in a live expression`
- `data.list` Data Items
  `{item?, rows? (preview count)} -> [{item, name, path, columns, rows, preview}]`

## export

- `export.slicesFromGuides` Slices from Guides · File > Export
  `{comp?, folder, time? (s; default the current time), format?: png} -> {files: [{path, row, column, x, y, width, height}]} · the comp frame cut at the guides (the comp edges count) into comp_r{row}_c{col}.png from 1`

## extensions

- `extensions.list` Extensions
  `{} -> {folder, extensions: [{id, name, main, width, height, kind: cep|formvfx}]}`
- `extensions.install` Install Extension · Window > Extensions
  `{path (an extension folder with CSXS/manifest.xml or manifest.json, or a .zxp or .zip of one)}`
- `extensions.uninstall` Uninstall Extension
  `{id}`
- `extensions.open` Open Extension
  `{id} · docks the extension's HTML panel`
- `extensions.evalScript` Evaluate Script for an Extension
  `{script, extension?} -> {result (a string, as CSInterface.evalScript gives it)}`

## mesh

- `mesh.setGraph` Mesh Recipe
  `{layer?|layers?, nodes: [{op: primitive|model|subdivide|transform|instance|cameraProject|smoothNormals, ...}] (mesh.nodeKinds; [] removes)} · a chain of mesh nodes on a 3D model or primitive layer, run in layer space before its transform: subdivide an imported model (Catmull-Clark or bilinear), place copies on points or a grid, add primitives, and project texture coordinates from the active camera; a wrong node changes nothing`
- `mesh.graph` Read Mesh Recipe
  `{layer?} -> {nodes}`
- `mesh.nodeKinds` Mesh Node Kinds
  `-> {nodes: [{op, socket: mesh, help}]}`

## multiEdit

- `multiEdit.set` Multi-Edit Mode
  `{mode?: uniform|linear|relative|additive|multiply|periodic|random, cycle?: 1|-1, nudge?: 1|-1, proportional?, multiplier?, frequency?, signed?, seed?, amplitude?}`

## physics

- `physics.bake` Bake Physics · Animation > Physics
  `{layers? (default the selection)|layer?, gravity? (px/s2; default 980), bounce?: 0..1 (default 0.6), friction? (default 0.2), floor? (comp y px; default the comp height), walls?: bool (default true), start? (s; default the work area start), end? (s; default the work area end), shape?: auto|circle|box} -> {frames, start, end, bodies} · bakes position (and rotation of circles) keyframes at the frame rate as one undo step; boxes collide with each other as boxes and with circles as circles of equal area`

## proc

- `proc.nodeKinds` Recipe Node Kinds
  `{search?, category?} -> nodes: [{id, name, category, takesSecondInput, params}] · every effect is a node; Recipe Nodes add Solid Colour, Transparent, Layer Input, Blend Inputs, Matte From Input, Displace By Input, Transform Image and GLSL Shader`
- `proc.graph` Recipe Graph
  `{layer?, recipe?: uid|name} -> {uid, name, nodes: [{uid, name, effect, enabled, takesSecondInput, params (current values)}], links: [{from, to, input}], output, exposed}`
- `proc.add` Add Recipe Node
  `{layer?, recipe?, effect: id|name, name?, params?, from?: node uid|name (link its output into this node's input 0), output?: bool (default true: make it the recipe's output)} -> {node}`
- `proc.remove` Remove Recipe Node
  `{layer?, recipe?, node} · links through it are joined around it`
- `proc.connect` Connect Recipe Nodes
  `{layer?, recipe?, from: node, to: node, input?: 0|1|2|3} · replaces what fed that input; refuses loops; 2 and 3 only on GLSL Shader`
- `proc.disconnect` Disconnect Recipe Nodes
  `{layer?, recipe?, to: node, input?: 0|1} · an unlinked input 0 takes the layer`
- `proc.set` Set Recipe
  `{layer?, recipe?, node?, params?: {param: value}, enabled?: bool, exposed?: {name: value}, output?: node, description?} · node parameters are also ordinary effect properties (prop.set, keyframes, expressions)`
- `proc.expose` Expose Recipe Parameter
  `{layer?, recipe?, node, param, name?, remove?: bool} · exposed parameters are what recipe.apply and recipe.describe use`
- `proc.preview` Preview Recipe Node
  `{layer?, recipe?, node?: uid|name (default: the recipe's output), time?, maxSide? (default 320)} -> {width, height, png (base64), shaderError} · the layer alone with that node as the output, without changing the project`
- `proc.valueKinds` Value Node Kinds
  `-> {sockets, values: [{op, out, inputs: [{name, type}], help}], operators} · the number, vector, colour and path nodes, with their socket types`
- `proc.bind` Add Operator · Animation
  `{layer?, prop? (default: every selected property; a path or uid: any number, point, colour or path property, on a mask, a shape group, a text animator, an effect or the transform), operator?: wiggle|sine|random|quantise|smooth|audio|table|remap|offsetPath, params?: the operator node's fields, values?: [{key, op, ...}], output?: key, component?} -> {path, value, error} · drives the property from a value graph each frame (one node with `operator`, or a whole graph); a wrong socket type changes nothing. Replaces the property's expression`
- `proc.binding` Read Operator
  `{layer?, prop} -> {bound, graph, type} · the value graph driving a property, if any`
- `proc.unbind` Remove Operator · Animation
  `{layer?, prop? (default: every selected property)} -> {removed} · removes a value graph from a property (a hand-written expression is left alone)`
- `proc.replaceSource` Replace Source with Procedural · Layer
  `{layer?, recipe?: name|object (default: transparent), params?, replaceEffects?} -> {layer, applied} · the layer's own picture is ignored and the recipe makes it; the recipe goes first in the effect stack; one undo step`

## recipe

- `recipe.list` Recipes
  `{search?, tag?} -> recipes: one line each (name, description, tags, source built-in|library, exposed parameter names), inProject: recipe groups on layers, folder · cheap: read this before building anything by hand`
- `recipe.describe` Describe Recipe
  `{recipe: name|.fvxrecipe path|object} -> name, description, tags, node count, params: [{name, type, default, min?, max?, options?}] · what recipe.apply's `params` accepts`
- `recipe.validate` Validate Recipe
  `{recipe: object|name} -> {ok, problems: [every problem at once: unknown effects or parameters, wrong value types, links to missing nodes, input 1 on a node that takes one image, loops, shader compile errors with lines]} · changes nothing`
- `recipe.apply` Apply Recipe · Effect
  `{recipe: name (recipe.list)|.fvxrecipe path, layer?|layers?, params?: {exposed name: value}, first?: bool (put it before the layer's other effects), replaceEffects?: bool} · one undo step; the recipe becomes one group in Effect Controls with its nodes inside, every node parameter keyframable`
- `recipe.build` Build Recipe
  `{recipe: {name?, description?, nodes: [{key, effect: id|name, name?, params?: {param: value}}], links?: [{from: key, to: key, input?: 0|1|2|3}], output?: key, exposed?: [{node: key, param, name?}], values?: [{key, op, ...}] (number, vector, colour and path nodes; proc.valueKinds lists them), binds?: [{node: key, param, value: value key, component?}]}, layer?|layers?, params?, first?, replaceEffects?} · checks the whole graph first and applies nothing unless all of it is valid (every problem is returned at once, a wrong socket type among them); one undo step. A node's input 0 is the image it changes (the layer when unlinked); input 1 is the second image of Blend Inputs, Matte From Input, Displace By Input and GLSL Shader; inputs 2 and 3 are a GLSL Shader's iChannel2 and iChannel3. A bind drives an image node parameter from a value node each frame. A shader's `// @param name default min max` lines name Parameter 1 to 4. Values: numbers, true/false, [x, y], #rrggbb or [r, g, b], option names`
- `recipe.save` Save Recipe
  `{layer?, recipe?: uid|name (the layer's recipe; without one, the layer's whole effect stack in order), name?, description?, tags?, overwrite?: bool} -> {path, recipe} · writes ~/.formvfx/recipes/[name].fvxrecipe`
- `recipe.fromSelection` Effects to Recipe · Effect
  `{layer?, effects?: [uids] (default: all the layer's effects), name?, save?: bool} -> {recipe, graph} · moves those effects, in order, into one recipe group (one undo step)`
- `recipe.export` Export Recipe
  `{path, recipe?: name|uid, layer?} -> {path} · a library recipe by name, or a layer's recipe or effect stack, as a .fvxrecipe file`
- `recipe.import` Import Recipe
  `{path: .fvxrecipe, name?, overwrite?} -> {path, recipe} · checks it, then copies it into the recipe library`
- `recipe.diff` Compare Recipes
  `{a: name|object, b: name|object} -> {same, changes: [{node, change: added|removed|effect|params, from?, to?}, links, exposed]}`
- `recipe.thumbnail` Recipe Thumbnail
  `{recipe: name|.fvxrecipe path|object, width? (192), height? (108), time? (1)} -> {name, width, height, png (base64)} · the recipe on a small test picture, rendered apart from the project`

## rig

- `rig.ikCreate` Create Two-Bone IK · Animation > Rigging
  `{upper, lower, end (layers in a parent chain upper > lower > end; they are parented when not), goal? (an existing layer; otherwise a null is made at the end layer), bend?: 1|-1 (elbow side; default 1), stretch?: bool (the chain scales to reach a far goal; default false)} -> {goal, upper, lower, end, switch} · live expressions on the rotations; the goal carries an IK Enabled checkbox (unchecked keeps the keyed rotations)`
- `rig.ikRemove` Remove Two-Bone IK · Animation > Rigging
  `{upper} · clears the IK expressions and removes the goal null it made`

## stage

- `stage.prims` Stage Prims
  `{layer? (a stage layer) | path?, variants?, hidden?} -> {prims: [{path, type, visible}], variantSets: [{set, choices, selected}], cameras, lights, notes}`
