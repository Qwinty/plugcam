<script module lang="ts">
  export type SettingsFocus = "highSpeed" | "diagnostics";
</script>

<script lang="ts">
  // Settings in the side panel; the video stays visible next to it.
  import { onMount } from "svelte";
  import { ArrowLeft, ChevronRight, ExternalLink, Languages, LoaderCircle, RotateCcw } from "@lucide/svelte";
  import * as api from "./api";
  import type { MicSource, Snapshot, UpdateView } from "./api";
  import { t, LANGUAGES } from "./i18n";
  import type { Key } from "./locales/en";
  import { gainDb, LOUD_GAIN_DB, micAppName, type MicMeter } from "./status";
  import Select from "./Select.svelte";
  import Toggle from "./Toggle.svelte";

  let {
    snap,
    update,
    meter,
    focus = null,
    onback,
    onwizard,
    onupdate,
    onwhatsnew,
  }: {
    snap: Snapshot;
    update: UpdateView;
    /** The live voice level; all zero while the phone microphone is off. */
    meter: MicMeter;
    /** Target control or section to reveal and focus on mount. */
    focus?: SettingsFocus | null;
    onback: () => void;
    onwizard: () => void;
    onupdate: () => void;
    onwhatsnew: () => void;
  } = $props();

  let heading = $state<HTMLHeadingElement>();

  const checking = $derived(update.phase === "checking");
  const updateLine = $derived.by(() => {
    switch (update.phase) {
      case "checking":
        return t("upd.checking");
      case "upToDate":
        return t("upd.upToDate");
      case "available":
      case "downloading":
      case "installing":
        return t("upd.available.short", { v: update.version ?? "" });
      case "error":
        return t("upd.checkFailed");
      default:
        return t("set.version", { v: __APP_VERSION__ });
    }
  });

  let removing = $state(false);
  async function removeCamera() {
    removing = true;
    try {
      await api.setCameraRegistered(false);
    } catch {
      // Declined at the Windows prompt: nothing changed.
    } finally {
      removing = false;
    }
  }

  // The Windows 11 camera: one switch for the whole PC, behind a Windows administrator prompt.
  const win11 = $derived(snap.win11Camera ?? null);
  const win11Hint = $derived.by(() => {
    if (win11?.blocked === "portable") return t("set.win11.portable");
    if (win11?.blocked === "userInstall") return t("set.win11.userInstall");
    return t(win11?.switching ? "set.win11.switching" : "set.win11.hint");
  });
  async function setWin11Camera(on: boolean) {
    // A failure shows through `snap.win11Camera.error`.
    await api.setWin11Camera(on).catch(() => {});
    // A declined prompt changes nothing: the switch must not stay where the click left it.
    const input = document.getElementById("set-win11") as HTMLInputElement | null;
    if (input) input.checked = snap.win11Camera?.on ?? false;
  }

  let reportState = $state<"idle" | "saving" | "saved" | "failed">("idle");
  let reportName = $state("");
  async function saveReport() {
    reportState = "saving";
    try {
      const path = await api.saveReport();
      reportName = path.split(/[\\/]/).pop() ?? path;
      reportState = "saved";
    } catch {
      reportState = "failed";
    }
  }
  const reportLine = $derived(
    reportState === "saved"
      ? t("set.report.saved", { name: reportName })
      : reportState === "failed"
        ? t("set.report.failed")
        : t("set.report.hint"),
  );

  const s = $derived(snap.settings);
  // The slider only sends its value when released, so dragging does not restart the stream.
  let bitrateDraft = $state<number | null>(null);
  const bitrate = $derived(bitrateDraft ?? s.bitrateMbps ?? 12);

  const micName = $derived(micAppName(snap));
  const needsCable = $derived(snap.os === "windows" && snap.mic.devices.length === 0);
  const install = $derived(snap.mic.install);

  // A cable installed since the window opened should show up without a restart.
  onMount(() => {
    if (focus === "highSpeed") {
      const toggle = document.getElementById("set-high-speed");
      toggle?.closest(".row")?.scrollIntoView({ block: "center" });
      toggle?.focus({ preventScroll: true });
    } else if (focus === "diagnostics") {
      const diag = document.getElementById("set-diag-heading");
      diag?.closest(".section")?.scrollIntoView({ block: "center" });
      diag?.focus({ preventScroll: true });
    } else {
      heading?.focus({ preventScroll: true });
    }
    if (snap.os === "windows" && snap.mic.supported) api.refreshMicDevices();
  });

  async function installCable() {
    // A failed install shows through `snap.mic.install`.
    const outcome = await api.installVbCable().catch(() => null);
    if (outcome === "installed") await api.refreshMicDevices();
  }

  const SOURCES = {
    auto: ["set.mic.source.auto", "set.mic.source.auto.hint"],
    mic: ["set.mic.source.mic", "set.mic.source.mic.hint"],
    "voice-recognition": ["set.mic.source.voice", "set.mic.source.voice.hint"],
    unprocessed: ["set.mic.source.raw", "set.mic.source.raw.hint"],
  } as const satisfies Record<MicSource, readonly [Key, Key]>;
  const sourceOptions = $derived((Object.keys(SOURCES) as MicSource[]).map((v) => ({ value: v, label: t(SOURCES[v][0]) })));

  // The gain goes to the backend while dragging (at most every 100 ms) so the voice changes under the finger.
  let gainDraft = $state<number | null>(null);
  let gainSentAt = 0;
  const gain = $derived(gainDraft ?? s.micGain);
  const loud = $derived(gainDb(gain) > LOUD_GAIN_DB);

  function dragGain(input: HTMLInputElement) {
    // The middle is "unchanged": the thumb sticks to it.
    const v = Math.abs(Number(input.value) - 100) <= 4 ? 100 : Number(input.value);
    input.value = String(v);
    gainDraft = v;
    const now = performance.now();
    if (now - gainSentAt >= 100) {
      gainSentAt = now;
      api.updateSettings({ micGain: v });
    }
  }
  function setGain(v: number) {
    api.updateSettings({ micGain: v });
    gainDraft = null;
  }

  const dbText = (db: number) => {
    const rounded = Math.round(db);
    return t("set.mic.db", { v: `${rounded > 0 ? "+" : rounded < 0 ? "−" : ""}${Math.abs(rounded)}` });
  };
  const gainHint = $derived.by(() => {
    const db = gainDb(gain);
    if (gain <= 0) return t("set.mic.gain.silent");
    if (gain === 100) return t("set.mic.gain.unity");
    if (db < 0) return t("set.mic.gain.quieter", { db: dbText(db) });
    if (db <= LOUD_GAIN_DB) return t("set.mic.gain.louder", { db: dbText(db) });
    return t("set.mic.gain.limited", { db: dbText(db) });
  });

  const systemName = $derived(LANGUAGES.find((l) => l.code === snap.systemLanguage)?.name ?? "English");
  const languageOptions = $derived([
    { value: "", label: `${t("set.language.system")} · ${systemName}` },
    ...LANGUAGES.map((l) => ({ value: l.code, label: l.name })),
  ]);
