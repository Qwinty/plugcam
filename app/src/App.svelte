<script lang="ts">
  import { onMount } from "svelte";
  import { Pause } from "@lucide/svelte";
  import * as api from "./lib/api";
  import type { Snapshot, UpdateView } from "./lib/api";
  import { setLanguage, setOs, t } from "./lib/i18n";
  import { MIN_STEP_MS, SILENT_METER, stepMeter, type MeterState } from "./lib/mic-meter";
  import { gainDb, LOUD_GAIN_DB, micAppName, micLive, statusInfo, wifiLagMs, type MicMeter } from "./lib/status";
  import Controls from "./lib/Controls.svelte";
  import Preview from "./lib/Preview.svelte";
  import Settings from "./lib/Settings.svelte";
  import Phones from "./lib/Phones.svelte";
  import Onboarding from "./lib/Onboarding.svelte";
  import UpdateDialog from "./lib/UpdateDialog.svelte";
  import { releasesSince, type Release } from "./lib/releaseNotes";

  let snap = $state<Snapshot | null>(null);
  let screen = $state<"main" | "settings" | "phones" | "wizard">("main");
  let update = $state<UpdateView>({ phase: "idle", version: null, notes: null, progress: null, error: null, portable: false, manual: false });
  let highSpeedFocus = $state(false);
  let dialog = $state<{ mode: "update" } | { mode: "whatsNew"; releases: Release[] } | null>(null);

  function apply(s: Snapshot) {
    setLanguage(s.language);
    setOs(s.os);
    document.documentElement.classList.toggle("mica", s.mica);
    if (!snap) firstSnapshot(s);
    snap = s;
  }

  function firstSnapshot(s: Snapshot) {
    if (!s.settings.onboardingDone) screen = "wizard";
    const seen = s.settings.lastSeenVersion;
    if (seen === __APP_VERSION__) return;
    // A fresh install has nothing to compare with; an update shows what changed since.
    if (seen) {
      const releases = releasesSince(seen, __APP_VERSION__, s.language);
      if (releases.length) dialog = { mode: "whatsNew", releases };
    }
    api.updateSettings({ lastSeenVersion: __APP_VERSION__ });
  }

  function showWhatsNew() {
    if (!snap) return;
    const releases = releasesSince("0.0.0", __APP_VERSION__, snap.language).slice(0, 5);
    dialog = { mode: "whatsNew", releases };
  }

  onMount(() => {
    const unlisten = [api.onState(apply), api.onUpdate((u) => (update = u))];
    api.getState().then(apply);
    api.updateState().then((u) => (update = u));
    return () => {
      for (const u of unlisten) u.then((f) => f());
    };
  });

  // The setup guide is the only screen that looks at the USB bus; it lives here, not in the guide, so a
  // language change that remounts it does not restart the look.
  const wizardOpen = $derived(screen === "wizard");
  $effect(() => {
    api.setWizardOpen(wizardOpen);
  });

  // The voice level is drawn only while the phone microphone is on: no subscription and no frame loop otherwise.
  const micOn = $derived(!!snap && snap.mic.supported && snap.micOn);
  let meter = $state<MicMeter>({ level: 0, peak: 0, hot: false });
  // A gain this high keeps the limiter busy, so the meter reads as loud even between peaks.
  const shownMeter = $derived({ ...meter, hot: meter.hot || (!!snap && gainDb(snap.settings.micGain) > LOUD_GAIN_DB) });
  const lag = $derived.by(() => {
    const ms = snap ? wifiLagMs(snap) : null;
    return ms == null ? null : t("live.lag", { ms });
  });

  // The frame loop runs only while something on the meter moves: it stops once the voice is silent and the
  // peak, the limiter flash and the level have all settled, and the next sound that arrives starts it again.
  $effect(() => {
    if (!micOn) return;
    let latest = { rms: 0, hot: false };
    let hotUntil = 0;
    let state: MeterState = SILENT_METER;
    let shown: MicMeter = { level: 0, peak: 0, hot: false };
    let last = 0;
    let frame = 0;
    const draw = (now: number) => {
      if (now - last < MIN_STEP_MS) {
        frame = requestAnimationFrame(draw);
        return;
      }
      const step = stepMeter(state, latest.rms, hotUntil, now, now - last);
      last = now;
      state = step;
      if (step.level !== shown.level || step.peak !== shown.peak || step.hot !== shown.hot) {
        shown = { level: step.level, peak: step.peak, hot: step.hot };
        meter = shown;
      }
      frame = step.idle ? 0 : requestAnimationFrame(draw);
    };
    const unsubscribe = api.subscribeMicLevel((l) => {
      latest = l;
      if (l.hot) hotUntil = performance.now() + 350;
      if (!frame && (l.rms > 0 || l.hot)) {
        last = performance.now();
        frame = requestAnimationFrame(draw);
      }
    });
    return () => {
      unsubscribe();
      cancelAnimationFrame(frame);
      meter = { level: 0, peak: 0, hot: false };
    };
  });

  /** What the line under the stage tells apps to pick. */
  function appsLine(s: Snapshot): string {
    if (!micLive(s)) return t("preview.inApps");
    return t(s.cameraOn ? "preview.inApps.both" : "preview.inApps.mic", { name: micAppName(s) });
  }

  // With the camera off the stage repeats what to do next, so the empty space is useful.
  function emptyStage(s: Snapshot) {
    if (s.device?.state === "device" && !s.device.oldAndroid && !s.problem) {
      return { title: t("preview.off"), hint: t("preview.off.hint") };
    }
    const info = statusInfo(s);
    return { title: info.title, hint: info.hint };
  }

  /** The phone's picture size as the camera shows it: turned with the rotation. */
  function shownPicture(s: Snapshot): [number, number] | null {
    if (s.status?.kind !== "streaming") return null;
    const { width, height } = s.status;
    return s.settings.rotation === 90 || s.settings.rotation === 270 ? [height, width] : [width, height];
  }

  function waitingStage(s: Snapshot) {
    const kind = s.status?.kind;
    const ok = s.device?.state === "device" && !s.device.oldAndroid;
    if (ok && kind !== "error" && kind !== "noPicture" && kind !== "reconnecting") {
      return { title: t("preview.waiting"), hint: "" };
    }
    const info = statusInfo(s);
    return { title: info.title, hint: info.hint };
  }
