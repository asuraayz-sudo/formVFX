import type { Ctx } from '../app/ctx';
import type { PopupEntry } from '../ui/popup';
import { EASING_PRESETS } from './graph-side';

export function keyframeMenu(ctx: Ctx, ensure: () => Promise<void>): PopupEntry[] {
  const k = (label: string, cmd: string, params: Record<string, unknown> = {}): PopupEntry => ({ label, run: () => void ensure().then(() => ctx.invoke(cmd, Object.keys(params).length ? params : null)) });
  return [
    k('Linear', 'keys.interpolation', { interpolation: 'linear' }),
    k('Bezier', 'keys.interpolation', { interpolation: 'bezier' }),
    k('Auto Bezier', 'keys.interpolation', { interpolation: 'autoBezier' }),
    { label: 'More Interpolation', children: [
      k('Continuous Bezier', 'keys.interpolation', { interpolation: 'continuousBezier' }),
      k('Catmull-Rom', 'keys.interpolation', { interpolation: 'catmullRom' }),
      k('Cubic Spline', 'keys.interpolation', { interpolation: 'cubic' }),
      k('Horizontal', 'keys.interpolation', { interpolation: 'horizontal' }),
      k('Broken Tangents', 'keys.interpolation', { interpolation: 'broken' }),
    ] },
    { label: 'Easing Presets', children: [
      ...EASING_PRESETS.map(([id, name]): PopupEntry => ({ label: name, children: [
        k('In', 'keys.easingPreset', { preset: id, direction: 'in' }),
        k('Out', 'keys.easingPreset', { preset: id, direction: 'out' }),
        k('In and Out', 'keys.easingPreset', { preset: id, direction: 'inOut' }),
      ] })),
      '-',
      k('No Preset', 'keys.easingPreset', { preset: 'none' }),
    ] },
    k('Toggle Hold Keyframe', 'keys.toggleHold'),
    '-',
    k('Easy Ease', 'keys.easyEase'),
    k('Easy Ease In', 'keys.easyEaseIn'),
    k('Easy Ease Out', 'keys.easyEaseOut'),
    '-',
    k('Keyframe Interpolation...', 'keys.interpolation'),
    k('Keyframe Velocity...', 'keys.velocity'),
    k('Rove Across Time', 'keys.interpolation', { roving: true }),
    '-',
    k('Copy', 'keys.copy'),
    k('Select Equal Keyframes', 'keys.selectEqual'),
    k('Select Previous Keyframes', 'keys.selectPrevious'),
    k('Select Following Keyframes', 'keys.selectFollowing'),
    k('Time-Reverse Keyframes', 'keys.timeReverse'),
    '-',
    k('Delete', 'keys.delete'),
  ];
}
