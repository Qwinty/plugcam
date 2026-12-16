// Coordinates asynchronous preview JPEG decoding against pause and clear transitions so a frame
// already in flight or delayed across Tauri's raw IPC channel can never paint onto the canvas
// after pause or reveal a stale picture on resume.

const PREVIEW_HEADER_BYTES = 12;

export type PreviewPacket = {
  gen: number;
  jpeg: ArrayBuffer;
};

/** Parses a generation-tagged preview packet (`"PGEN"` + u64 LE + JPEG), or passes a raw JPEG
 *  through as generation 0 (used by headless visual fixtures). */
export function decodePreviewPacket(raw: ArrayBuffer): PreviewPacket {
  if (raw.byteLength >= PREVIEW_HEADER_BYTES) {
    const magic = new Uint8Array(raw, 0, 4);
    if (magic[0] === 0x50 && magic[1] === 0x47 && magic[2] === 0x45 && magic[3] === 0x4e) {
      const view = new DataView(raw);
      return { gen: Number(view.getBigUint64(4, true)), jpeg: raw.slice(PREVIEW_HEADER_BYTES) };
    }
  }
  return { gen: 0, jpeg: raw };
}

export type PreviewToken = {
  frameGen: number;
  clearSeq: number;
};

export type PreviewGate = {
  /** Monotonically advances the minimum accepted frame generation. Returns `true` when it moved
   *  forward (caller should clear the canvas); stale or duplicate generations return `false` so a
   *  late `preview-clear` cannot erase a fresh post-resume frame. */
  advanceGen(gen: number): boolean;
  /** Invalidates any decode in flight (on pause, camera off, or unmount) without advancing `minGen`. */
  clear(): void;
  /** Starts decoding a frame if the stage is active, no decode is running, and `frameGen >= minGen`.
   *  Returns a token for `finish`, or `null` to drop the frame before decoding. */
  begin(frameGen: number, active: boolean): PreviewToken | null;
  /** Returns whether the decoded frame for `token` is still current and allowed to draw. */
  finish(token: PreviewToken, active: boolean): boolean;
  /** Releases the in-flight decode slot once decoding completes or fails. */
  end(): void;
};

export function createPreviewGate(): PreviewGate {
  let minGen = 0;
  let clearSeq = 0;
  let drawing = false;

  return {
    advanceGen(gen: number) {
      if (gen <= minGen) return false;
      minGen = gen;
      clearSeq += 1;
      return true;
    },
    clear() {
      clearSeq += 1;
    },
    begin(frameGen: number, active: boolean) {
      if (drawing || !active || frameGen < minGen) return null;
      drawing = true;
      return { frameGen, clearSeq };
    },
    finish(token: PreviewToken, active: boolean) {
      return active && token.frameGen >= minGen && token.clearSeq === clearSeq;
    },
    end() {
      drawing = false;
    },
  };
}
