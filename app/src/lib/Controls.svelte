<script lang="ts">
  // The side panel next to the video: phone and status, the on/off button and all controls.
  import {
    Smartphone,
    Usb,
    Wifi,
    Settings as SettingsIcon,
    Video,
    VideoOff,
    Aperture,
    RotateCcwSquare,
    RotateCwSquare,
    ZoomIn,
    ZoomOut,
    Info,
    CircleAlert,
    X,
    Download,
    ShieldCheck,
    LoaderCircle,
    ChevronDown,
    ChevronRight,
    MicOff,
    CircleCheck,
    ExternalLink,
  } from "@lucide/svelte";
  import * as api from "./api";
  import type { Snapshot, CameraView, UpdateView, OutputAspect, TierOption } from "./api";
  import { cropEdit } from "./cropEdit.svelte";
  import { t } from "./i18n";
  import { holdRepeat } from "./holdRepeat";
  import { micAppName, micNotice, otherReadyPhones, statusInfo, usbChoiceLabels, type MicMeter } from "./status";
  import MicGlyph from "./MicGlyph.svelte";
  import Segmented from "./Segmented.svelte";
  import Select from "./Select.svelte";
  import Toggle from "./Toggle.svelte";
  import ColorControls from "./ColorControls.svelte";
  import CropControls from "./CropControls.svelte";

  let {
    snap,
    update,
    meter,
    onsettings,
    onhighspeed,
    onOpenDiagnostics,
    onphones,
    onupdate,
  }: {
    snap: Snapshot;
    update: UpdateView;
    /** The live voice level; all zero while the phone microphone is off. */
    meter: MicMeter;
    onsettings: () => void;
    /** Opens Settings at the slow-motion switch that unlocks 60 fps. */
    onhighspeed: () => void;
    /** Opens Settings scrolled to Diagnostics. */
    onOpenDiagnostics: () => void;
    onphones: () => void;
    onupdate: () => void;
  } = $props();

  let busy = $state<"starting" | "stopping" | null>(null);
  let adding = $state(false);
  let addFailed = $state(false);

  async function addCamera() {
    adding = true;
    addFailed = false;
    try {
      await api.setCameraRegistered(true);
    } catch {
      addFailed = true;
    } finally {
      adding = false;
    }
  }

  // The Windows 11 camera failed to start: the card offers what can fix it.
  let win11Busy = $state(false);
  const win11 = $derived(snap.win11Camera ?? null);
  const win11Error = $derived(win11?.error ?? null);

  async function win11Action(action: () => Promise<void>) {
    win11Busy = true;
    try {
      await action();
    } catch {
      // A failure shows through `snap.win11Camera.error`.
    } finally {
      win11Busy = false;
    }
  }

  const info = $derived(statusInfo(snap));
  const otherReady = $derived(otherReadyPhones(snap));
  const usbChoices = $derived(usbChoiceLabels(snap.usbChoices));
  const pickedAway = $derived(snap.settings.phone !== null && !snap.device && !snap.problem);
  const pickedBlocked = $derived(
    snap.settings.phone !== null && snap.device !== null && snap.device.state !== "device" && !snap.problem && otherReady.length > 0,
  );
  const s = $derived(snap.settings);
  const streaming = $derived(snap.cameraOn && snap.status?.kind === "streaming");
  const lenses = $derived(snap.cameras.filter((c) => c.facing === s.facing));
  const zteRearPair = $derived(
    s.facing === "back" &&
      (snap.device?.name === "ZTE A2023P" || snap.device?.model.replaceAll("_", " ") === "ZTE A2023P") &&
      lenses.length === 2 &&
      lenses.some((c) => c.id === "0") &&
      lenses.some((c) => c.id === "2"),
  );
  const ready = $derived(snap.device?.state === "device" && !snap.device.oldAndroid && !snap.problem);
  const torchAvailable = $derived(streaming && s.facing === "back");

  // The backend works out every size; here they are only labelled and sent back.
  const TIER_LABELS: Record<TierOption["tier"], string> = { 720: "720p", 1080: "1080p", 1440: "1440p", 2160: "4K" };
  const SHAPE_TITLES = {
    "16:9": "quality.shape.wide",
    "4:3": "quality.shape.standard",
    "1:1": "quality.shape.square",
    "9:16": "quality.shape.portrait",
  } as const satisfies Record<OutputAspect, string>;
  const sizeKey = (w: number, h: number) => `${w}x${h}`;
  const setSize = (size: [number, number]) => api.updateSettings({ vcamWidth: size[0], vcamHeight: size[1] });
  const has60 = $derived(snap.fpsOptions.some((o) => o.value === 60));
  const fps = $derived(s.fps === 60 && has60 ? 60 : 30);
  let formatOpen = $state(false);
  const activeTier = $derived(snap.tiers.find((o) => o.size[0] === s.vcamWidth && o.size[1] === s.vcamHeight));
  const formatSummary = $derived(
    [snap.outputAspect, activeTier ? TIER_LABELS[activeTier.tier] : `${s.vcamWidth}×${s.vcamHeight}`, t("quality.fpsValue", { v: fps })].join(" · "),
  );

  // Quick zoom values the running lens can reach, like the 1x/2x/5x of a camera app.
  const zoomPresets = $derived(
    snap.zoomRange ? [0.5, 1, 2, 5].filter((z) => z >= snap.zoomRange![0] - 0.01 && z <= snap.zoomRange![1] + 0.01) : [1, 2, 5],
  );
  // Steps are ~6% apart, so a preset is reached within ~3%.
  const atZoom = (z: number) => Math.abs(snap.zoom / z - 1) < 0.04;
  // 1.948 is what "2x" gets on the step grid; show it as the 2,0x its button promises.
  const shownZoom = $derived(streaming ? (zoomPresets.find(atZoom) ?? snap.zoom) : 1);
  const zoomFormat = $derived(new Intl.NumberFormat(snap.language, { minimumFractionDigits: 1, maximumFractionDigits: 1 }));
  const presetFormat = $derived(new Intl.NumberFormat(snap.language, { maximumFractionDigits: 1 }));

  function lensLabel(c: CameraView, i: number) {
    const name =
      c.zoomMin !== null && c.zoomMin < 1
        ? t("lens.wide")
        : i === 0
          ? t(c.facing === "front" ? "lens.front" : "lens.main")
          : t("lens.other", { id: c.id });
    return `${name} · ${t("lens.mp", { mp: c.megapixels })}`;
  }

  async function toggleCamera() {
    busy = snap.cameraOn ? "stopping" : "starting";
    try {
      await api.setCamera(!snap.cameraOn);
    } finally {
      busy = null;
    }
  }

  async function retryCamera() {
    busy = "starting";
    try {
      await api.setCamera(true);
    } finally {
      busy = null;
    }
  }

  // Windows has no virtual microphone of its own: the first press without a cable opens its install card.
  let setupOpen = $state(false);
  let cableReady = $state(false);
  let micRetrying = $state(false);
  const needsCable = $derived(snap.os === "windows" && snap.mic.devices.length === 0);
  const showSetup = $derived(setupOpen && needsCable);
  const install = $derived(snap.mic.install);
  const micProblem = $derived(micNotice(snap));
  const hasAlerts = $derived(
    (snap.cameraMissing && (snap.portable || snap.os === "linux")) ||
      !!(win11 && win11Error) ||
      showSetup ||
      cableReady ||
      !!micProblem ||
      !!snap.notice,
  );

  // Reveal newly appeared notices or the VB-CABLE card when the sidebar is scrolled past the sticky top block.
  let alertAnchor = $state<HTMLElement>();
  let prevAlertKey: string | undefined = undefined;
  const alertKey = $derived(
    [
      showSetup ? "setup" : "",
      cableReady ? "cableReady" : "",
      micProblem ? `mic:${snap.mic.status.kind}` : "",
      snap.notice ? `notice:${snap.notice.kind}` : "",
    ]
      .filter(Boolean)
      .join("|"),
  );
  $effect(() => {
    const key = alertKey;
    const prev = prevAlertKey;
    prevAlertKey = key;
    if (prev === undefined || !key || key === prev) return;
    const aside = alertAnchor?.closest("aside");
    if (aside && aside.scrollTop > 0) {
      alertAnchor?.scrollIntoView({ block: "nearest" });
    }
  });

  async function toggleMic() {
    if (snap.micOn) {
      setupOpen = false;
      await api.setMic(false);
    } else if (needsCable) {
      setupOpen = !setupOpen;
    } else {
      await api.setMic(true);
    }
  }

  async function retryMic() {
    micRetrying = true;
    try {
      if (snap.micOn) await api.setMic(false);
      await api.setMic(true);
    } finally {
      micRetrying = false;
    }
  }

  async function installCable() {
    // A failed install shows through `snap.mic.install`.
    const outcome = await api.installVbCable().catch(() => null);
    if (outcome === "installed" || outcome === "notNeeded") {
      setupOpen = false;
      cableReady = outcome === "installed";
      await api.refreshMicDevices();
      await api.setMic(true);
    }
  }

  const rotate = (by: 90 | 270) => api.updateSettings({ rotation: ((s.rotation + by) % 360) as 0 | 90 | 180 | 270 });
