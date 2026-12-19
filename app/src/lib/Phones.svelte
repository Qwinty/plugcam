<script module lang="ts">
  export type PhonesFocus = "wifi";
</script>

<script lang="ts">
  // Phones in the side panel: which one to use, the ones remembered for Wi-Fi, and pairing a
  // new one over Wi-Fi (QR code, pairing code, or from the cable).
  import { onDestroy, onMount, tick } from "svelte";
  import { ArrowLeft, Check, CircleAlert, LoaderCircle, ShieldAlert, Trash2, Usb, Wifi, WifiOff } from "@lucide/svelte";
  import * as api from "./api";
  import type { DeviceView, Snapshot } from "./api";
  import { t, hasKey } from "./i18n";
  import { rovingTarget } from "./roving";
  import { autoStartQr, isNoPermissions } from "./status";
  import Segmented from "./Segmented.svelte";

  let { snap, focus = null, onback }: { snap: Snapshot; focus?: PhonesFocus | null; onback: () => void } = $props();

  type Method = "qr" | "code" | "cable";
  let method = $state<Method>("qr");
  let busy = $state(false);
  let error = $state<string | null>(null);
  let done = $state<string | null>(null);

  let qrStarted = $state(false);
  let qrSvg = $state<string | null>(null);
  let qrExpired = $state(false);
  let code = $state("");
  let pairAddress = $state("");
  let codeInvalid = $state(false);
  let pairAddressInvalid = $state(false);
  let codeInput = $state<HTMLInputElement>();
  let pairAddressInput = $state<HTMLInputElement>();

  let address = $state("");
  let addressOpen = $state(false);
  let addressInvalid = $state(false);
  let addressError = $state<string | null>(null);
  let addressInput = $state<HTMLInputElement>();

  let wifiSection = $state<HTMLElement>();
  let listEl = $state<HTMLElement>();
  let confirmForgetId = $state<string | null>(null);
  let cancelForgetBtn = $state<HTMLButtonElement>();

  const readyUsb = $derived(snap.devices.filter((d) => d.state === "device" && !d.wifi));
  const usbPhone = $derived(
    readyUsb.find((d) => d.serial === snap.settings.phone) ?? (readyUsb.length === 1 ? readyUsb[0] : null),
  );
  const pickUsbFirst = $derived(snap.usbChoices.length > 0 || (readyUsb.length > 1 && !usbPhone));
  const current = $derived(snap.device?.serial ?? null);
  const remembered = $derived(new Map(snap.wifiPhones.filter((p) => p.serial).map((p) => [p.serial!, p])));
  const offline = $derived(snap.wifiPhones.filter((p) => !p.serial));
  const confirmingId = $derived(confirmForgetId && snap.wifiPhones.some((p) => p.id === confirmForgetId) ? confirmForgetId : null);
  const missingPicked = $derived.by(() => {
    const id = snap.settings.phone;
    if (!id || snap.device) return null;
    if (offline.some((p) => p.picked)) return null;
    return { id, name: snap.settings.phoneName ?? id, wifi: snap.pickedWifi };
  });

  const phoneButtons: (HTMLButtonElement | undefined)[] = [];
  const activePhoneTab = $derived.by(() => {
    const selected = snap.devices.findIndex((d) => d.serial === current && d.state === "device");
    return selected !== -1 ? selected : snap.devices.findIndex((d) => d.state === "device");
  });

  function onPhoneKey(e: KeyboardEvent, index: number) {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const next = rovingTarget(
      e.key,
      index,
      snap.devices.map((d) => d.state === "device"),
      "both",
    );
    if (next === null) return;
    e.preventDefault();
    phoneButtons[next]?.focus();
    const d = snap.devices[next];
    if (d && d.serial !== current) api.selectPhone(d.serial);
  }

  async function toggleForget(id: string) {
    if (confirmingId === id) {
      await cancelForget(id);
      return;
    }
    confirmForgetId = id;
    await tick();
    cancelForgetBtn?.focus();
  }

  async function cancelForget(id: string) {
    confirmForgetId = null;
    await tick();
    listEl?.querySelector<HTMLButtonElement>(`[data-forget-id="${CSS.escape(id)}"]`)?.focus();
  }

  function confirmForget(id: string) {
    confirmForgetId = null;
    api.wifiForget(id);
  }

  function onForgetKey(e: KeyboardEvent, id: string) {
    if (e.key !== "Escape") return;
    e.preventDefault();
    cancelForget(id);
  }

  // Errors are a key, some with a detail after a colon ("pairedNotFound:192.168.1.20"); anything
  // else is adb's own message.
  function message(e: unknown): string {
    const m = String(e);
    const key = `wifi.err.${m.split(":", 1)[0]}`;
    return hasKey(key) ? t(key) : t("wifi.err.failed", { message: m });
  }

  // Paired, but the phone does not announce itself (a VPN on it): its Wi-Fi IP is known, so
  // "Connect by address" opens with it and only the port from the phone is left to type.
  async function failed(e: unknown, target: "main" | "address" = "main") {
    const m = String(e);
    if (m === "cancelled") return;
    const text = message(e);
    if (target === "address") {
      addressError = text;
      addressInvalid = true;
      return;
    }
    error = text;
    const ip = m.startsWith("pairedNotFound:") ? m.slice("pairedNotFound:".length) : "";
    if (!ip) return;
    address = `${ip}:`;
    addressInvalid = false;
    addressError = null;
    addressOpen = true;
    await tick();
    addressInput?.focus();
    addressInput?.setSelectionRange(address.length, address.length);
  }

  function phoneName(d: DeviceView) {
    return d.name ?? remembered.get(d.serial)?.name ?? d.model;
  }

  function connectionHint(d: DeviceView) {
    if (d.state === "unauthorized") return t("status.unauthorized");
    if (isNoPermissions(d.state)) return t("status.noPermissions");
    if (d.state !== "device") return t("status.offline");
    if (!d.wifi) return t("phones.usb");
    return remembered.get(d.serial)?.plain ? t("phones.wifi.plain") : t("phones.wifi");
  }

  async function run(action: () => Promise<string>, target: "main" | "address" = "main") {
    busy = true;
    if (target === "address") {
      addressError = null;
      addressInvalid = false;
    } else {
      error = null;
      done = null;
    }
    try {
      const serial = await action();
      const d = snap.devices.find((x) => x.serial === serial);
      done = t("wifi.done", { name: d ? phoneName(d) : serial });
      code = "";
    } catch (e) {
      failed(e, target);
    } finally {
      busy = false;
    }
  }

  function submitCode(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    if (code.replace(/\D/g, "").length !== 6) {
      codeInvalid = true;
      pairAddressInvalid = false;
      error = t("wifi.err.badCode");
      done = null;
      codeInput?.focus();
      return;
    }
    const trimmedAddr = pairAddress.trim();
    if (trimmedAddr && (!trimmedAddr.includes(":") || trimmedAddr.startsWith(":") || trimmedAddr.endsWith(":"))) {
      pairAddressInvalid = true;
      codeInvalid = false;
      error = t("wifi.err.badAddress");
      done = null;
      pairAddressInput?.focus();
      return;
    }
    codeInvalid = false;
    pairAddressInvalid = false;
    run(() => api.wifiPairCode(code, trimmedAddr || null));
  }

  function submitAddress(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    const trimmed = address.trim();
    if (!trimmed.includes(":") || trimmed.startsWith(":") || trimmed.endsWith(":")) {
      addressInvalid = true;
      addressError = t("wifi.err.badAddress");
      addressInput?.focus();
      return;
    }
    addressInvalid = false;
    addressError = null;
    run(() => api.wifiConnect(trimmed), "address");
  }

  // The QR code waits for the phone for a few minutes; a new one replaces it. Once the wait
  // ends (paired, failed or timed out) the code is used up and "New code" is offered.
  let qrRun = 0;
  async function startQr() {
    const mine = ++qrRun;
    qrStarted = true;
    qrExpired = false;
    error = null;
    done = null;
    qrSvg = await api.wifiQrStart();
    try {
      const serial = await api.wifiQrWait();
      if (mine !== qrRun) return;
      const d = snap.devices.find((x) => x.serial === serial);
      done = t("wifi.done", { name: d ? phoneName(d) : serial });
      qrExpired = true;
    } catch (e) {
      const m = String(e);
      // "cancelled": a newer code or another method took over.
      if (mine !== qrRun || m === "cancelled") return;
      if (m !== "qrTimeout") failed(e);
      qrExpired = true;
    }
  }

  function choose(m: Method) {
    method = m;
    error = null;
    done = null;
    codeInvalid = false;
    pairAddressInvalid = false;
    if (m === "qr") {
      if (qrStarted || autoStartQr(snap, focus)) startQr();
    } else {
      api.wifiQrCancel();
      qrSvg = null;
    }
  }

  onMount(() => {
    if (autoStartQr(snap, focus)) {
      startQr();
    }
    if (focus === "wifi") {
      wifiSection?.scrollIntoView({ block: "start" });
      wifiSection?.querySelector<HTMLElement>('[data-testid="wifi-method"] [aria-checked="true"]')?.focus({ preventScroll: true });
    }
  });
  onDestroy(() => api.wifiQrCancel());
