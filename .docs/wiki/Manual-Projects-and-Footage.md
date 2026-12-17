# Manual: Projects and Footage

Starting a project and bringing material into it. Part of the [[User-Manual]].

## Projects

- File > New > New Project, Open Project, Save, Save As, Increment and Save, Revert.
- Projects are `.fvxproj` files. File > Save As > Save a Copy As XML writes a readable `.fvxprojx` twin.
- Projects from earlier formvfx releases (`.ecproj`, `.ecprojx`) open as imports. `.aep` projects and `.mogrt` templates open too.
- Auto-save runs in the background.
- File > Project Settings sets the colour depth and working space ([[Manual-Preview-Render-and-Colour]]).

## Importing

File > Import > File, Multiple Files, Placeholder, Solid, Lottie, Timeline (XML, FCPXML, OTIO, EDL), Vanishing Point, Motion Graphics Template and Data.

| Footage | Notes |
| --- | --- |
| Video and audio | Through FFmpeg. An installed FFmpeg is used; the desktop app downloads its own on first run when none is found; the Android app carries it |
| Stills and numbered image sequences | Sequences are grouped automatically |
| OpenEXR | Any layer, and passes for the 3D Channel effects |
| PSD | Merged, one layer, or a composition with groups as precomps |
| PDF and .ai pages, SVG, Lottie | Vector footage or shape layers |
| glTF, GLB, OBJ | 3D models ([[Manual-Effects-and-3D]]) |

Drag footage from the Project panel into the Timeline or the viewer, or use File > Add Footage to Comp.

## Footage settings

- **Interpret Footage** sets frame rate, alpha, loops, pixel aspect and the colour profile.
- **Proxies**: File > Set Proxy, Use Proxy and Create Proxy, for footage and compositions.
- **File > Dependencies**: Collect Files, Consolidate Footage, Remove Unused Footage and Reduce Project. The Find Missing command (Cmd or Ctrl+K) lists missing footage, effects and fonts.

## The Media Browser and the Footage panel

The Media Browser shows folders, with numbered stills grouped as sequences. The Footage panel trims a clip and edits it into the active composition with Overlay or Ripple Insert.

## Where things are kept

Your settings, renders and caches live in `~/Formvfx` (or `FORMVFX_DATA_DIR`); on Android in the app's private storage.

## Related

[[Manual-Compositions-and-Layers]] · [[Manual-Preview-Render-and-Colour]]
