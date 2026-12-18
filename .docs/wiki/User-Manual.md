# User Manual

This is the FormVFX user manual for v0.82.1: how to build compositions, animate, add effects, track, render and work with agents, area by area, with menu paths written as Menu > Item and labels exactly as the app shows them. It follows the manual in the repository, `docs/MANUAL.md`, which also opens inside FormVFX from Help > formvfx Manual. Every menu item is also a command: Cmd or Ctrl+K searches all of them and every effect, and agents run the same commands.

## The window at a glance

| Part | What it does |
| --- | --- |
| Title bar | The menus (File, Edit, Composition, Layer, Effect, Animation, View, Window, Extensions, Help), the project's name, the workspace menu, undo and redo, command search, the **Agent** button and Settings. On Linux and Windows it is the window's only title bar, with minimise, maximise and close; on macOS the menus are in the system menu bar |
| Toolbar | Selection, hand, zoom, orbit, pan behind, the shape tools (rectangle, rounded rectangle, ellipse, polygon, star), pen, type, brush, clone stamp, eraser, Roto Paint, the puppet tools, and the Snapping checkbox |
| Panels | Project, Composition (the viewer), Timeline, Effect Controls, Effects & Presets, Info, Preview, Align, Character, Paragraph, Tracker, Render Queue, Template Controls, Flowchart, History, Audio, Footage, Media Browser, Brushes, Paint, Selection-Aware-Fill, Color Scopes, Markers, Metadata, Motion Sketch, Smoother, Wiggler, Progress, Learn, Chat, Terminal, Agents, Live Link, Generate with Comfy, Assistant |
| Workspaces | Default, Animation, Effects, Text, Motion Tracking, Agent and Minimal (Window > Workspace or the title bar); Save Changes to this Workspace and Save as New Workspace |
| Terminal dock | Shells, Chat and agent tabs under or beside the panels (Cmd or Ctrl+J) |

Window > Panels opens any panel. Drag a tab onto another group to dock it there, or use Undock Panel from the tab's menu. The backtick key maximises the focused panel and restores it.

## The manual pages

| Page | What it covers |
| --- | --- |
| [[Manual-Projects-and-Footage]] | Projects, importing, footage settings, proxies, dependencies, the Media Browser and Footage panel |
| [[Manual-Compositions-and-Layers]] | Compositions, layer types, switches, snapping, time, layer styles, markers, the Flowchart |
| [[Manual-Animation]] | Keyframes, the Graph Editor and Keyframe Inspector, modifiers, Multi-Edit, assistants, behaviours, rigging, presets |
| [[Manual-Text-Shapes-and-Masks]] | Text and text animators, shape layers, strokes and gradients, pick whips, masks |
| [[Manual-Effects-and-3D]] | Effects and plug-ins, procedural recipes, 3D layers, lights, materials, models |
| [[Manual-Roto-Paint-and-Tracking]] | Roto Paint, Object Matte, paint, Selection-Aware-Fill, puppet pins, every tracker |
| [[Manual-Expressions-and-Scripting]] | Expressions, scripts and ScriptUI, the Python package, extensions |
| [[Manual-Preview-Render-and-Colour]] | RAM preview, the cache, the Render Queue, every output format, templates, colour management, Live Link |
| [[Manual-Agents-Assistant-and-Comfy]] | The terminal dock, Chat, the Assistant panel and providers, outside agents and permission, the command line, Generate with Comfy |
| [[Manual-Settings-and-Shortcuts]] | Settings, languages, themes, the playhead keys and the shortcut editor |
| [[Manual-Android-and-Touch]] | FormVFX for Android, touch-sized controls, Termux, sharing renders |

## Common tasks

**Make a title.** Composition > New Composition, then the type tool, click in the viewer and type. Effects & Presets > Animation Presets has 169 text presets; double-click one.

**Animate something.** Select a layer, press P (position), click the stopwatch, move the time indicator, move the layer. Space plays a RAM preview.

**Key out a green screen.** Drop the footage in a composition, Effect > Keying, then refine in Effect Controls. See [[Manual-Effects-and-3D]].

**Track and stick.** Animation > Track Motion, analyse in the Tracker panel, apply to a null or a layer. See [[Manual-Roto-Paint-and-Tracking]].

**Render a movie.** Composition > Add to Render Queue, pick the output module (H.264, ProRes and the rest), Render. See [[Manual-Preview-Render-and-Colour]].

**Let an agent do it.** Open the Agent button > Claude Code and ask in plain words. Its changes are ordinary undo steps. See [[Manual-Agents-Assistant-and-Comfy]].

## Learning in the app

Help > In-App Tutorials opens the Learn panel, whose tutorials advance as you do each step; Help > Open Demo Project opens a ready composition. [[Parity]] says what FormVFX does not do yet.
