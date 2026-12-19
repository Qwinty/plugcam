<script lang="ts">
  import * as api from "./api";
  import type { Snapshot, UsbPhoneBrand } from "./api";
  import { t } from "./i18n";
  import { isNoPermissions, micAppName, usbChoiceLabels } from "./status";
  import { ADVANCE_DELAY_MS, initialAutoAdvance, observe, onPauseEnd } from "./wizardAdvance";
  import { Check, CircleAlert, CircleCheck, Info, ExternalLink, LoaderCircle, Usb } from "@lucide/svelte";

  let { snap, ondone }: { snap: Snapshot; ondone: () => void } = $props();

  let step = $state(1);
  const connected = $derived(snap.device?.state === "device");
  const unauthorized = $derived(snap.device?.state === "unauthorized");
  const noPermissions = $derived(!!snap.device && isNoPermissions(snap.device.state));
  const usbChoices = $derived(usbChoiceLabels(snap.usbChoices));
  const titles = ["wiz.1.title", "wiz.2.title", "wiz.3.title", "wiz.4.title"] as const;
  const texts = ["wiz.1.text", "wiz.2.text", "wiz.3.text", "wiz.4.text"] as const;

  // Where the Settings path differs: the brand picks which text steps 1 and 2 show.
  type Brand = "android" | "samsung" | "xiaomi" | "pixel";
  const BRANDS: { id: Brand; label: string }[] = [
    { id: "android", label: "Android" },
    { id: "samsung", label: "Samsung" },
    { id: "xiaomi", label: "Xiaomi" },
    { id: "pixel", label: "Pixel / OnePlus" },
  ];
  const BRAND_TEXTS = {
    samsung: ["wiz.1.text.samsung", "wiz.2.text.samsung"],
    xiaomi: ["wiz.1.text.xiaomi", "wiz.2.text.xiaomi"],
    pixel: ["wiz.1.text.pixel", "wiz.2.text.pixel"],
  } as const;
  const OF_USB_VENDOR: Partial<Record<UsbPhoneBrand, Brand>> = {
    samsung: "samsung",
    xiaomi: "xiaomi",
    google: "pixel",
    onePlus: "pixel",
  };
  const USB_VENDOR_NAMES: Record<UsbPhoneBrand, string> = {
    samsung: "Samsung",
    xiaomi: "Xiaomi",
    google: "Google",
    onePlus: "OnePlus",
    motorola: "Motorola",
    huawei: "Huawei",
    sony: "Sony",
  };

  // What the user picked wins over what the USB bus suggests.
  let picked = $state<Brand | null>(null);
  const detected = $derived(snap.usbVendor ? (OF_USB_VENDOR[snap.usbVendor] ?? null) : null);
  const brand = $derived(picked ?? detected ?? "android");
  const stepText = $derived.by(() => {
    if (step > 2) return texts[step - 1];
    return brand === "android" ? texts[step - 1] : BRAND_TEXTS[brand][step - 1];
  });

  // The optional fourth step sets up the phone microphone where Windows needs a virtual cable and none is installed.
  const cableReady = $derived(snap.mic.devices.length > 0);
  const offersMic = $derived(snap.os === "windows" && snap.mic.supported && !cableReady);
  // Installing the cable on step 4 must not take the step away.
  const total = $derived(offersMic || step === 4 ? 4 : 3);
  const install = $derived(snap.mic.install);

  async function installCable() {
    // A failed install shows through `snap.mic.install`.
    const outcome = await api.installVbCable().catch(() => null);
    if (outcome === "installed") await api.refreshMicDevices();
  }

  // A phone that becomes usable while step 3 is on screen moves the guide on after a moment to see it
  // is found: to the microphone step, or finishing when there is none (see wizardAdvance.ts).
  let auto = initialAutoAdvance;
  let pause: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const { state, action } = observe(auto, { connected, step });
    auto = state;
    if (action === "cancel") clearTimeout(pause);
    if (action === "arm") {
      pause = setTimeout(() => {
        auto = { ...auto, pending: false };
        const next = onPauseEnd({ connected, step, offersMic });
        if (next === "next") step++;
        else if (next === "finish") finish();
      }, ADVANCE_DELAY_MS);
    }
  });
  $effect(() => () => clearTimeout(pause));

  function finish() {
    api.updateSettings({ onboardingDone: true });
    ondone();
  }