</script>

<div class="panel">
  <header class="sticky-head">
    <button class="icon-btn" aria-label={t("app.back")} title={t("app.back")} onclick={onback}><ArrowLeft size={20} /></button>
    <h1 tabindex="-1" bind:this={heading}>{t("app.settings")}</h1>
  </header>

  <section class="section">
    <h2>{t("set.language")}</h2>
    <Select
      label={t("set.language")}
      value={s.language ?? ""}
      onchange={(v) => api.updateSettings({ language: v || null })}
      options={languageOptions}>
      {#snippet icon()}<Languages size={16} />{/snippet}
    </Select>
  </section>

  <section class="section">
    <h2>{t("set.video")}</h2>
    <div class="card">
      <Toggle
        label={t("set.bitrate.manual")}
        hint={t(s.bitrateMbps !== null ? "set.bitrate.hint" : "set.bitrate.auto.hint")}
        checked={s.bitrateMbps !== null}
        onchange={(manual) => api.updateSettings({ bitrateMbps: manual ? 12 : null })} />
      {#if s.bitrateMbps !== null}
        <div class="row slider">
          <input
            type="range"
            min="4"
            max="40"
            step="1"
            value={bitrate}
            aria-label={t("set.bitrate")}
            oninput={(e) => (bitrateDraft = Number(e.currentTarget.value))}
            onchange={(e) => {
              api.updateSettings({ bitrateMbps: Number(e.currentTarget.value) });
              bitrateDraft = null;
            }} />
          <span class="value">{t("set.mbps", { v: bitrate })}</span>
        </div>
      {/if}
      {#if snap.hevc}
        <div class="row stack">
          <span class="row-text">
            <span>{t("set.codec")}</span>
            <span class="row-hint">{t("set.codec.hint")}</span>
          </span>
          <Select
            label={t("set.codec")}
            value={s.codec}
            onchange={(v) => api.updateSettings({ codec: v as "h264" | "h265" })}
            options={[
              { value: "h264", label: t("set.codec.h264") },
              { value: "h265", label: t("set.codec.h265") },
            ]} />
        </div>
      {/if}
      {#if snap.highSpeedOffered || s.allowHighSpeed}
        <Toggle
          id="set-high-speed"
          label={t("set.highSpeed")}
          hint={t("set.highSpeed.hint")}
          checked={s.allowHighSpeed}
          onchange={(v) => api.updateSettings({ allowHighSpeed: v })} />
      {/if}
      {#if win11}
        <Toggle
          id="set-win11"
          label={t("set.win11")}
          hint={win11Hint}
          checked={win11.on}
          disabled={win11.blocked !== null || win11.switching}
          onchange={setWin11Camera} />
      {/if}
    </div>
  </section>

  {#if snap.mic.supported}
    <section class="section">
      <h2>{t("set.mic")}</h2>
      <div class="card">
        <div class="row stack" data-testid="mic-device">
          {#if needsCable}
            <div class="mic-install" data-testid="mic-install">
              <span class="mic-setup-hint">
                {#if install.kind === "rebootRequired"}
                  {t("mic.reboot")}
                {:else if install.kind === "failed"}
                  {t("mic.install.failed", { message: install.message })}
                {:else}
                  {t("mic.setup.body")}
                {/if}
              </span>
              {#if install.kind !== "rebootRequired"}
                <div class="mic-setup-actions">
                  <button class="btn accent" disabled={install.kind === "installing"} onclick={installCable}>
                    {#if install.kind === "installing"}
                      <LoaderCircle size={16} class="spin" />{t("mic.installing")}
                    {:else}
                      {t(install.kind === "failed" ? "upd.retry" : "mic.install")}
                    {/if}
                  </button>
                  {#if install.kind === "failed"}
                    <button class="text-btn" onclick={() => api.openUrl("https://vb-cable.com")}>
                      vb-cable.com <ExternalLink size={14} />
                    </button>
                  {/if}
                </div>
              {/if}
            </div>
          {:else}
            <span class="row-text">
              <span>{t("set.mic.cable")}</span>
              <span class="row-hint">{t("set.mic.cable.hint", { name: micName })}</span>
            </span>
            {#if snap.os === "windows"}
              <Select
                label={t("set.mic.cable")}
                value={snap.mic.device?.id ?? snap.mic.devices[0].id}
                onchange={(id) => api.updateSettings({ micDevice: id })}
                options={snap.mic.devices.map((d) => ({ value: d.id, label: d.appName }))} />
            {:else}
              <span class="readonly">{micName}</span>
            {/if}
          {/if}
        </div>

        <div class="row stack" data-testid="mic-gain">
          <div class="gain-box">
            <div class="gain-top">
              <span>{t("set.mic.gain")}</span>
              <span class="gain-val">
                <output>{gain}%</output>
                <button
                  class="icon-btn small reset"
                  disabled={gain === 100}
                  title={t("set.mic.gain.reset")}
                  aria-label={t("set.mic.gain.reset")}
                  onclick={() => setGain(100)}>
                  <RotateCcw size={16} />
                </button>
              </span>
            </div>
            <div
              class="lvl"
              class:hot={meter.hot || loud}
              class:idle={!snap.micOn}
              role="meter"
              aria-label={t("set.mic.level")}
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={Math.round(meter.level * 100)}>
              <i style:transform="scaleX({meter.level})"></i>
            </div>
            <span class="range">
              <input
                type="range"
                min="0"
                max="200"
                step="1"
                value={gain}
                aria-label={t("set.mic.gain")}
                oninput={(e) => dragGain(e.currentTarget)}
                onchange={(e) => setGain(Number(e.currentTarget.value))}
                ondblclick={() => setGain(100)} />
            </span>
            <span class="gain-hint" class:warn={loud}>{gainHint}</span>
          </div>
        </div>

        <div class="row stack">
          <span class="row-text">
            <span>{t("set.mic.source")}</span>
            <span class="row-hint">{t(SOURCES[s.micSource][1])}</span>
          </span>
          <Select
            label={t("set.mic.source")}
            value={s.micSource}
            onchange={(v) => api.updateSettings({ micSource: v as MicSource })}
            options={sourceOptions} />
        </div>

        <button class="row link" onclick={() => api.openSoundSettings()}>
          <span>{t("set.mic.soundSettings")}</span>
          <ExternalLink size={16} />
        </button>
      </div>
      <p class="note">{t("set.mic.note")}</p>
    </section>
  {/if}

  <section class="section">
    <h2>{t("set.startup")}</h2>
    <div class="card">
      <Toggle label={t("set.launchAtLogin")} checked={s.launchAtLogin} onchange={(v) => api.updateSettings({ launchAtLogin: v })} />
      <Toggle
        label={t("set.closeToTray")}
        hint={t("set.closeToTray.hint")}
        checked={s.closeToTray}
        onchange={(v) => api.updateSettings({ closeToTray: v })} />
      <Toggle label={t("set.autoStart")} checked={s.autoStartCamera} onchange={(v) => api.updateSettings({ autoStartCamera: v })} />
      {#if snap.onDemandSupported}
        <Toggle
          id="set-on-demand"
          label={t("set.onDemand")}
          hint={t(s.onDemand && snap.micOn ? "set.onDemand.micHint" : "set.onDemand.hint")}
          checked={s.onDemand}
          onchange={(v) => api.updateSettings({ onDemand: v })} />
      {/if}
    </div>
  </section>

  <section class="section">
    <h2>{t("set.updates")}</h2>
    <div class="card">
      <Toggle
        label={t("set.checkUpdates")}
        hint={t("set.checkUpdates.hint")}
        checked={s.checkUpdates}
        onchange={(v) => api.updateSettings({ checkUpdates: v })} />
      <div class="row">
        <span class="row-text">
          <span>{t("set.version", { v: __APP_VERSION__ })}{snap.portable ? ` · ${t("set.portable")}` : ""}</span>
          <span class="row-hint" class:accent={update.version && update.phase !== "error"} title={update.error ?? undefined}>{updateLine}</span>
        </span>
        {#if update.version && update.phase !== "checking"}
          <button class="btn accent small" onclick={onupdate}>{t("upd.install")}</button>
        {:else}
          <button class="btn small" disabled={checking} onclick={() => api.checkForUpdates()}>
            {#if checking}<LoaderCircle size={16} class="spin" />{/if}
            {t("upd.checkNow")}
          </button>
        {/if}
      </div>
    </div>
  </section>

  <section class="section">
    <h2 id="set-diag-heading" tabindex="-1">{t("set.diag")}</h2>
    <div class="card">
      <Toggle
        label={t("set.detailedLog")}
        hint={t("set.detailedLog.hint")}
        checked={s.detailedLog}
        onchange={(v) => api.updateSettings({ detailedLog: v })} />
      <div class="row">
        <span class="row-text">
          <span>{t("set.report")}</span>
          <span class="row-hint" class:accent={reportState === "saved"} class:error={reportState === "failed"}>{reportLine}</span>
        </span>
        <button class="btn small" disabled={reportState === "saving"} onclick={saveReport}>
          {#if reportState === "saving"}<LoaderCircle size={16} class="spin" />{/if}
          {t("set.report.save")}
        </button>
      </div>
      <button class="row link" onclick={() => api.openLogFolder()}>
        <span>{t("set.logFolder")}</span>
        <ChevronRight size={16} />
      </button>
    </div>
  </section>

  <section class="section">
    <h2>{t("set.about")}</h2>
    <div class="card">
      <button class="row link first" onclick={onwhatsnew}>
        <span>{t("set.whatsNew")}</span>
        <ChevronRight size={16} />
      </button>
      <button class="row link middle" onclick={() => api.openUrl(api.REPO_URL).catch(() => {})}>
        <span class="row-text">
          <span>{t("set.github")}</span>
          <span class="row-hint">{t("set.github.hint")}</span>
        </span>
        <ExternalLink size={16} />
      </button>
      {#if snap.os === "windows" && snap.portable && !snap.cameraMissing}
        <button class="row link middle" disabled={removing} onclick={removeCamera}>
          <span class="row-text">
            <span>{t("set.removeCamera")}</span>
            <span class="row-hint">{t("set.removeCamera.hint")}</span>
          </span>
          {#if removing}<LoaderCircle size={16} class="spin" />{:else}<ChevronRight size={16} />{/if}
        </button>
      {/if}
      <button class="row link" onclick={onwizard}>
        <span>{t("set.rerunWizard")}</span>
        <ChevronRight size={16} />
      </button>
    </div>
  </section>

  <p class="note">{t("set.restartNote")}</p>
</div>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-inline-start: -6px;
  }
  h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
    line-height: 1.2;
  }
  .slider {
    padding-inline-end: 12px;
  }
  .slider input {
    flex: 1;
    min-width: 0;
    accent-color: var(--accent);
  }
  .value {
    min-width: 76px;
    text-align: end;
    font-variant-numeric: tabular-nums;
  }
  .link {
    width: 100%;
    border: 0;
    border-radius: 0 0 7px 7px;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
    padding-inline-end: 12px;
    transition: background-color var(--dur-fast) var(--ease-out);
  }
  .link.first {
    border-radius: 7px 7px 0 0;
  }
  .link.middle {
    border-radius: 0;
  }
  @media (hover: hover) {
    .link:hover:not(:disabled) {
      background: var(--control-hover);
    }
  }
  .row-hint.accent {
    color: var(--accent-text);
  }
  .row-hint.error {
    color: var(--error);
  }
  .btn.small {
    flex: none;
    min-height: 30px;
    padding: 0 12px;
    font-weight: 400;
  }
  .btn.accent.small {
    font-weight: 600;
  }
  .link :global(svg) {
    color: var(--text-2);
  }
  .row.stack {
    flex-direction: column;
    align-items: stretch;
    gap: 8px;
    padding: 10px 12px;
  }
  .mic-install {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .readonly {
    display: flex;
    align-items: center;
    height: 32px;
    padding-inline: 12px;
    border-radius: 6px;
    border: 1px solid var(--stroke);
    background: var(--control);
  }
  .gain-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .gain-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .gain-val {
    display: flex;
    align-items: center;
    gap: 4px;
    font-variant-numeric: tabular-nums;
  }
  .icon-btn.small {
    width: 28px;
    height: 28px;
  }
  .reset {
    margin-inline-end: -4px;
  }
  /* The voice level, a thin bar above the slider so the two never read as one control. */
  .lvl {
    position: relative;
    height: 4px;
    border-radius: 2px;
    background: var(--control-hover);
    box-shadow: inset 0 0 0 1px var(--stroke);
    overflow: hidden;
  }
  .lvl i {
    position: absolute;
    inset: 0;
    border-radius: 2px;
    background: var(--accent);
    transform-origin: left;
    transition: background-color 120ms var(--ease-out);
  }
  .lvl.hot i {
    background: var(--warn);
  }
  .lvl.idle {
    opacity: 0.5;
  }
  /* A tick under the middle marks 100%, where the gain leaves the voice unchanged. */
  .range {
    position: relative;
  }
  .range::after {
    content: "";
    position: absolute;
    inset-inline-start: 50%;
    bottom: -3px;
    width: 1px;
    height: 4px;
    background: var(--text-3);
    pointer-events: none;
  }
  .range input {
    display: block;
    width: 100%;
    min-width: 0;
    height: 20px;
    margin: 0;
    accent-color: var(--accent);
    cursor: pointer;
  }
  .gain-hint {
    font-size: 12px;
    color: var(--text-2);
    text-wrap: pretty;
    font-variant-numeric: tabular-nums;
  }
  .gain-hint.warn {
    color: var(--warn);
  }
  .note {
    margin: 0 2px;
    font-size: 12px;
    color: var(--text-2);
    text-wrap: pretty;
  }
</style>
