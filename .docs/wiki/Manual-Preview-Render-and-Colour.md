# Manual: Preview, Render and Colour

Watching your work, rendering it out, and keeping colour right. Part of the [[User-Manual]].

## Preview

- **Space** plays a RAM preview with audio (Composition > Preview > Audio).
- While you work, the work area renders into the preview cache when idle (Composition > Preview > Cache Frames When Idle); a green strip on the time ruler marks cached frames.
- **View > Fast Previews**: Adaptive Resolution, Draft, Fast Draft and Wireframe.
- **View**: Take Snapshot, Show Snapshot, guides, grid, rulers, channels, exposure, region of interest; **Split with New Locked Viewer** keeps one view fixed.
- **Color Scopes**: waveform, parade, vectorscope and histogram.

FormVFX renders on the GPU or the CPU, whichever is faster for each composition; Settings > Performance shows which.

## The Render Queue

1. Composition > **Add to Render Queue**.
2. In the Render Queue panel, set **Render Settings** (quality, resolution, proxies, effects, motion blur, frame blending, fields, time span) and one or more **output modules**.
3. Press **Render**. Renders run in the background; `./formvfx render --wait` does the same from a terminal.

| Output | Formats |
| --- | --- |
| Movies | H.264, HEVC, AV1, ProRes 422 to 4444 XQ, WebM, GIF |
| Image sequences | PNG, JPEG, TIFF, EXR |
| Audio | WAV, AIFF |

Each format has templates, and you can save your own.

## Other exports

- **Composition > Save Frame As**: a still, PSD layers or a layered EXR. **Pre-render** and **Save Current Preview** render to a file.
- **File > Export**: Lottie JSON, editor timelines (XML, FCPXML, OTIO, EDL) and Slices from Guides.
- **File > Watch Folder** renders projects dropped into a folder.
- **Composition > Export as Motion Graphics Template** and the **Template Controls** panel build `.fvxtemplate` and `.mogrt` templates with Primary Properties and Media Replacement.

On Android, renders go to the app's Renders folder, and tapping a finished render's name in the Render Queue shares it ([[Manual-Android-and-Touch]]).

## Colour

**File > Project Settings** sets 8, 16 or 32 bits per channel, the working space (sRGB to ACEScg) with Linearize Working Space and 1.0-gamma blending, and the colour engine (FormVFX's own, or OCIO with ACES 1.3 built in or any `.ocio` config). **View > Use Display Color Management** and **Simulate Output** check the result; Interpret Footage assigns footage profiles; output modules tag HDR (PQ, HLG) renders.

## Live Link

In the Project panel, **Export Live Link Clip** writes a `.fvxlink` for a composition; an editor such as FormCut plays it live without rendering. **Window > Live Link** lists what is served, relinks and errors.

## Related

[[Manual-Effects-and-3D]] · [[Manual-Projects-and-Footage]]
