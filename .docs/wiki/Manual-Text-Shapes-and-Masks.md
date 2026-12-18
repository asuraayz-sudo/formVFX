# Manual: Text, Shapes and Masks

Type, vector shapes and masks. Part of the [[User-Manual]].

## Text

- The type tool (or Layer > New > Text) makes point text; drag with the type tool for paragraph text.
- The **Character** and **Paragraph** panels set font, size, tracking, leading, colour, stroke, OpenType features, variable font axes and alignment, by character range. Vertical text is covered in `docs/TYPE_AND_STROKES.md`.
- **Animation > Animate Text** adds animators (position, scale, rotation, opacity, colours, tracking, blur, character offset and value, line spacing, variable axes, and Front, Bevel and Side Color for extruded text). **Add Text Selector** adds range, wiggly and expression selectors.
- Text follows a mask path from Path Options; **Enable Per-character 3D** gives each character its own 3D transform.
- Effects & Presets > Animation Presets has the 169 text presets.

## Shape layers

Draw with the rectangle, rounded rectangle, ellipse, polygon, star or pen tool. Shape layers hold groups of paths, fills and strokes; **Add** in the Timeline inserts Merge Paths, Offset Paths, Pucker & Bloat, Repeater, Round Corners, Trim Paths, Twist, Wiggle Paths, Wiggle Transform and Zig Zag.

- **Strokes** can be dashed, tapered and wavy. Each stroke's Taper group sets Start and End Length, Width and Ease, and a **Width Profile** written as position:width pairs, for example `0:20, 50:100, 100:20`. Width Offset slides it; Profile Repeat chooses Clamp, Repeat or Mirror.
- **Gradient Fills and Strokes**: Gradient Offset, Repetitions, Wrap Mode (Constant, Repeat, Mirror), Invert, Bands and Band Interpolation.
- **Edit Gradient...** on a gradient's Colors row opens the Gradient Editor: click below the bar to add a stop, drag one off to remove it, set Color, Opacity and Location, Reverse, Preview.
- **Paste SVG** to get shape layers. **Layer > Create** makes shapes or masks from text and shapes from a vector layer. **Layer > Auto-trace** traces a layer's alpha into masks.

## Pick whips

Drag the spiral next to a layer's Parent menu onto another layer to parent it, or the spiral at the end of a property's row onto another property to link them with an expression. Esc cancels.

## Masks

A shape tool with a non-shape layer selected draws a mask. **Layer > Mask** has new masks, modes, inversion and locking. Masks take variable feather points, expansion and their own motion blur. **Window > Create Nulls from Paths** links path points and nulls.

## Related

[[Manual-Animation]] · [[Manual-Roto-Paint-and-Tracking]] · [[Manual-Effects-and-3D]]