</script>

{#if snap}
  {#key snap.language}
    {#if screen === "wizard"}
      <Onboarding {snap} ondone={() => (screen = "main")} />
    {:else}
      <main class="layout">
        <div class="video" style:--frame-aspect="{snap.settings.vcamWidth} / {snap.settings.vcamHeight}"
          style:--frame-ratio={snap.settings.vcamWidth / snap.settings.vcamHeight}>
          <Preview
            cameraOn={snap.cameraOn}
            streaming={snap.cameraOn && snap.status?.kind === "streaming"}
            paused={snap.cameraOn && snap.videoPaused}
            previewGeneration={snap.previewGeneration}
            live={snap.fps > 0 ? t("live.fps", { fps: Math.round(snap.fps) }) : t("live")}
            {lag}
            empty={emptyStage(snap)}
            waiting={waitingStage(snap)}
            crop={snap.settings.crop}
            cropAspect={snap.settings.cropAspect}
            rotation={snap.settings.rotation}
            mirror={snap.settings.mirror}
            frame={[snap.settings.vcamWidth, snap.settings.vcamHeight]}
            picture={shownPicture(snap)}
            mic={micLive(snap) ? { name: micAppName(snap), meter: shownMeter } : null} />
          <div class="stage-bar">
            <p class="apps">{appsLine(snap)}</p>
            {#if snap.cameraOn && !snap.videoPaused}
              <button
                class="icon-btn outlined pause-btn"
                title={t("video.pause")}
                aria-label={t("video.pause")}
                onclick={() => api.setVideoPaused(true).catch((e) => console.error("pausing the video:", e))}>
                <Pause size={16} aria-hidden="true" />
              </button>
            {/if}
          </div>
        </div>
        <aside>
          {#if screen === "settings"}
            <Settings
              {snap}
              {update}
              {meter}
              focusHighSpeed={highSpeedFocus}
              onback={() => (screen = "main")}
              onwizard={() => (screen = "wizard")}
              onupdate={() => (dialog = { mode: "update" })}
              onwhatsnew={showWhatsNew} />
          {:else if screen === "phones"}
            <Phones {snap} onback={() => (screen = "main")} />
          {:else}
            <Controls
              {snap}
              {update}
              meter={shownMeter}
              onsettings={() => {
                highSpeedFocus = false;
                screen = "settings";
              }}
              onhighspeed={() => {
                highSpeedFocus = true;
                screen = "settings";
              }}
              onphones={() => (screen = "phones")}
              onupdate={() => (dialog = { mode: "update" })} />
          {/if}
        </aside>
      </main>
    {/if}
    {#if dialog}
      <UpdateDialog
        mode={dialog.mode}
        {update}
        releases={dialog.mode === "whatsNew" ? dialog.releases : []}
        language={snap.language}
        onclose={() => (dialog = null)} />
    {/if}
  {/key}
{/if}

<style>
  .layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 320px;
    height: 100vh;
  }
  .video {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-height: 0;
    padding: 12px 0 12px 12px;
  }
  .video > :global(.stage) {
    flex: 1;
  }
  .stage-bar {
    display: grid;
    grid-template-columns: 32px minmax(0, 1fr) 32px;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }
  .apps {
    grid-column: 2;
    min-width: 0;
    margin: 0;
    font-size: 12px;
    color: var(--text-2);
    text-align: center;
    text-wrap: balance;
  }
  .pause-btn {
    grid-column: 3;
  }
  aside {
    overflow-y: auto;
    /* The bounce at either end stays in the sidebar and never reaches the video. */
    overscroll-behavior-y: contain;
    padding: 16px 16px 16px 20px;
    scrollbar-gutter: stable;
  }
  /* Narrow window: video on top, controls below. */
  @media (max-width: 719px) {
    .layout {
      grid-template-columns: 1fr;
      height: auto;
    }
    .video {
      padding: 12px 12px 0;
    }
    /* The stage has the shape of the camera frame, so a 9:16 one is not squeezed into 16:9. */
    .video > :global(.stage) {
      flex: none;
      aspect-ratio: var(--frame-aspect, 16 / 9);
      height: auto;
      /* At most 70vh tall: the width is what that height allows at this shape. */
      width: min(100%, calc(70vh * var(--frame-ratio, 1.7778)));
      margin-inline: auto;
    }
    aside {
      overflow: visible;
      padding: 16px 12px;
    }
  }
</style>
