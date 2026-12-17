# Manual: Android and Touch

FormVFX on Android tablets, Samsung DeX, Chromebooks and phones. Part of the [[User-Manual]]; the technical side is on [[Android]].

## Installing

Download `formvfx-<version>-android-arm64.apk` from the release and open it. It needs Android 14 or newer on a 64-bit Arm device, and a recent Android System WebView (an older one shows a message asking to update it). Use v0.82.1 or later: it is the first build that carries FFmpeg, so movies and audio work.

## What you get

The same window and the same engine as on a computer, with FormVFX's compositing engine running on the device: on the GPU through Vulkan or OpenGL ES where the device offers them, otherwise on the processor. A wide window with a mouse or touchpad gets the desktop layout; tablets and phones get touch-sized controls. The full menu row shows on every size. Resizing on DeX or ChromeOS, rotating or plugging in a keyboard updates the layout without a reload.

## Files

- Open a project shared from another app and it opens in FormVFX.
- File > Open and Import use Android's document picker.
- Renders are kept in the app's own Renders folder. Tap a finished render's name in the Render Queue to share it through Android's share sheet (to Files, Drive, a chat or another app). There is no separate save-to-folder dialog in v0.82.1.

## Agents and the Assistant

The **Agent** button lists Claude Code, Codex, OpenCode and Grok Build when Termux has them, and starts them in Termux. Otherwise it shows the setup steps: install Termux, allow "Run commands in Termux environment", and set `allow-external-apps=true` in `~/.termux/termux.properties`. The Assistant panel works with any provider from Settings > Providers, including an Ollama server on another computer.

## What stays on the desktop

- Cursor, Antigravity, terminal tabs and the MCP server for outside agents.
- OpenFX plug-ins.

## Related

[[Android]] · [[Manual-Agents-Assistant-and-Comfy]] · [[Manual-Preview-Render-and-Colour]]
