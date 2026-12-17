# Manual: Expressions and Scripting

Driving properties with code, running scripts, and adding panels. Part of the [[User-Manual]].

## Expressions

- Alt-click a property's stopwatch (or use the property's menu) to write an expression. The pick whip links properties for you.
- Expressions run on FormVFX's own interpreter for the standard expression language, with the standard object model, `sampleImage`, regular expressions and the text style API.
- An error shows on the property and the keyframed value is used instead.

## Scripts and ScriptUI

**File > Scripts** runs `.jsx` scripts against the standard compositor scripting object model and installs ScriptUI panels. **Window > Extensions** installs CEP extension panels.

## Python

FormVFX ships a small Python package, `formvfx`, that drives the open project through the same commands as the menus.

- From an agent: the `run_python` tool.
- From your own Python: add the repository's `python` folder to the path and `import formvfx`; it talks to the running app at `FORMVFX_URL`, or `http://127.0.0.1:8250`.
- With the desktop app: `formvfx-engine --python script.py`.

Details: `docs/PYTHON.md`.

## The command line

With FormVFX running, from a source checkout:

```bash
./formvfx state
./formvfx commands layer.new
./formvfx describe layer.newText
./formvfx exec comp.new '{"name": "Promo", "width": 1920, "height": 1080, "duration": 6}'
./formvfx batch '[{"command": "layer.newText", "params": {"text": "Hello"}}]'
./formvfx frame out.png --time 1.5
./formvfx render --wait
```

Commands that change the project ask once in the window, like any outside agent.

## Extensions

Form extensions add panels and commands. Install them with FormPortal (Extensions > Manage in FormPortal) or run one you are making in form.ext.

- The **Extensions** menu lists each command as `Name: Command`, then Extensions Panel, Reload Extensions and Manage in FormPortal.
- The **Extensions panel** shows each extension's version, source, permissions and state (Ready, Needs Permission, Refused with the reason), plus the HTML panels and effect plug-ins.
- The first time a version opens, FormVFX lists what it asks for and you choose **Allow** or **Not Now**.

## Related

[[Manual-Animation]] · [[Manual-Agents-Assistant-and-Comfy]] · [[Plug-ins-Recipes-and-Python]]