</script>

<main class="layout">
  <div class="art" aria-hidden="true">
    <svg viewBox="0 0 240 150">
      <!-- phone -->
      <rect x="84" y="8" width="72" height="134" rx="12" class="body" />
      <rect x="90" y="18" width="60" height="114" rx="5" class="screen" />
      {#if step === 1}
        {#each [0, 1, 2, 3] as i}
          <rect x="95" y={26 + i * 14} width="50" height="8" rx="2" class="line" />
        {/each}
        <rect x="93" y="84" width="54" height="14" rx="3" class="hl" />
        <rect x="96" y="89" width="34" height="4" rx="2" class="line strong" />
        <circle cx="136" cy="91" r="9" class="tap" />
        <text x="170" y="96" class="label">×7</text>
      {:else if step === 2}
        {#each [0, 1, 2] as i}
          <rect x="95" y={26 + i * 14} width="50" height="8" rx="2" class="line" />
        {/each}
        <rect x="93" y="70" width="54" height="16" rx="3" class="hl" />
        <rect x="96" y="76" width="26" height="4" rx="2" class="line strong" />
        <rect x="126" y="73" width="17" height="10" rx="5" class="switch" />
        <circle cx="138" cy="78" r="3.5" class="knob" />
        <rect x="95" y="94" width="50" height="8" rx="2" class="line" />
      {:else if step === 3}
        <rect x="95" y="52" width="50" height="38" rx="5" class="dialog" />
        <rect x="100" y="59" width="40" height="4" rx="2" class="line strong" />
        <rect x="100" y="67" width="30" height="4" rx="2" class="line" />
        <rect x="118" y="77" width="23" height="8" rx="3" class="btn-art" />
        <path d="M120 142 V 150" class="cable" />
      {:else}
        <circle cx="120" cy="58" r="22" class="hl" />
        <defs><clipPath id="wiz-capsule"><rect x="114" y="40" width="12" height="24" rx="6" /></clipPath></defs>
        <rect x="114" y="40" width="12" height="24" rx="6" class="dialog" />
        <rect x="114" y="52" width="12" height="12" clip-path="url(#wiz-capsule)" class="capsule-fill" />
        <rect x="114" y="40" width="12" height="24" rx="6" class="capsule-outline" />
        <path d="M107 56 v2 a13 13 0 0 0 26 0 v-2" class="stroke" />
        <path d="M120 71 v6" class="stroke" />
        <rect x="95" y="94" width="50" height="8" rx="2" class="line" />
        <rect x="95" y="108" width="34" height="8" rx="2" class="line" />
        <path d="M164 64 q6 11 0 22" class="wave" />
        <path d="M172 58 q10 17 0 34" class="wave" opacity=".6" />
        <rect x="186" y="56" width="44" height="38" rx="6" class="dialog" />
        <text x="208" y="80" text-anchor="middle" class="cable-label">VB</text>
        {#if cableReady}
          <circle cx="228" cy="58" r="8" class="done-badge" />
          <path d="M224.5 58 l2.5 2.5 l4.5 -5" class="tick" />
        {/if}
        <path d="M120 142 V 150" class="cable" />
      {/if}
    </svg>
  </div>

  <div class="page">
    <div class="top">
      <span class="step">{t("wiz.step", { n: step, total })}</span>
      {#if !(step === 4 && cableReady)}
        <button class="text-btn" onclick={finish}>{t("wiz.skip")}</button>
      {/if}
    </div>

    <h1>{t(titles[step - 1])}</h1>
    {#if step <= 2}
      <div class="brands" role="radiogroup" aria-label={t("wiz.brand.label")}>
        {#each BRANDS as b (b.id)}
          <button type="button" role="radio" aria-checked={b.id === brand} class:on={b.id === brand} onclick={() => (picked = b.id)}>{b.label}</button>
        {/each}
      </div>
      {#if detected && brand === detected}
        <span class="detected"><Usb size={14} />{t("wiz.brand.detected")}</span>
      {/if}
    {/if}
    <p>{t(stepText)}</p>
    {#if step === 2 && brand === "pixel"}
      <p class="why">{t("wiz.2.webcam")}</p>
    {/if}

    {#if step === 3}
      <div class="live" class:ok={connected}>
        {#if connected}
          <Check size={16} />
          <span>{t("wiz.3.found", { name: snap.device?.name ?? snap.device?.model ?? "" })}</span>
        {:else if snap.usbChoices.length}
          <Info size={16} />
          <span>{t("wiz.3.pick")}</span>
        {:else if unauthorized}
          <Info size={16} />
          <span>{t("status.unauthorized.hint")}</span>
        {:else if noPermissions}
          <Info size={16} />
          <span>{t("status.noPermissions.hint")}</span>
        {:else if snap.usbVendor}
          <LoaderCircle size={16} class="spin" />
          <span>{t("wiz.3.seen", { brand: USB_VENDOR_NAMES[snap.usbVendor] })}</span>
        {:else}
          <LoaderCircle size={16} class="spin" />
          <span>{t("status.noPhone")}</span>
        {/if}
      </div>
      {#if !connected && snap.usbChoices.length}
        <div class="choices">
          {#each usbChoices as { device, label } (device.serial)}
            <button class="btn" data-testid="use-device" onclick={() => api.selectPhone(device.serial)}>
              {t("phones.useOther", { name: label })}
            </button>
          {/each}
        </div>
      {/if}
      {#if connected && !offersMic}
        <p class="why">{t("wiz.3.ready")}</p>
      {/if}
      {#if !connected && snap.os === "windows"}
        <button class="text-btn ext" onclick={() => api.openUrl("https://developer.android.com/studio/run/win-usb")}>
          {t("wiz.3.driver")} <ExternalLink size={14} />
        </button>
      {/if}
    {:else if step === 4}
      {#if cableReady}
        <div class="mic-notice ok pad" role="status">
          <CircleCheck size={16} />
          <span>{t("mic.done", { name: micAppName(snap) })}</span>
        </div>
      {:else if install.kind === "rebootRequired"}
        <div class="mic-notice pad" role="status">
          <Info size={16} />
          <span>{t("mic.reboot")}</span>
        </div>
      {:else}
        {#if install.kind === "failed"}
          <div class="mic-notice error pad" role="alert">
            <CircleAlert size={16} />
            <span>{t("mic.install.failed", { message: install.message })}</span>
          </div>
        {/if}
        <div class="mic-setup card">
          <div class="mic-setup-actions">
            <button class="btn accent" data-testid="mic-install" disabled={install.kind === "installing"} onclick={installCable}>
              {#if install.kind === "installing"}
                <LoaderCircle size={16} class="mic-spin" />{t("mic.installing")}
              {:else}
                {t(install.kind === "failed" ? "upd.retry" : "mic.install")}
              {/if}
            </button>
            <button class="text-btn" onclick={() => api.openUrl("https://vb-cable.com")}>vb-cable.com <ExternalLink size={14} /></button>
          </div>
        </div>
      {/if}
    {:else}
      <p class="why">{t("wiz.why")}</p>
    {/if}

    <div class="nav">
      {#if step > 1}
        <button class="btn" onclick={() => step--}>{t("app.back")}</button>
      {/if}
      <button class="btn accent" onclick={() => (step < total ? step++ : finish())}>{step < total ? t("wiz.next") : t("wiz.done")}</button>
    </div>
  </div>
</main>

<style>
  .layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 360px;
    height: 100vh;
  }
  .art {
    display: grid;
    place-items: center;
    margin: 12px 0 12px 12px;
    padding: 24px;
    border-radius: 8px;
    background: var(--stage);
    outline: 1px solid var(--stage-outline);
    outline-offset: -1px;
    /* The drawing uses the dark theme's colors on the dark stage. */
    --art-body: #f3f3f3;
    --art-screen: #2d2d2d;
    --art-line: rgb(255 255 255 / 0.35);
    --art-strong: rgb(255 255 255 / 0.85);
    --art-accent: #60cdff;
  }
  .art svg {
    width: min(100%, 480px);
    height: auto;
    max-height: 100%;
  }
  .body {
    fill: var(--art-body);
  }
  .screen {
    fill: var(--art-screen);
  }
  .line {
    fill: var(--art-line);
  }
  .line.strong {
    fill: var(--art-strong);
  }
  .hl {
    fill: rgb(96 205 255 / 0.2);
  }
  .tap {
    fill: var(--art-accent);
    opacity: 0.45;
  }
  .switch,
  .btn-art {
    fill: var(--art-accent);
  }
  .knob {
    fill: #000;
  }
  .dialog {
    fill: rgb(255 255 255 / 0.1);
  }
  .cable {
    stroke: var(--art-body);
    stroke-width: 6;
    stroke-linecap: round;
  }
  .label {
    fill: var(--art-accent);
    font-size: 18px;
    font-weight: 700;
  }
  .stroke,
  .wave,
  .capsule-outline {
    fill: none;
    stroke-linecap: round;
  }
  .stroke {
    stroke: var(--art-strong);
    stroke-width: 2.2;
  }
  .capsule-outline {
    stroke: var(--art-strong);
    stroke-width: 2;
  }
  .wave {
    stroke: var(--art-accent);
    stroke-width: 2.4;
  }
  .capsule-fill {
    fill: var(--art-accent);
  }
  .cable-label {
    fill: var(--art-accent);
    font-size: 13px;
    font-weight: 700;
  }
  .done-badge {
    fill: #6ccb5f;
  }
  .tick {
    fill: none;
    stroke: #000;
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .page {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px 20px 20px;
    overflow-y: auto;
  }
  .top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    min-height: 28px;
    margin-inline-end: -6px;
  }
  .step {
    font-size: 12px;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }
  h1 {
    margin: 8px 0 0;
    font-size: 20px;
    font-weight: 600;
    line-height: 1.2;
    text-wrap: balance;
  }
  p {
    margin: 0;
    line-height: 1.5;
    text-wrap: pretty;
  }
  .why {
    font-size: 12px;
    color: var(--text-2);
  }
  .brands {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .brands button {
    min-height: 28px;
    padding: 3px 8px;
    border: 1px solid var(--stroke);
    border-radius: 14px;
    background: var(--control);
    color: var(--text);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    transition-property: background-color, color;
    transition-duration: 150ms;
  }
  .brands button:hover:not(.on) {
    background: var(--control-hover);
  }
  .brands button.on {
    border-color: transparent;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-weight: 600;
  }
  .brands button:focus-visible {
    outline: 2px solid var(--text);
    outline-offset: 1px;
  }
  .detected {
    display: flex;
    align-items: center;
    gap: 5px;
    margin-top: -4px;
    font-size: 12px;
    color: var(--text-2);
  }
  .live {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border-radius: 8px;
    background: var(--control);
    border: 1px solid var(--stroke);
  }
  .live.ok {
    background: var(--ok-soft);
    border-color: transparent;
  }
  .live :global(.spin) {
    animation: spin 0.9s linear infinite;
  }
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .choices .btn {
    min-height: 32px;
    padding: 4px 12px;
    font-size: 13px;
    text-align: center;
    text-wrap: balance;
  }
  @keyframes spin {
    to {
      rotate: 360deg;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .live :global(.spin) {
      animation: none;
    }
  }
  .ext {
    align-self: flex-start;
  }
  .nav {
    margin-top: auto;
    display: flex;
    gap: 8px;
  }
  .nav .btn {
    flex: 1;
  }
  @media (max-width: 719px) {
    .layout {
      grid-template-columns: 1fr;
      height: auto;
    }
    .art {
      margin: 12px 12px 0;
      aspect-ratio: 16 / 9;
    }
  }
</style>
