# Manual: Effects and 3D

Effects, plug-ins, procedural recipes, and working in 3D. Part of the [[User-Manual]].

## Effects

- **Effect > [category]**, or search by name in **Effects & Presets** and double-click, applies one of 306 effects in 21 categories: keying, paint, colour, channel, blurs, distortions, generators, stylize and perspective, noise, time, transitions, simulation, immersive video, text, utility, obsolete, the 3D Channel set (for OpenEXR passes), Curl Noise and 13 audio effects.
- **Effect Controls** edits the parameters; point parameters show handles in the viewer.
- **Effect > Apply Last Effect** and **Remove All** work on the selection.
- **Expression Controls**: the nine controls that drive expressions, Stereo 3D Controls among them.

## Plug-ins

**Effect > Load Plug-in...** loads WebAssembly effect plug-ins and OpenFX plug-ins (`.ofx.bundle`); put them in the Plug-ins folder to load them at every start. OpenFX effects that draw handles show them in the viewer. **Window > Extensions > Check Plug-ins** renders each OpenFX plug-in in its own process and reports what works. OpenFX plug-ins work on the desktop only. Details: `docs/PLUGINS.md`.

## Procedural recipes

A recipe is a small graph of effects on a layer that works like one effect.

| Where | What it does |
| --- | --- |
| Layer > New > Procedural Layer | A layer whose picture a recipe makes |
| Effect > Effects to Recipe | Moves the selected layer's effects into one recipe |
| Window > Show Recipe Editor | The node view, a live preview and the recipe library |
| Effects & Presets, Recipes | Library recipes with thumbnails; double-click applies |
| Effects & Presets, Procedural | Single effects that draw pictures |
| Layer > Replace Source with Procedural | Puts a recipe in front of a layer's effects |

Details: `docs/RECIPES.md`.

## 3D layers, cameras and lights

- Turn on a layer's **3D** switch, add a **Camera** and **Lights** (parallel, spot, point, ambient, environment).
- **Layer > Material** sets shadows, light transmission, ambient, diffuse, specular, metal, reflections, transparency and index of refraction. **Import MaterialX...** gives a model, primitive or extruded layer a MaterialX material.
- **Composition Settings > 3D Renderer**: Classic or Advanced. Advanced intersects layers per pixel, draws models and extrudes text and shapes (**Layer > Geometry Options**: bevel style and depth, extrusion depth, bevel and side colours).
- Reflective surfaces show the environment (**Layer > Environment Layer** or an Environment light) and other 3D layers with Appears in Reflections on.
- Import **glTF, GLB or OBJ** models; **Layer > New > 3D Primitive** adds cube, sphere, plane, torus, cone or cylinder.
- **View > Switch 3D View**, **Look at Selected Layers** and the 1, 2 and 4-view layouts. **Layer > Camera** has depth of field links, Create Orbit Null and Create Stereo 3D Rig. **Composition > VR** creates 360 environments and extracts cubemaps.

More: `docs/THREE_D.md`.

## Related

[[Manual-Compositions-and-Layers]] · [[Plug-ins-Recipes-and-Python]] · [[Manual-Preview-Render-and-Colour]]