</script>

{#snippet forgetBar(id: string, name: string)}
  <div class="forget-bar" role="group" aria-label={`${t("phones.forget")}: ${name}`}>
    <button
      class="btn small"
      type="button"
      data-testid="forget-cancel"
      bind:this={cancelForgetBtn}
      onkeydown={(e) => onForgetKey(e, id)}
      onclick={() => cancelForget(id)}>
      {t("phones.forget.cancel")}
    </button>
    <button
      class="btn small danger"
      type="button"
      data-testid="forget-confirm"
      onkeydown={(e) => onForgetKey(e, id)}
      onclick={() => confirmForget(id)}>
      {t("phones.forget")}
    </button>
  </div>
{/snippet}

<div class="panel">
  <header class="sticky-head">
    <button class="icon-btn" aria-label={t("app.back")} title={t("app.back")} onclick={onback}><ArrowLeft size={20} /></button>
    <h1 tabindex="-1">{t("phones.title")}</h1>
  </header>

  {#if snap.devices.length > 0 || offline.length > 0 || missingPicked !== null}
    <section class="section">
      <h2>{t("phones.list")}</h2>
      <div class="card list" role="radiogroup" aria-label={t("phones.list")} bind:this={listEl}>
        {#each snap.devices as d, i (d.serial)}
          {@const wifiPhone = remembered.get(d.serial)}
          <div class="row phone-item">
            <div class="phone">
              <button
                class="pick"
                role="radio"
                bind:this={phoneButtons[i]}
                aria-checked={d.serial === current}
                tabindex={i === activePhoneTab ? 0 : -1}
                disabled={d.state !== "device"}
                onkeydown={(e) => onPhoneKey(e, i)}
                onclick={() => api.selectPhone(d.serial)}>
                {#if d.wifi}<Wifi size={18} />{:else}<Usb size={18} />{/if}
                <span class="row-text">
                  <span class="name">{phoneName(d)}</span>
                  <span class="row-hint">{connectionHint(d)}</span>
                </span>
                {#if d.serial === current}<Check size={18} class="check" />{/if}
              </button>
              {#if wifiPhone}
                <button
                  class="icon-btn small"
                  data-testid="forget-phone"
                  data-forget-id={wifiPhone.id}
                  aria-expanded={confirmingId === wifiPhone.id}
                  title={t("phones.forget")}
                  aria-label={`${t("phones.forget")}: ${phoneName(d)}`}
                  onclick={() => toggleForget(wifiPhone.id)}><Trash2 size={16} /></button>
              {/if}
            </div>
            {#if wifiPhone && confirmingId === wifiPhone.id}
              {@render forgetBar(wifiPhone.id, phoneName(d))}
            {/if}
          </div>
        {/each}
        {#each offline as p (p.id)}
          <div class="row phone-item">
            <div class="phone">
              <div class="pick off">
                <WifiOff size={18} />
                <span class="row-text">
                  <span class="name">{p.name ?? p.id}</span>
                  <span class="row-hint">{t(p.plain ? "phones.offline.plain" : "phones.offline")}</span>
                </span>
                {#if p.picked}<Check size={18} class="check" />{/if}
              </div>
              <button
                class="icon-btn small"
                data-testid="forget-phone"
                data-forget-id={p.id}
                aria-expanded={confirmingId === p.id}
                title={t("phones.forget")}
                aria-label={`${t("phones.forget")}: ${p.name ?? p.id}`}
                onclick={() => toggleForget(p.id)}><Trash2 size={16} /></button>
            </div>
            {#if confirmingId === p.id}
              {@render forgetBar(p.id, p.name ?? p.id)}
            {/if}
          </div>
        {/each}
        {#if missingPicked}
          <div class="row phone-item">
            <div class="phone">
              <div class="pick off">
                {#if missingPicked.wifi}<WifiOff size={18} />{:else}<Usb size={18} />{/if}
                <span class="row-text">
                  <span class="name">{missingPicked.name}</span>
                  <span class="row-hint">{t(missingPicked.wifi ? "status.waitingPicked.hint" : "phones.offline.usb")}</span>
                </span>
                <Check size={18} class="check" />
              </div>
            </div>
          </div>
        {/if}
      </div>
      {#if snap.settings.phone !== null || snap.devices.filter((d) => d.state === "device").length > 1}
        <button class="auto" aria-pressed={snap.settings.phone === null} onclick={() => api.selectPhone(null)}>
          {t("phones.auto")}
        </button>
      {/if}
      {#if snap.wifiPhones.length > 0}<p class="row-hint note">{t("phones.forget.note")}</p>{/if}
    </section>
  {/if}

  <section class="section" bind:this={wifiSection}>
    <h2>{t("wifi.add")}</h2>
    <div data-testid="wifi-method">
      <Segmented
        label={t("wifi.add")}
        value={method}
        onchange={choose}
        options={[
          { value: "qr", label: t("wifi.method.qr") },
          { value: "code", label: t("wifi.method.code") },
          { value: "cable", label: t("wifi.method.cable") },
        ]} />
    </div>

    <div class="card body">
      {#if method === "qr"}
        <p>{t("wifi.qr.steps")}</p>
        {#if !qrStarted}
          <button class="btn accent qr-cta" type="button" data-testid="show-qr" onclick={startQr}>{t("wifi.qr.show")}</button>
        {:else if qrSvg && !qrExpired}
          <div class="qr" role="img" aria-label={t("wifi.method.qr")}>{@html qrSvg}</div>
          <p class="wait"><LoaderCircle size={16} class="spin" />{t("wifi.qr.waiting")}</p>
        {:else if qrExpired}
          {#if !error && !done}<p class="wait">{t("wifi.err.qrTimeout")}</p>{/if}
          <button class="btn" type="button" onclick={startQr}>{t("wifi.qr.new")}</button>
        {:else}
          <p class="wait"><LoaderCircle size={16} class="spin" />{t("wifi.qr.waiting")}</p>
        {/if}
      {:else if method === "code"}
        <p>{t("wifi.code.steps")}</p>
        <form novalidate onsubmit={submitCode}>
          <label>
            <span>{t("wifi.code.label")}</span>
            <input
              class="code"
              inputmode="numeric"
              autocomplete="off"
              maxlength="7"
              placeholder="123456"
              aria-invalid={codeInvalid ? "true" : undefined}
              aria-describedby={codeInvalid && error ? "wifi-code-error" : undefined}
              bind:this={codeInput}
              bind:value={code}
              oninput={() => {
                if (codeInvalid) {
                  codeInvalid = false;
                  error = null;
                }
              }} />
          </label>
          <label>
            <span>{t("wifi.code.address")}</span>
            <input
              autocomplete="off"
              spellcheck="false"
              placeholder="192.168.1.20:41234"
              aria-invalid={pairAddressInvalid ? "true" : undefined}
              aria-describedby={pairAddressInvalid && error ? "wifi-code-error" : "wifi-pair-addr-hint"}
              bind:this={pairAddressInput}
              bind:value={pairAddress}
              oninput={() => {
                if (pairAddressInvalid) {
                  pairAddressInvalid = false;
                  error = null;
                }
              }} />
            <span id="wifi-pair-addr-hint" class="row-hint">{t("wifi.code.address.hint")}</span>
          </label>
          <button class="btn accent" type="submit" disabled={busy}>
            {#if busy}<LoaderCircle size={18} class="spin" />{t("wifi.pairing")}{:else}{t("wifi.pair")}{/if}
          </button>
        </form>
      {:else}
        <p>{t("wifi.cable.steps")}</p>
        <p class="warning"><ShieldAlert size={16} />{t("wifi.cable.warning")}</p>
        <button class="btn accent" type="button" disabled={busy || !usbPhone || pickUsbFirst} onclick={() => run(api.wifiFromCable)}>
          {#if busy}<LoaderCircle size={18} class="spin" />{/if}
          {t("wifi.cable.go")}
        </button>
        {#if pickUsbFirst}
          <p class="row-hint">{t("wifi.err.pickPhone")}</p>
        {:else if !usbPhone}
          <p class="row-hint">{t("wifi.err.noUsbPhone")}</p>
        {/if}
      {/if}

      {#if error}
        <p id="wifi-code-error" class="error" role="alert"><CircleAlert size={16} />{error}</p>
      {:else if done}
        <p class="done" role="status"><Check size={16} />{done}</p>
      {/if}
    </div>
  </section>

  <details class="section more" bind:open={addressOpen}>
    <summary>{t("wifi.address.title")}</summary>
    <form class="card body" novalidate onsubmit={submitAddress}>
      <p id="wifi-address-hint" class="row-hint">{t("wifi.address.hint")}</p>
      <input
        autocomplete="off"
        spellcheck="false"
        placeholder="192.168.1.20:37215"
        aria-label={t("wifi.address.title")}
        aria-invalid={addressInvalid ? "true" : undefined}
        aria-describedby={addressInvalid && addressError ? "wifi-address-error" : "wifi-address-hint"}
        bind:this={addressInput}
        bind:value={address}
        oninput={() => {
          if (addressInvalid) {
            addressInvalid = false;
            addressError = null;
          }
        }} />
      <button class="btn" type="submit" disabled={busy}>{t("wifi.connect")}</button>
      {#if addressError}
        <p id="wifi-address-error" class="error" role="alert"><CircleAlert size={16} />{addressError}</p>
      {/if}
    </form>
  </details>

  <details class="section more">
    <summary>{t("wifi.tips")}</summary>
    <div class="card body">
      <ul class="tips">
        <li>{t("wifi.tip.network")}</li>
        <li>{t("wifi.tip.always")}</li>
        <li>{t("wifi.tip.guest")}</li>
        <li>{t("wifi.tip.hotspot")}</li>
        <li>{t("wifi.tip.vpn")}</li>
        {#if snap.os === "windows"}<li>{t("wifi.tip.firewall")}</li>{/if}
      </ul>
    </div>
  </details>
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
  .phone-item {
    flex-direction: column;
    align-items: stretch;
    gap: 0;
    min-height: 0;
    padding: 0;
  }
  .phone {
    display: flex;
    align-items: center;
    padding: 0 6px 0 0;
    gap: 4px;
  }
  .forget-bar {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
    padding: 0 10px 10px;
  }
  .btn.small {
    min-height: 30px;
    padding: 4px 10px;
    font-size: 13px;
    font-weight: 400;
  }
  .btn.danger {
    border-color: var(--error);
    background: var(--error-soft);
    color: var(--error);
    font-weight: 600;
  }
  .pick {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    min-height: 48px;
    padding: 4px 8px 4px 12px;
    border: 0;
    border-radius: 7px;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
    transition:
      scale 160ms var(--ease-out),
      background-color var(--dur-fast) var(--ease-out);
  }
  button.pick:not(:disabled):active {
    scale: var(--press-scale);
  }
  .pick:disabled,
  .pick.off {
    cursor: default;
    color: var(--text-2);
  }
  .pick .row-text {
    flex: 1;
  }
  .name {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .pick :global(.check) {
    color: var(--accent-text);
  }
  .icon-btn.small {
    width: 32px;
    height: 32px;
  }
  .auto {
    align-self: flex-start;
    padding: 2px 4px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--accent-text);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    transition: scale 160ms var(--ease-out);
  }
  .auto:not([aria-pressed="true"]):active {
    scale: var(--press-scale);
  }
  .note {
    margin: 0 2px;
    text-wrap: pretty;
  }
  .auto[aria-pressed="true"] {
    color: var(--text-2);
    cursor: default;
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
  }
  .body p {
    margin: 0;
    text-wrap: pretty;
  }
  .qr-cta {
    padding: 8px 14px;
    text-align: center;
    text-wrap: balance;
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  label > span:first-child {
    font-size: 12px;
    color: var(--text-2);
  }
  input {
    min-height: 32px;
    padding: 0 10px;
    border: 1px solid var(--control-border);
    border-bottom-color: var(--control-stroke-strong);
    border-radius: 4px;
    background: var(--control);
    color: var(--text);
  }
  input:focus {
    border-bottom-color: var(--accent);
    box-shadow: inset 0 -1px 0 var(--accent);
  }
  input[aria-invalid="true"] {
    border-color: var(--error);
  }
  input[aria-invalid="true"]:focus {
    border-bottom-color: var(--error);
    box-shadow: inset 0 -1px 0 var(--error);
  }
  input.code {
    font-size: 18px;
    letter-spacing: 0.2em;
    font-variant-numeric: tabular-nums;
  }
  .qr {
    align-self: center;
    width: 200px;
    padding: 8px;
    border-radius: 8px;
    /* Scanners want dark on light, whatever the theme. */
    background: #ffffff;
    color: #000000;
  }
  .qr :global(svg) {
    display: block;
    width: 100%;
    height: auto;
  }
  .wait,
  .warning,
  .error,
  .done {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 13px;
  }
  .wait {
    color: var(--text-2);
  }
  .warning {
    padding: 8px 10px;
    border-radius: 6px;
    background: var(--warn-soft);
  }
  .error {
    color: var(--error);
  }
  .done {
    color: var(--ok);
  }
  .wait :global(svg),
  .warning :global(svg),
  .error :global(svg),
  .done :global(svg) {
    margin-top: 2px;
  }
  .more summary {
    margin: 0 2px;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }
  .more[open] summary {
    margin-bottom: 8px;
  }
  .tips {
    margin: 0;
    padding-inline-start: 18px;
    font-size: 12px;
    color: var(--text-2);
    display: flex;
    flex-direction: column;
    gap: 4px;
    text-wrap: pretty;
  }
  @media (hover: hover) {
    button.pick:hover:not(:disabled) {
      background: var(--control-hover);
    }
    .btn.danger:hover:not(:disabled) {
      background: color-mix(in srgb, var(--error) 18%, transparent);
    }
    .auto:hover:not([aria-pressed="true"]) {
      text-decoration: underline;
    }
  }
</style>