</script>

<div class="panel">
  <div class="sticky-top">
    <header>
      <div class="badge"><Smartphone size={20} /></div>
      <button class="phone" title={t("phones.title")} onclick={onphones}>
        <span class="phone-text">
          <span class="name">{snap.device?.name ?? snap.device?.model ?? "Plugcam"}</span>
          <span class="conn">
            {#if snap.device}
              {#if snap.device.wifi}<Wifi size={14} />{:else}<Usb size={14} />{/if}
              {t(snap.device.wifi ? "conn.wifi" : "conn.usb")}
              {#if snap.device.wifi && streaming && snap.bitrate > 0}· {t("set.mbps", { v: Math.round(snap.bitrate / 1e5) / 10 })}{/if}
            {:else}
              {t("phones.title")}
            {/if}
          </span>
        </span>
        <ChevronRight size={16} />
      </button>
      <div class="header-actions">
        {#if update.version}
          <button
            class="icon-btn update-btn"
            data-testid="update"
            title={t("upd.available.short", { v: update.version })}
            aria-label={t("upd.available.short", { v: update.version })}
            onclick={onupdate}>
            <Download size={18} />
            <span class="update-dot" aria-hidden="true"></span>
          </button>
        {/if}
        <button class="icon-btn" data-testid="open-settings" title={t("app.settings")} aria-label={t("app.settings")} onclick={onsettings}>
          <SettingsIcon size={20} />
        </button>
      </div>
    </header>

    <div class="status tone-{info.tone}" role="status">
      <span class="dot"></span>
      <div class="status-text">
        <span class="status-title">{info.title}</span>
        {#if info.hint}<span class="status-hint">{info.hint}</span>{/if}
        {#if pickedAway || pickedBlocked}
          <div class="status-actions">
            {#if otherReady.length === 1}
              {@const other = otherReady[0]}
              {@const otherName = other.name ?? snap.wifiPhones.find((p) => p.serial === other.serial)?.name ?? other.model}
              <button class="wifi-link" onclick={() => api.selectPhone(other.serial)}>
                {t("phones.useOther", { name: otherName })}
              </button>
            {:else if otherReady.length > 1}
              <button class="wifi-link" onclick={onphones}>{t("phones.pickAnother")}</button>
            {/if}
            <button class="wifi-link" onclick={() => api.selectPhone(null)}>{t("phones.switchAuto")}</button>
            {#if otherReady.length === 0}
              <button class="wifi-link" onclick={onphones}><Wifi size={14} />{t("phones.connectWifi")}</button>
            {/if}
          </div>
        {:else if snap.usbChoices.length && !snap.device && !snap.problem}
          <div class="status-actions">
            {#each usbChoices as { device, label } (device.serial)}
              <button class="wifi-link" data-testid="use-device" onclick={() => api.selectPhone(device.serial)}>
                {t("phones.useOther", { name: label })}
              </button>
            {/each}
          </div>
        {:else if !snap.device && !snap.problem}
          <button class="wifi-link" onclick={onphones}><Wifi size={14} />{t("phones.connectWifi")}</button>
        {/if}
      </div>
    </div>

    <div class="power-row">
      <button
        class="btn power"
        class:accent={!snap.cameraOn}
        disabled={busy !== null || (!snap.cameraOn && (!!snap.problem || snap.cameraMissing || !!snap.device?.oldAndroid))}
        onclick={toggleCamera}>
        {#if snap.cameraOn}<VideoOff size={18} />{:else}<Video size={18} />{/if}
        {#if busy === "starting"}{t("camera.starting")}{:else if busy === "stopping"}{t("camera.stopping")}{:else if snap.cameraOn}{t(
            "camera.off",
          )}{:else}{t("camera.on")}{/if}
      </button>
      {#if snap.mic.supported}
        <button
          class="icon-btn outlined mic-btn"
          class:pending={showSetup}
          data-testid="mic-toggle"
          aria-pressed={needsCable && !snap.micOn ? undefined : snap.micOn}
          aria-expanded={needsCable && !snap.micOn ? showSetup : undefined}
          aria-label={t("mic.title")}
          title={t(snap.micOn ? "mic.off" : "mic.on")}
          onclick={toggleMic}>
          {#if snap.micOn}<MicGlyph level={meter.level} hot={meter.hot} />{:else}<MicOff size={20} />{/if}
        </button>
      {/if}
    </div>
  </div>

  {#if hasAlerts}
    <div class="alerts" bind:this={alertAnchor}>
      {#if snap.cameraMissing && (snap.portable || snap.os === "linux")}
        <div class="setup card">
          <div class="setup-text">
            <span class="setup-title">{t("portable.camera.title")}</span>
            <span class="setup-hint">{t(addFailed ? "portable.camera.failed" : "portable.camera.hint")}</span>
          </div>
          <button class="btn" disabled={adding} onclick={addCamera}>
            {#if adding}<LoaderCircle size={18} class="spin" />{:else}<ShieldCheck size={18} />{/if}
            {t("portable.camera.add")}
          </button>
        </div>
      {/if}

      {#if win11 && win11Error}
        {@const stuck = win11.switching || win11Busy}
        <div class="setup card" data-testid="win11-error" role="alert">
          <div class="setup-text">
            {#if win11Error.kind === "privacyDenied"}
              <span class="setup-title">{t("win11.err.privacy.title")}</span>
              <span class="setup-hint">{t("win11.err.privacy.body")}</span>
            {:else if win11Error.kind === "activationFailed"}
              <span class="setup-title">{t("win11.err.activation.title")}</span>
              <span class="setup-hint">{t("win11.err.activation.body")}</span>
              <code class="setup-detail">{win11Error.detail}</code>
            {:else}
              <span class="setup-title">{t("win11.err.switch.title")}</span>
              <span class="setup-hint">{t("win11.err.switch.body")}</span>
              <code class="setup-detail">{win11Error.detail}</code>
            {/if}
          </div>
          <div class="setup-actions">
            {#if win11Error.kind === "privacyDenied"}
              <button class="btn accent" disabled={stuck} onclick={() => win11Action(api.openCameraPrivacySettings)}>
                <ExternalLink size={16} />{t("win11.err.privacy.open")}
              </button>
              <button class="btn" disabled={stuck} onclick={() => win11Action(api.retryWin11Camera)}>{t("win11.err.retry")}</button>
            {:else if win11Error.kind === "activationFailed"}
              <button class="btn accent" disabled={stuck} onclick={() => win11Action(api.retryWin11Camera)}>{t("win11.err.retry")}</button>
              <button class="btn" disabled={stuck} onclick={() => win11Action(() => api.setWin11Camera(false))}>{t("win11.err.classic")}</button>
            {:else}
              <button class="btn accent" disabled={stuck} onclick={() => win11Action(() => api.setWin11Camera(!win11.on))}>
                {t("win11.err.retry")}
              </button>
            {/if}
          </div>
        </div>
      {/if}

      {#if showSetup}
        <div class="mic-setup card" data-testid="mic-install">
          <div class="mic-setup-text">
            <span class="mic-setup-title">{t("mic.title")}</span>
            <span class="mic-setup-hint">
              {#if install.kind === "rebootRequired"}
                {t("mic.reboot")}
              {:else if install.kind === "failed"}
                {t("mic.install.failed", { message: install.message })}
              {:else}
                {t("mic.setup.body")}
              {/if}
            </span>
          </div>
          <div class="mic-setup-actions">
            {#if install.kind !== "rebootRequired"}
              <button class="btn accent" disabled={install.kind === "installing"} onclick={installCable}>
                {#if install.kind === "installing"}
                  <LoaderCircle size={16} class="spin" />{t("mic.installing")}
                {:else}
                  {t(install.kind === "failed" ? "upd.retry" : "mic.install")}
                {/if}
              </button>
            {/if}
            {#if install.kind === "failed"}
              <button class="text-btn" onclick={() => api.openUrl("https://vb-cable.com")}>vb-cable.com <ExternalLink size={14} /></button>
            {/if}
            {#if install.kind !== "installing"}
              <button class="text-btn" onclick={() => (setupOpen = false)}>
                {t(install.kind === "rebootRequired" ? "notice.close" : "mic.notNow")}
              </button>
            {/if}
          </div>
        </div>
      {/if}

      {#if cableReady}
        <div class="mic-notice ok" role="status">
          <CircleCheck size={16} />
          <span>{t("mic.done", { name: micAppName(snap) })}</span>
          <button class="icon-btn small" aria-label={t("notice.close")} title={t("notice.close")} onclick={() => (cableReady = false)}>
            <X size={16} />
          </button>
        </div>
      {/if}

      {#if micProblem}
        <div class="mic-notice pad" class:error={micProblem.tone === "error"} role="alert">
          {#if micProblem.tone === "error"}<CircleAlert size={16} />{:else}<Info size={16} />{/if}
          <div class="notice-body">
            <span>{micProblem.text}</span>
            {#if snap.mic.status.kind === "failed"}
              <div class="notice-actions">
                <button class="btn small" data-testid="notice-retry" disabled={micRetrying} onclick={retryMic}>
                  {t("notice.retry")}
                </button>
                <button class="wifi-link" data-testid="notice-diagnostics" onclick={onOpenDiagnostics}>
                  {t("set.diag")}
                </button>
              </div>
            {/if}
          </div>
        </div>
      {/if}

      {#if snap.notice}
        <div class="notice" class:error={snap.notice.kind === "startFailed" || snap.notice.kind === "encoderFailed"} role="alert">
          {#if snap.notice.kind === "startFailed" || snap.notice.kind === "encoderFailed"}<CircleAlert size={16} />{:else}<Info size={16} />{/if}
          <div class="notice-body">
            <span>
              {#if snap.notice.kind === "lensHidden"}
                {t("notice.lensHidden", { id: snap.notice.id })}
              {:else if snap.notice.kind === "sizeChanged"}
                {t("notice.sizeChanged", { size: `${snap.notice.width}\u00A0×\u00A0${snap.notice.height}` })}
              {:else if snap.notice.kind === "encoderFailed"}
                {t("notice.encoderFailed")}
              {:else}
                {t("notice.startFailed", { message: snap.notice.message })}
              {/if}
            </span>
            {#if snap.notice.kind === "startFailed"}
              <div class="notice-actions">
                <button
                  class="btn small"
                  data-testid="notice-retry"
                  disabled={busy !== null || !!snap.problem || snap.cameraMissing || !!snap.device?.oldAndroid}
                  onclick={retryCamera}>
                  {t("notice.retry")}
                </button>
                <button class="wifi-link" data-testid="notice-diagnostics" onclick={onOpenDiagnostics}>
                  {t("set.diag")}
                </button>
              </div>
            {/if}
          </div>
          <button class="icon-btn small" aria-label={t("notice.close")} title={t("notice.close")} onclick={api.dismissNotice}>
            <X size={16} />
          </button>
        </div>
      {/if}
    </div>
  {/if}

  <section class="section">
    <h2>{t("sec.camera")}</h2>
    <Segmented
      label={t("sec.camera")}
      value={s.facing}
      onchange={(f) => api.updateSettings({ facing: f, cameraId: null })}
      options={[
        { value: "back", label: t("facing.back") },
        { value: "front", label: t("facing.front") },
      ]} />
    {#if zteRearPair}
      <Segmented
        label={t("ctl.lens")}
        value={snap.selectedCamera ?? "0"}
        onchange={(id) => api.updateSettings({ cameraId: id })}
        options={[
          { value: "0", label: t("lens.main") + " 1×" },
          { value: "2", label: t("lens.wide") + " " + presetFormat.format(0.5) + "×" },
        ]} />
    {:else if lenses.length > 1}
      <Select
        label={t("ctl.lens")}
        value={snap.selectedCamera ?? ""}
        onchange={(id) => api.updateSettings({ cameraId: id || null })}
        options={lenses.map((c, i) => ({ value: c.id, label: lensLabel(c, i) }))}>
        {#snippet icon()}<Aperture size={16} />{/snippet}
      </Select>
    {/if}
    {#if snap.hiddenCameras.length > 0}
      <div class="card">
        <div class="row">
          <span class="row-text">
            <span>{t("lens.hidden", { ids: snap.hiddenCameras.join(", ") })}</span>
            <span class="row-hint">{t("lens.hidden.hint")}</span>
          </span>
          <button class="btn small" onclick={api.showHiddenLenses}>{t("lens.hidden.show")}</button>
        </div>
      </div>
    {/if}
  </section>

  <section class="section">
    <h2>{t("sec.phone")}</h2>
    {#if !streaming}<p class="hint">{t("ctl.needsCamera")}</p>{/if}
    <div class="card" class:off={!streaming}>
      <div class="row zoom" class:off={!streaming}>
        <div class="zoom-top">
          <span class="row-text">
            <span>{t("ctl.zoom")}</span>
          </span>
          <div class="tools">
            <button class="icon-btn" disabled={!streaming} title={t("ctl.zoomOut")} aria-label={t("ctl.zoomOut")} use:holdRepeat={() => api.zoom(false)}>
              <ZoomOut size={20} />
            </button>
            <output class="zoom-value" aria-live="polite">{zoomFormat.format(shownZoom)}×</output>
            <button class="icon-btn" disabled={!streaming} title={t("ctl.zoomIn")} aria-label={t("ctl.zoomIn")} use:holdRepeat={() => api.zoom(true)}>
              <ZoomIn size={20} />
            </button>
          </div>
        </div>
        {#if streaming}
          <div class="presets">
            {#each zoomPresets as z (z)}
              <button
                class="preset"
                aria-pressed={atZoom(z)}
                aria-label={t("ctl.zoomTo", { v: `${presetFormat.format(z)}×` })}
                onclick={() => api.setZoom(z)}>{presetFormat.format(z)}×</button>
            {/each}
          </div>
        {/if}
      </div>
      <Toggle
        label={t("ctl.torch")}
        hint={streaming && s.facing !== "back" ? t("ctl.torch.na") : ""}
        checked={snap.torch}
        disabled={!torchAvailable}
        onchange={(v) => api.setTorch(v)} />
    </div>
  </section>

  <section class="section">
    <h2>{t("sec.picture")}</h2>
    {#if !snap.cameraOn}<p class="hint">{t("ctl.needsCamera")}</p>{/if}
    <div class="card" class:off={!snap.cameraOn}>
      <div class="row">
        <span class="row-text">
          <span>{t("ctl.rotation")}</span>
          <span class="row-hint">{s.rotation}°</span>
        </span>
        <div class="tools">
          <button
            class="icon-btn"
            title={t("ctl.rotateLeft")}
            aria-label={t("ctl.rotateLeft")}
            disabled={!snap.cameraOn || cropEdit.active}
            onclick={() => rotate(270)}>
            <RotateCcwSquare size={20} />
          </button>
          <button
            class="icon-btn"
            title={t("ctl.rotateRight")}
            aria-label={t("ctl.rotateRight")}
            disabled={!snap.cameraOn || cropEdit.active}
            onclick={() => rotate(90)}>
            <RotateCwSquare size={20} />
          </button>
        </div>
      </div>
      <Toggle
        label={t("ctl.mirror")}
        checked={s.mirror}
        disabled={!snap.cameraOn || cropEdit.active}
        onchange={(v) => api.updateSettings({ mirror: v })} />
      <CropControls
        value={s.crop}
        aspect={s.cropAspect}
        outputAspect={snap.outputAspect}
        streaming={streaming && !snap.videoPaused}
        disabled={!snap.cameraOn} />
      <ColorControls value={s.color} language={snap.language} disabled={!snap.cameraOn} />
    </div>
  </section>

  <section class="section" aria-label={t("sec.format")}>
    <div class="card format-card">
      <button class="format-head" data-testid="format-toggle" aria-expanded={formatOpen} onclick={() => (formatOpen = !formatOpen)}>
        <span class="row-text">
          <span class="format-title">{t("sec.format")}</span>
          <span class="row-hint">{formatSummary}</span>
        </span>
        <span class="chevron" class:open={formatOpen}><ChevronDown size={18} /></span>
      </button>

      <div class="disclosure" class:open={formatOpen}>
        <div class="disclosure-body" inert={!formatOpen}>
          <div class="format-body">
            <Segmented
              label={t("quality.shape")}
              value={snap.outputAspect}
              onchange={(a: OutputAspect) => {
                const o = snap.aspects.find((x) => x.aspect === a);
                if (o) setSize(o.size);
              }}
              options={snap.aspects.map((o) => ({
                value: o.aspect,
                label: o.aspect,
                title: t(cropEdit.active ? "quality.shapeBusy" : SHAPE_TITLES[o.aspect]),
                disabled: cropEdit.active,
              }))} />
            <Segmented
              label={t("quality.resolution")}
              value={sizeKey(s.vcamWidth, s.vcamHeight)}
              onchange={(v: string) => {
                const o = snap.tiers.find((x) => sizeKey(x.size[0], x.size[1]) === v);
                if (o) setSize(o.size);
              }}
              options={snap.tiers.map((o) => {
                const chosen = o.size[0] === s.vcamWidth && o.size[1] === s.vcamHeight;
                const off = !o.available && !chosen;
                return {
                  value: sizeKey(o.size[0], o.size[1]),
                  label: TIER_LABELS[o.tier],
                  title: off ? t("quality.sizeNa") : undefined,
                  disabled: off,
                };
              })} />
            <Segmented
              label={t("quality.fps")}
              value={fps}
              onchange={(v: number) => api.updateSettings({ fps: v === 60 ? 60 : 30 })}
              options={[30, 60].map((v) => ({
                value: v,
                label: t("quality.fpsValue", { v }),
                title: v === 30 || has60 ? undefined : t(snap.highSpeedOffered ? "quality.fpsHighSpeedOff" : "quality.fpsNa"),
                disabled: v === 60 && !has60,
              }))} />
            <p class="hint">{t("quality.size", { size: `${s.vcamWidth}\u00A0×\u00A0${s.vcamHeight}` })}</p>
            {#if snap.capture?.highSpeed}
              <p class="hint">{t("quality.highSpeed")}</p>
            {:else if snap.upscaled && snap.capture}
              <p class="hint">{t("quality.upscaled", { size: `${snap.capture.size[0]} × ${snap.capture.size[1]}` })}</p>
            {/if}
            {#if snap.highSpeedOffered && !has60}
              <div class="hint-action">
                <p class="hint">{t("quality.fpsHighSpeedOff")}</p>
                <button class="wifi-link" onclick={onhighspeed}>{t("quality.fpsHighSpeedOn")}</button>
              </div>
            {/if}
          </div>
        </div>
      </div>
    </div>
  </section>
</div>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .sticky-top {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  @media (min-width: 720px) {
    .sticky-top {
      position: sticky;
      top: 0;
      z-index: 2;
      background: var(--sticky-bg);
      padding: 16px 4px 12px;
      margin: 0 -4px -4px;
      border-bottom: 1px solid var(--divider);
    }
  }
  .alerts {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .header-actions {
    flex: none;
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .badge {
    flex: none;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 8px;
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .phone {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 4px;
    margin: -4px 0 -4px -6px;
    padding: 4px 6px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease-out);
  }
  .phone:not(:disabled):active {
    background: var(--control-pressed);
  }
  .phone > :global(svg) {
    color: var(--text-2);
  }
  .phone-text {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .status-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0 12px;
    margin-top: 2px;
  }
  .status-actions .wifi-link {
    margin-top: 0;
  }
  .wifi-link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    align-self: flex-start;
    min-height: 24px;
    margin-top: 2px;
    padding: 2px 0;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--accent-text);
    font: inherit;
    font-size: 12px;
    line-height: 1.3;
    text-align: start;
    cursor: pointer;
    transition: scale 160ms var(--ease-out);
  }
  .wifi-link:not(:disabled):active {
    scale: var(--press-scale);
  }
  .name {
    font-size: 16px;
    font-weight: 600;
    line-height: 1.25;
    overflow-wrap: anywhere;
  }
  .conn {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 12px;
    color: var(--text-2);
    white-space: nowrap;
  }

  .status {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }
  .status-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .status-title {
    overflow-wrap: anywhere;
  }
  .status-hint {
    font-size: 12px;
    color: var(--text-2);
    text-wrap: pretty;
  }
  .dot {
    flex: none;
    width: 8px;
    height: 8px;
    margin-top: 6px;
    border-radius: 50%;
    background: var(--text-3);
  }
  .tone-ok .dot {
    background: var(--ok);
  }
  .tone-live .dot {
    background: var(--ok);
    box-shadow: 0 0 0 3px var(--ok-soft);
  }
  .tone-busy .dot {
    background: var(--accent);
  }
  .tone-warn .dot {
    background: var(--warn);
  }
  .tone-error .dot {
    background: var(--error);
  }

  .power-row {
    display: flex;
    gap: 8px;
  }
  .power {
    flex: 1;
    min-width: 0;
    min-height: 40px;
    font-size: 15px;
  }
  .mic-btn {
    width: 40px;
    height: 40px;
  }
  .mic-btn:not([aria-pressed="true"]):not(.pending) {
    color: var(--text-2);
  }
  .mic-btn.pending {
    border: 1.5px solid var(--accent);
    background: var(--control);
    color: var(--accent-text);
  }

  .update-btn {
    position: relative;
    border: 1px solid color-mix(in srgb, var(--accent) 32%, transparent);
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .update-dot {
    position: absolute;
    top: 4px;
    right: 4px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 1.5px var(--sticky-bg);
  }
  .setup {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
  }
  .setup-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .setup-title {
    font-weight: 600;
  }
  .setup-hint {
    font-size: 12px;
    color: var(--text-2);
    text-wrap: pretty;
  }
  .setup-detail {
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 12px;
    color: var(--text-2);
    overflow-wrap: anywhere;
  }
  .setup-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .setup-actions .btn {
    min-height: 32px;
    text-align: center;
    text-wrap: balance;
  }

  .notice {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 8px 4px 8px 12px;
    border-radius: 8px;
    background: var(--warn-soft);
    font-size: 13px;
  }
  .notice.error {
    background: var(--error-soft);
  }
  .notice > :global(svg) {
    margin-top: 2px;
  }
  .notice.error > :global(svg),
  .alerts :global(.mic-notice.error > svg) {
    color: var(--error);
  }
  .notice-body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .notice-body > span {
    padding-block: 1px;
    text-wrap: pretty;
    overflow-wrap: anywhere;
  }
  .notice-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
  }
  .notice-actions .wifi-link {
    margin-top: 0;
  }
  .icon-btn.small {
    width: 24px;
    height: 24px;
  }
  .btn.small {
    flex: none;
    min-height: 30px;
    padding: 0 12px;
    font-weight: 400;
  }

  .tools {
    display: flex;
    gap: 4px;
  }
  .row.off .row-text > span:first-child {
    color: var(--text-3);
  }
  .row.zoom {
    flex-direction: column;
    align-items: stretch;
    gap: 6px;
    padding-block: 6px 8px;
  }
  .zoom-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 32px;
  }
  .zoom .tools {
    align-items: center;
  }
  .zoom-value {
    min-width: 44px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  .off .zoom-value {
    color: var(--text-3);
  }
  .presets {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }
  .preset {
    min-width: 44px;
    height: 28px;
    padding: 0 10px;
    border-radius: 14px;
    border: 1px solid var(--stroke);
    background: var(--control);
    color: var(--text);
    font: inherit;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    transition:
      scale 160ms var(--ease-out),
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
  .preset:not(:disabled):active {
    scale: var(--press-scale);
  }
  .preset[aria-pressed="true"] {
    border-color: transparent;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-weight: 600;
  }

  .format-card {
    display: flex;
    flex-direction: column;
  }
  .format-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    min-height: 48px;
    padding: 6px 12px;
    border: 0;
    border-radius: 7px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease-out);
  }
  .format-head[aria-expanded="true"] {
    border-radius: 7px 7px 0 0;
  }
  .format-head:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: -2px;
    border-radius: 8px;
  }
  .format-title {
    font-weight: 600;
  }
  .chevron {
    display: grid;
    color: var(--text-2);
    transition: rotate var(--dur-fast) var(--ease-out);
  }
  .chevron.open {
    rotate: 180deg;
  }
  .format-body {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px 8px 10px;
    border-top: 1px solid var(--divider);
  }

  .hint {
    margin: 0 2px;
    font-size: 12px;
    color: var(--text-2);
    text-wrap: pretty;
  }
  /* A section's one hint sits right under its heading. */
  .section > h2 + .hint {
    margin-top: -4px;
  }
  .hint-action {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    margin-inline: 2px;
  }
  .hint-action .hint {
    margin: 0;
  }
  .card.off :global(.row-text > span:first-child),
  .card.off :global(.row-hint) {
    color: var(--text-3);
  }

  @media (hover: hover) {
    .phone:hover {
      background: var(--control-hover);
    }
    .wifi-link:hover {
      text-decoration: underline;
    }
    .update-btn:hover:not(:disabled) {
      background: color-mix(in srgb, var(--accent-soft), var(--accent) 12%);
    }
    .preset:hover:not(:disabled) {
      background: var(--control-hover);
    }
    .format-head:hover {
      background: var(--control-hover);
    }
  }
  .update-btn:not(:disabled):active {
    background: color-mix(in srgb, var(--accent-soft), var(--accent) 18%);
    scale: var(--press-scale);
  }

  @media (forced-colors: active) {
    .update-btn {
      border-color: ButtonText;
    }
    .update-dot {
      background: Highlight;
      forced-color-adjust: none;
    }
    .mic-btn.pending {
      border-color: Highlight;
      border-style: dashed;
    }
    .mic-btn[aria-pressed="true"] {
      background: Highlight;
      color: HighlightText;
      border-color: Highlight;
    }
  }
</style>
