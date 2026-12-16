// When the first-run guide moves on by itself. A phone that becomes usable while the cable step is on
// screen gets a short pause to show it was found, then the guide goes on to the microphone step or, with
// no such step, finishes. Opening the cable step with a phone already connected, or leaving it before the
// pause ends, never moves the guide.

export const CABLE_STEP = 3;
/** How long the found phone stays on screen before the guide moves on. */
export const ADVANCE_DELAY_MS = 1000;

export type AutoAdvance = {
  /** Whether a phone was usable at the last look; `undefined` before the first one. */
  wasConnected: boolean | undefined;
  /** A pause is running. */
  pending: boolean;
};

export type AdvanceAction = "arm" | "cancel" | null;

export const initialAutoAdvance: AutoAdvance = { wasConnected: undefined, pending: false };

/** Looks at the guide after a change of step or phone: whether to start or drop the pause. */
export function observe(
  state: AutoAdvance,
  now: { connected: boolean; step: number },
): { state: AutoAdvance; action: AdvanceAction } {
  const wasConnected = now.connected;
  const arrived = now.connected && state.wasConnected === false;
  const onCableStep = now.step === CABLE_STEP;
  if (state.pending && (!onCableStep || !now.connected)) {
    return { state: { wasConnected, pending: false }, action: "cancel" };
  }
  if (!state.pending && arrived && onCableStep) {
    return { state: { wasConnected, pending: true }, action: "arm" };
  }
  return { state: { ...state, wasConnected }, action: null };
}

/** What the pause leads to when it ends: the next step, finishing, or (the phone left) nothing. */
export function onPauseEnd(now: { connected: boolean; step: number; offersMic: boolean }): "next" | "finish" | null {
  if (now.step !== CABLE_STEP || !now.connected) return null;
  return now.offersMic ? "next" : "finish";
}
