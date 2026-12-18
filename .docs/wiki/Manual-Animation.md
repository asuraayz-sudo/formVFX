# Manual: Animation

Keyframes, curves, modifiers and the tools that animate many layers at once. Part of the [[User-Manual]].

## Keyframes

1. Select a layer and press **P** (position), **S** (scale), **R** (rotation), **T** (opacity) or **A** (anchor point).
2. Click the property's stopwatch to start keyframes.
3. Move the time indicator and change the value to add another key.

Keyframes take linear, Bezier, hold and roving interpolation, with speed and influence eases (Animation > Keyframe Interpolation and Keyframe Velocity). Separate Dimensions splits position into X, Y and Z. In the viewer, a selected layer's motion path shows a handle on each side of every keyframe; drag one to bend the path, Alt-drag to move one side alone.

## Moving the playhead

With the Timeline or the viewer focused: Left and Right move one frame, Shift with them 10 frames (Settings > Composition > Timeline > Shift + Arrow Jump), Home and End go to the start and end of the work area, Page Up and Page Down go to the previous and next keyframe of the selected layers (of every layer when none is selected).

## The Graph Editor

In the Timeline, the Graph Editor edits value and speed curves.

- Drag on empty space to box-select keyframes; Shift, Ctrl or Cmd adds.
- Right-click a keyframe for its interpolation, Easing Presets, Easy Ease, Copy, selection commands and Delete; right-click anywhere for Select All Keyframes and Add Modifier.
- The **Keyframe Inspector** (the button at the end of the Graph Editor's bar) sets the selected keyframe's Time and Value and its interpolation: Hold, Linear, Bezier, Auto Bezier, Continuous Bezier, Catmull-Rom, Cubic Spline, Horizontal, or an easing preset with In, Out or In and Out, plus Strength, Overshoot (Back), Amplitude and Period (Elastic), Bounces and Bounciness (Bounce).

## Modifiers

Modifiers sit on top of a property's keyframes and change the curve live; nothing is baked, and the graph shows the keyframes' own curve dashed underneath.

| Modifier | What it does |
| --- | --- |
| Noise | Smooth random wobble: amplitude, frequency, detail, roughness, seed |
| Oscillator | Sine, triangle, square or sawtooth wave |
| Envelope | Scales the curve around a reference value |
| Cycles | Loops the keyframes before and after their span: repeat, repeat with offset or mirror |
| Limits | A minimum and a maximum |
| Audio | The loudness of a frequency band, or a pulse on each beat, from the mix or one audio layer; press Analyse when the audio changes |

Each has Influence, a Dimension and an on switch. **Bake Modifiers** turns the result into keyframes.

## Multi-Edit

Select several layers, then drag one layer's bar to offset them in time, or change a property on one to change it on all. The Multi-Edit button at the bottom of the Timeline picks how: **Uniform**, **Relative**, **Linear** (with **Proportional**), **Additive**, **Multiply**, **Periodic**, **Random**, and **Signed** for the last two. While you drag, C moves to the next mode, Ctrl+C to the previous one, and Up and Down change Multiplier, Frequency or Seed. It works in the viewer and when dragging keyframes from several layers too. The whole drag is one undo step.

## Assistants, behaviours and rigs

- **Animation > Keyframe Assistant**: Convert Audio to Keyframes, Easy Ease, Exponential Scale, Sequence Layers, Smart Mask Interpolation, RPF Camera Import, Time-Reverse Keyframes. The Wiggler, Smoother and Motion Sketch panels do what their names say.
- **Animation > Behaviors** stacks Wiggle, Oscillate, Spring, Bounce and three loops on a property without keyframes. **Link Data to Property** drives a property from a CSV or JSON column.
- **Animation > Rigging > Create Two-Bone IK** builds a limb with an FK switch. **Animation > Physics > Bake Physics** simulates 2D bodies and bakes keyframes.
- **Animation > Add Operator**: Wiggle, Sine, Random, Quantise, Smooth, Audio Amplitude or Offset Path on selected properties; Remove Operator takes it off.
- **Animation presets**: Save Animation Preset, Apply Animation Preset (`.fvxpreset` and `.ffx`) and Browse Presets.

## Related

[[Manual-Text-Shapes-and-Masks]] · [[Manual-Expressions-and-Scripting]] · [[Manual-Settings-and-Shortcuts]]
