# Manual: Roto, Paint and Tracking

Cutting things out, painting on layers, bending them with pins, and following motion. Part of the [[User-Manual]].

## Roto Paint

1. Open the layer (Layer > Open Layer).
2. Pick the **Roto Paint** tool and stroke over the foreground.
3. Propagation carries the matte through the layer: **Classic** (colour and edges), **MobileSAM**, or **SAM 2.1**, which remembers earlier frames.

**Object Matte** selects an object with one click. The matte's edge is refined at render time, so changing the settings needs no new analysis.

## Paint

The **brush**, **clone stamp** and **eraser** paint on a layer; strokes keep their durations and blend modes. The Brushes and Paint panels set them. The **Selection-Aware-Fill** panel fills a masked area from the surrounding frames.

## Puppet

The puppet tools place **position**, **starch**, **overlap**, **bend** and **advanced** pins on a layer; drag pins to bend it, and record pins live.

## Tracking

Animation menu:

| Command | What it does |
| --- | --- |
| Track Motion | Tracks points and applies them to a target layer |
| Stabilize Motion | Steadies a layer |
| Track Mask | Moves a mask with the footage |
| Track this Property | Tracks into one property |
| Wrap Stabilization | Smooths shake; smoothness, method and framing change without a new analysis |
| Track Camera | The 3D Camera Tracker: creates cameras, nulls, solids, text and a shadow catcher on its points |

The **Tracker** panel shows the analysis and applies tracks. Planar tracking and face tracking (outlines, features and measurements) are also there. Analyses run in the background, listed in the **Progress** panel, and land as one undo step. Scene Edit Detection finds cuts in a clip.

## Related

[[Manual-Text-Shapes-and-Masks]] · [[Manual-Effects-and-3D]]
