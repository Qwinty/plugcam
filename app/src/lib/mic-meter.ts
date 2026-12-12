// The voice level meter's smoothing, as pure steps so the frame loop in App.svelte can stop when it is silent.
// The constants are the old per-frame ones at 60 Hz; `stepMeter` rescales them by elapsed time, so any refresh
// rate and the 30 Hz update cap draw the same curve.

const FRAME_MS = 1000 / 60;
const RISE_PER_FRAME = 0.5;
const FALL_PER_FRAME = 0.12;
const PEAK_HOLD_MS = 700;
const PEAK_FALL_PER_SECOND = 0.9;
/** Below this the backend's silence (rms 0) snaps the level to 0: the decay alone would need thousands of frames. */
const SNAP_BELOW = 0.002;
/** A long pause (hidden window, a stopped loop) must not become one giant step. */
export const MAX_STEP_MS = 100;
/** The meter updates about 30 times a second, as often as the backend sends it. */
export const MIN_STEP_MS = 30;

export interface MeterState {
  level: number;
  peak: number;
  /** When the peak was last raised, in the clock of `now`. */
  peakAt: number;
}

export interface MeterStep extends MeterState {
  hot: boolean;
  /** Nothing moves any more: the loop can stop until the next sound. */
  idle: boolean;
}

export const SILENT_METER: MeterState = { level: 0, peak: 0, peakAt: 0 };

/** One update, `dt` ms after the last: quick up, slow down, like a level meter; the peak holds a moment before it falls. */
export function stepMeter(prev: MeterState, rms: number, hotUntil: number, now: number, dt: number): MeterStep {
  const ms = Math.min(dt, MAX_STEP_MS);
  const perFrame = rms > prev.level ? RISE_PER_FRAME : FALL_PER_FRAME;
  let level = prev.level + (rms - prev.level) * (1 - Math.pow(1 - perFrame, ms / FRAME_MS));
  if (rms === 0 && level < SNAP_BELOW) level = 0;
  let { peak, peakAt } = prev;
  if (level >= peak) {
    peak = level;
    peakAt = now;
  } else if (now - peakAt > PEAK_HOLD_MS) {
    // Only the time past the hold counts: the step that crosses the boundary is partly still holding.
    const falling = Math.min(ms, now - peakAt - PEAK_HOLD_MS);
    peak = Math.max(level, peak - PEAK_FALL_PER_SECOND * (falling / 1000));
  }
  const hot = now < hotUntil;
  return { level, peak, peakAt, hot, idle: level === 0 && peak === 0 && !hot };
}
