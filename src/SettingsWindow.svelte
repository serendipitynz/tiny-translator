<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount, tick } from "svelte";
  import {
    type Appearance,
    appearanceNotice,
    applyAppearance,
    appearanceToStore,
    familyOptions,
    modeOptions,
    readAppearance,
    type StoredAppearance,
    tellAppearanceChanged,
    writeAppearance,
  } from "./lib/appearance";
  import { allowsContextMenu } from "./lib/contextmenu";
  import { t, type Told } from "./lib/display-language.svelte";
  import { type EngineStatus, watchEngine } from "./lib/engine";
  import { languageOptions } from "./lib/languages";
  import {
    displayLanguageOptions,
    engineMemory,
    engineStateLabel,
    type FileState,
    fileNotice,
    followCmdQNotice,
    idleReleaseOptions,
    keysFromText,
    keysToText,
    languageNotice,
    listModels,
    loadSettings,
    type Models,
    modelOptions,
    onSettingsChanged,
    platform,
    priorities,
    sameSettings,
    saveBlocker,
    saveSettings,
    type Settings,
    sizeLabel,
    tellSettingsSaved,
  } from "./lib/settings";
  import { isCloseWindowShortcut } from "./lib/shortcuts";
  import { startupDescriptions } from "./lib/startup-descriptions";
  import { announce } from "./lib/ui/announce";
  import Button from "./lib/ui/Button.svelte";
  import Checkbox from "./lib/ui/Checkbox.svelte";
  import Modal from "./lib/ui/Modal.svelte";
  import Notice from "./lib/ui/Notice.svelte";
  import Panel from "./lib/ui/Panel.svelte";
  import Select from "./lib/ui/Select.svelte";
  import TextArea from "./lib/ui/TextArea.svelte";
  import Toast from "./lib/ui/Toast.svelte";
  import { checkForUpdate, type CheckResult, checkWords, type UpdateState, watchUpdate } from "./lib/update";
  import LicenceModal from "./LicenceModal.svelte";
  import ModelFetchModal from "./ModelFetchModal.svelte";
  import UpdateNotice from "./UpdateNotice.svelte";

  // doc-1 §8.5 (TASK-47): the settings screen has a window of its own, so translating goes on in the
  // main window while it is open. The main window hears of a save from Rust (`settings-changed`).

  // How often the memory 目安 is read while the engine runs: often enough to follow a load, which
  // takes a few seconds (doc-1 §4.5), without running `ps` all the time.
  const MEMORY_POLL_MS = 2000;

  /** The settings in effect, which the draft is compared with; null until they are read. */
  let saved = $state<Settings | null>(null);
  let file = $state<FileState>({ state: "read" });
  /** Why the settings could not be read; the form is not drawn without them. */
  let loadFailure = $state<Told | null>(null);
  /** The stored languages as read, for saying which of them the selectors do not list. */
  let storedLanguages = $state<Settings | null>(null);

  let firstLanguage = $state("");
  let secondLanguage = $state("");
  let idleRelease = $state("10");
  let launchClipboard = $state(true);
  let keysText = $state("");
  let translationMemory = $state(true);
  let updateCheck = $state(true);
  let runInBackground = $state(false);
  let doubleCopy = $state(false);
  let hideDockIcon = $state(false);
  let cmdQNotice = $state(true);
  let displayLanguage = $state("auto");

  /**
   * Only macOS has a Dock to take the icon out of while 常駐 hides the window, and a Cmd+Q that closes
   * the window (doc-1 §5.1).
   */
  let macos = $state(false);
  // Awaited before the form is drawn, so macOS never shows the Windows descriptions while the OS is
  // still being read (TASK-48).
  const osRead = platform().then(
    (os) => (macos = os === "macos"),
    () => {},
  );
  let descriptions = $derived(startupDescriptions(macos));

  /** Follows the Cmd+Q notice's 今後表示しない, chosen in the main window while this one is open (doc-1 §5.1). */
  function followSettings(inEffect: Settings) {
    if (saved === null) {
      return;
    }
    const followed = followCmdQNotice(saved, cmdQNotice, inEffect.cmdQNotice);
    if (followed.saved !== saved) {
      saved = followed.saved;
      cmdQNotice = followed.draft;
    }
  }

  let models = $state<Models | null>(null);
  let modelsFailure = $state<Told | null>(null);
  /** The model selector's value; "" until the list has been read. */
  let modelValue = $state("");
  /** What the selector showed when the list arrived: left there, the saved choice stays as it was (null included). */
  let modelShown = "";

  // Read here, at open, rather than handed in: what index.html drew may differ from what is stored only
  // in the cases doc-7 §5 names, and those are what the notices below say.
  const initialAppearance = readStorage();
  let storedAppearance = $state<StoredAppearance>(initialAppearance);
  let family = $state(initialAppearance.appearance.family);
  let mode = $state(initialAppearance.appearance.mode);
  /** The appearance drawn now, which the draft is compared with. */
  let shownAppearance = $state<Appearance>(initialAppearance.appearance);
  /** Whether the appearance drawn now could not be stored, so the next save tries it again. */
  let appearanceUnstored = $state(false);

  let engine = $state<EngineStatus | null>(null);
  let memory = $state<number | null>(null);

  let saving = $state(false);
  let saveFailure = $state<Told | null>(null);
  let confirmingDiscard = $state(false);
  let sections: HTMLElement;
  let fileNoticeDismissed = $state(false);
  let appearanceNoticeDismissed = $state(false);

  function readStorage(): StoredAppearance {
    try {
      return readAppearance(window.localStorage);
    } catch {
      // Reaching localStorage at all can throw where storage is blocked.
      return readAppearance({
        getItem: () => {
          throw new Error("unreadable");
        },
      });
    }
  }

  async function load() {
    try {
      const [loaded] = await Promise.all([loadSettings(), osRead]);
      storedLanguages = loaded.settings;
      // Seeded with the priorities translations actually use, so the selectors never show a code they lack.
      const used = priorities(loaded.settings);
      const settings = { ...loaded.settings, firstLanguage: used.first, secondLanguage: used.second };
      saved = settings;
      file = loaded.file;
      firstLanguage = settings.firstLanguage;
      secondLanguage = settings.secondLanguage;
      idleRelease = String(settings.idleReleaseMinutes);
      launchClipboard = settings.launchClipboard;
      keysText = keysToText(settings.untranslatedKeys);
      translationMemory = settings.translationMemory;
      updateCheck = settings.updateCheck;
      runInBackground = settings.runInBackground;
      doubleCopy = settings.doubleCopy;
      hideDockIcon = settings.hideDockIcon;
      cmdQNotice = settings.cmdQNotice;
      displayLanguage = settings.displayLanguage;
    } catch (error) {
      loadFailure = () => t().settings.loadFailed(`${error}`);
      return;
    }
    await readModels();
  }

  async function readModels() {
    try {
      const listed = await listModels();
      const first = models === null;
      models = listed;
      modelsFailure = null;
      // A list read again after a fetch leaves the selector as the user set it, unless it had
      // nothing to show.
      if (first || modelValue === "") {
        modelShown = saved?.model ?? listed.chosen ?? "";
        modelValue = modelShown;
      }
    } catch (error) {
      modelsFailure = () => t().settings.modelsFailed(`${error}`);
    }
  }

  void load();

  let fetchOpen = $state(false);
  /** Whether the model fetch is running, which closing the window would leave with no one to stop it. */
  let fetching = $state(false);
  let licenceOpen = $state(false);
  let toast: Toast;

  /** The running version, so the user can tell an update arrived; null until it is read. */
  let version = $state<string | null>(null);
  getVersion().then(
    (read) => (version = read),
    () => {},
  );

  let update = $state<UpdateState>({ phase: "none" });
  $effect(() => watchUpdate((state) => (update = state)));

  let checking = $state(false);
  /** What the last 今すぐ確認 found, when the update notice does not say it. */
  let checkResult = $state<CheckResult | null>(null);
  let checkFailure = $state<Told | null>(null);
  let checkResultWords = $derived(checkResult === null ? null : checkWords(checkResult));

  // doc-1 §14: asked whenever pressed, whatever the setting and however recently the app asked.
  async function checkNow() {
    checking = true;
    checkResult = null;
    checkFailure = null;
    try {
      checkResult = await checkForUpdate(true);
      const words = checkWords(checkResult);
      if (words !== null) {
        announce(words);
      }
    } catch (error) {
      checkFailure = () => t().settings.checkFailed(`${error}`);
      announce(checkFailure());
    } finally {
      checking = false;
    }
  }

  let checkBlocker = $derived(
    update.phase === "downloading" || update.phase === "installing" ? t().settings.checkWhileUpdating : null,
  );

  $effect(() => watchEngine((status) => (engine = status)));

  $effect(() => {
    if (engine === null || engine.state === "stopped") {
      memory = null;
      return;
    }
    let live = true;
    const read = () =>
      engineMemory()
        .then((bytes) => {
          if (live) {
            memory = bytes;
          }
        })
        .catch(() => {
          // The 目安 keeps its last reading; the next poll tries again.
        });
    void read();
    const timer = setInterval(read, MEMORY_POLL_MS);
    return () => {
      live = false;
      clearInterval(timer);
    };
  });

  /** The model as it would be saved: the saved choice (null meaning the default) unless another was picked. */
  let model = $derived(saved === null || modelValue === modelShown ? (saved?.model ?? null) : modelValue);

  let pending = $derived<Settings | null>(
    saved === null
      ? null
      : {
          firstLanguage,
          secondLanguage,
          idleReleaseMinutes: Number(idleRelease),
          model,
          launchClipboard,
          untranslatedKeys: keysFromText(keysText),
          translationMemory,
          updateCheck,
          runInBackground,
          doubleCopy,
          hideDockIcon,
          cmdQNotice,
          displayLanguage,
        },
  );
  let appearance = $derived<Appearance>({ family, mode });
  let appearanceChanged = $derived(family !== shownAppearance.family || mode !== shownAppearance.mode);
  let dirty = $derived(saved !== null && pending !== null && (!sameSettings(pending, saved) || appearanceChanged));

  let blocker = $derived(
    pending === null
      ? loadFailure === null
        ? t().settings.loading
        : t().settings.loadFailedShort
      : saveBlocker(pending),
  );

  let fileWords = $derived(fileNoticeDismissed ? null : fileNotice(file));
  let appearanceWords = $derived(appearanceNoticeDismissed ? null : appearanceNotice(storedAppearance));
  let unlistedLanguages = $derived(storedLanguages === null ? null : languageNotice(storedLanguages));
  let missingModel = $derived(
    models !== null && saved?.model != null && !models.models.some((listed) => listed.name === saved?.model)
      ? saved.model
      : null,
  );

  async function save() {
    if (pending === null || blocker !== null) {
      return;
    }
    const settings = pending;
    const chosen = appearance;
    saving = true;
    saveFailure = null;
    const failures: Told[] = [];
    try {
      await saveSettings(settings);
      file = { state: "read" };
    } catch (error) {
      failures.push(() => t().settings.saveFailed(`${error}`));
    }
    if (appearanceToStore(chosen, shownAppearance, appearanceUnstored)) {
      // Drawn whether or not it is stored: the user chose a scheme, not a save (doc-7 §5.3).
      applyAppearance(chosen);
      tellAppearanceChanged(chosen).catch((error) =>
        console.error(`could not draw the colour scheme in the main window: ${error}`),
      );
      let stored = false;
      try {
        stored = writeAppearance(window.localStorage, chosen);
      } catch {
        stored = false;
      }
      appearanceUnstored = !stored;
      if (stored) {
        storedAppearance = { appearance: chosen, state: "read", stored: { ...chosen } };
      } else {
        failures.push(() => t().settings.appearanceSaveFailed);
      }
      shownAppearance = chosen;
    }
    // In effect either way, so it is what an unsaved change is measured against from here.
    saved = settings;
    modelShown = modelValue;
    storedLanguages = settings;
    saving = false;
    if (failures.length === 0) {
      // Told in the main window, which is what remains once this one closes (2026-12-21 owner decision).
      tellSettingsSaved().catch((error) => console.error(`could not tell the main window of the save: ${error}`));
      closeWindow();
      return;
    }
    // doc-9 §6.6: a failed run leaves the window open with what was chosen, and says so in it.
    saveFailure = () => failures.map((words) => words()).join(" ");
    announce(saveFailure());
    // Shown at the top of the body, which the press on 保存 below may have scrolled out of view; the
    // focus stays where it is (doc-8 §5.8).
    await tick();
    sections.scrollIntoView({ block: "start" });
  }

  // doc-9 §5.7: every way of closing — the window's close button, Cmd+W, Cmd+Q, Escape, キャンセル — goes
  // through the same question when there is something unsaved to lose. Closing with the main window is
  // not asked here: Rust hides or destroys this window with it (doc-1 §8.5).
  function requestClose() {
    if (saving) {
      announce(t().settings.closeWhileSaving);
      return;
    }
    if (fetching) {
      announce(t().settings.closeWhileFetching);
      return;
    }
    if (dirty) {
      confirmingDiscard = true;
      return;
    }
    closeWindow();
  }

  /** Closes this window without asking again: destroyed, not closed, which would come back to `requestClose`. */
  function closeWindow() {
    getCurrentWindow()
      .destroy()
      .catch((error) => console.error(`could not close the settings window: ${error}`));
  }

  onMount(() => {
    let stopClose: (() => void) | null = null;
    let unmounted = false;
    // Every close request is held and decided by requestClose, so a press of the close button meets the
    // same question as キャンセル.
    getCurrentWindow()
      .onCloseRequested((event) => {
        event.preventDefault();
        requestClose();
      })
      .then((stop) => {
        if (unmounted) {
          stop();
          return;
        }
        stopClose = stop;
      });
    const stopSettings = onSettingsChanged(followSettings);
    // Captured, as in the main window: Cmd+Q closes this window as Cmd+W does (doc-1 §5.1), over a
    // modal too, which keeps every other key to itself.
    window.addEventListener("keydown", onCloseWindowKey, { capture: true });
    return () => {
      unmounted = true;
      stopClose?.();
      stopSettings();
      window.removeEventListener("keydown", onCloseWindowKey, { capture: true });
    };
  });

  function onCloseWindowKey(event: KeyboardEvent) {
    if (!macos || !isCloseWindowShortcut(event)) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    requestClose();
  }

  // A modal open over the form takes Escape itself and keeps it from reaching here.
  function onKeydown(event: KeyboardEvent) {
    if (event.key !== "Escape" || event.isComposing || event.keyCode === 229) {
      return;
    }
    event.preventDefault();
    requestClose();
  }

  function onContextmenu(event: MouseEvent) {
    if (!allowsContextMenu(event.target as Element | null)) {
      event.preventDefault();
    }
  }

  function engineLine(status: EngineStatus | null, bytes: number | null): string {
    if (status === null) {
      return t().settings.engineReading;
    }
    const state = engineStateLabel(status.state);
    if (status.state === "stopped") {
      return t().settings.engineStopped(state);
    }
    return t().settings.engineRunning(state, bytes === null ? null : sizeLabel(bytes));
  }
</script>

<svelte:window onkeydown={onKeydown} oncontextmenu={onContextmenu} />

<!-- Out of sight: the window's title bar already says 設定, but the page keeps a top-level heading
     above the panels' own. -->
<h1 class="visually-hidden">{t().settings.heading}</h1>

<main>
  <div class="body">
    <div class="sections" bind:this={sections}>
      {#if loadFailure !== null}
        <Notice level="failure" words={loadFailure()} />
      {/if}
      {#if saveFailure !== null}
        <Notice level="failure" words={saveFailure()} />
      {/if}
      {#if fileWords !== null}
        <Notice
          level={fileWords.level}
          words={fileWords.words}
          ondismiss={fileWords.level === "info" ? () => (fileNoticeDismissed = true) : undefined}
        />
      {/if}

      {#if saved !== null}
        <Panel heading={t().settings.direction}>
          {#snippet children()}
            <div class="fields">
              {#if unlistedLanguages !== null}
                <Notice level="info" words={unlistedLanguages} />
              {/if}
              <Select label={t().settings.firstLanguage} options={languageOptions()} bind:value={firstLanguage} />
              <Select label={t().settings.secondLanguage} options={languageOptions()} bind:value={secondLanguage} />
              <p class="hint">{t().settings.directionHint}</p>
            </div>
          {/snippet}
        </Panel>

        <Panel heading={t().settings.engine}>
          {#snippet children()}
            <div class="fields">
              <!-- doc-1 §4.5: polite, so a load finishing while the user is elsewhere in the form is still heard. -->
              <p class="engine" aria-live="polite">{engineLine(engine, memory)}</p>
              {#if engine?.error}
                <Notice level="degraded" words={t().settings.engineFailed(engine.error)} />
              {/if}
              {#if modelsFailure !== null}
                <Notice level="failure" words={modelsFailure()} />
              {:else if models !== null && models.models.length === 0}
                <Notice level="degraded" words={t().settings.noModel(models.dir)} />
              {:else if models !== null}
                {#if missingModel !== null}
                  <Notice level="info" words={t().settings.missingModel(missingModel, models.chosen)} />
                {/if}
                <Select
                  label={t().settings.model}
                  options={modelOptions(models.models, missingModel)}
                  bind:value={modelValue}
                />
                <p class="hint">{t().settings.modelHint(models.dir)}</p>
              {/if}
              {#if models !== null}
                <Button label={t().settings.getModel} onpress={() => (fetchOpen = true)} />
              {/if}
              <Select
                label={t().settings.idleRelease}
                options={idleReleaseOptions(Number(idleRelease))}
                bind:value={idleRelease}
              />
              <p class="hint">{t().settings.idleReleaseHint}</p>
            </div>
          {/snippet}
        </Panel>

        <Panel heading={t().settings.translationMemory}>
          {#snippet children()}
            <div class="fields">
              <Checkbox
                label={t().settings.reuse}
                description={t().settings.reuseDescription}
                bind:checked={translationMemory}
              />
            </div>
          {/snippet}
        </Panel>

        <Panel heading={t().settings.startup}>
          {#snippet children()}
            <div class="fields">
              <Checkbox
                label={t().settings.launchClipboard}
                description={t().settings.launchClipboardDescription}
                bind:checked={launchClipboard}
              />
              <Checkbox
                label={t().settings.doubleCopy}
                description={descriptions.doubleCopy}
                bind:checked={doubleCopy}
              />
              <Checkbox
                label={t().settings.runInBackground}
                description={descriptions.runInBackground}
                bind:checked={runInBackground}
              />
              {#if macos && runInBackground}
                <Checkbox
                  label={t().settings.hideDockIcon}
                  description={t().settings.hideDockIconDescription}
                  bind:checked={hideDockIcon}
                />
                <Checkbox
                  label={t().settings.cmdQNotice}
                  description={t().settings.cmdQNoticeDescription}
                  bind:checked={cmdQNotice}
                />
              {/if}
            </div>
          {/snippet}
        </Panel>

        <Panel heading={t().settings.untranslatedKeys}>
          {#snippet children(headingId)}
            <div class="keys">
              <TextArea
                bind:value={keysText}
                labelledby={headingId}
                placeholder={t().settings.untranslatedKeysPlaceholder}
              />
            </div>
          {/snippet}
        </Panel>
        <p class="hint keys-hint">{t().settings.untranslatedKeysHint}</p>

        <Panel heading={t().settings.updates}>
          {#snippet children()}
            <div class="fields">
              {#if version !== null}
                <p class="version">{t().settings.version(version)}</p>
              {/if}
              {#if update.phase !== "none"}
                <div class="update-state"><UpdateNotice state={update} /></div>
              {/if}
              <Checkbox
                label={t().settings.updateCheck}
                description={t().settings.updateCheckDescription}
                bind:checked={updateCheck}
              />
              {#if checkFailure !== null}
                <Notice level="failure" words={checkFailure()} />
              {/if}
              <div class="check">
                <Button
                  label={t().settings.checkNow}
                  busyLabel={t().settings.checking}
                  busy={checking}
                  disabledReason={checkBlocker}
                  onpress={checkNow}
                />
                {#if checkResultWords !== null}
                  <p class="hint">{checkResultWords}</p>
                {/if}
              </div>
            </div>
          {/snippet}
        </Panel>

        <Panel heading={t().settings.displayLanguage}>
          {#snippet children()}
            <div class="fields">
              <Select
                label={t().settings.displayLanguage}
                labelHidden
                options={displayLanguageOptions()}
                bind:value={displayLanguage}
              />
            </div>
          {/snippet}
        </Panel>
      {/if}

      <!-- doc-9 §7: the panel 外観 holds the two axes and what doc-7 §5 says about them. Both families
           carry both sides, so the mode never narrows and the group needs no 説明域 here. -->
      <Panel heading={t().settings.appearance}>
        {#snippet children()}
          <div class="fields">
            {#if appearanceWords !== null}
              <Notice
                level={appearanceWords.level}
                words={appearanceWords.words}
                ondismiss={appearanceWords.level === "info" ? () => (appearanceNoticeDismissed = true) : undefined}
              />
            {/if}
            <Select label={t().settings.colorFamily} options={familyOptions()} bind:value={family} />
            <Select label={t().settings.colorMode} options={modeOptions()} bind:value={mode} />
          </div>
        {/snippet}
      </Panel>

      <!-- doc-1 §10.3's D1 and D2: last in the settings, which the settings button always reaches, and drawn
           whether or not the settings could be read. -->
      <Panel heading={t().settings.licence}>
        {#snippet children()}
          <div class="fields">
            <p class="built-with">Built with PLaMo</p>
            <p class="hint">{t().settings.licenceBody}</p>
            <Button label={t().settings.showLicence} onpress={() => (licenceOpen = true)} />
          </div>
        {/snippet}
      </Panel>
    </div>
  </div>

  <!-- doc-9 §6.6's 操作域, kept from the modal: at the end, cancel first, then the operation that runs. -->
  <footer class="actions">
    <Button label={t().cancel} disabledReason={saving ? t().settings.cancelWhileSaving : null} onpress={requestClose} />
    <Button
      label={t().settings.save}
      busyLabel={t().settings.saving}
      variant="primary"
      busy={saving}
      disabledReason={blocker}
      onpress={save}
    />
  </footer>
</main>

{#if fetchOpen}
  <ModelFetchModal
    onrunning={(running) => (fetching = running)}
    onfetched={() => {
      fetchOpen = false;
      void readModels();
    }}
    onclose={() => (fetchOpen = false)}
    notify={(words) => toast.show(words)}
  />
{/if}

{#if licenceOpen}
  <LicenceModal onclose={() => (licenceOpen = false)} />
{/if}

{#if confirmingDiscard}
  <Modal heading={t().settings.discardHeading} onclose={() => (confirmingDiscard = false)}>
    <p class="confirm">{t().settings.discardBody}</p>
    {#snippet actions()}
      <!-- doc-9 §5.7: the default is to stay, so the focus starts there. -->
      <Button label={t().settings.keepEditing} autofocus onpress={() => (confirmingDiscard = false)} />
      <Button label={t().settings.discard} variant="danger" onpress={closeWindow} />
    {/snippet}
  </Modal>
{/if}

<Toast bind:this={toast} />

<style lang="scss">
  // doc-9 §6.6, as the modal laid it out: only the body scrolls, so the actions stay in reach on a
  // short window.
  main {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    block-size: 100vh;
    color: var(--snz-fg);
    background: var(--snz-surface);
  }

  // Positioned, so a label out of sight inside it scrolls with it: placed against the page instead, the
  // label makes the page itself scroll, down to a blank screen.
  .body {
    position: relative;
    min-block-size: 0;
    padding: var(--snz-space-md);
    overflow: auto;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--snz-space-sm);
    padding: var(--snz-space-sm) var(--snz-space-md);
    border-block-start: var(--snz-border-line) solid var(--snz-line-divider);
  }

  // A column of flex rather than a grid: WebKit keeps a grid's rows at the height they had while the
  // window was wider, and the panels, which clip, would lose the lines that wrapped since.
  .sections {
    display: flex;
    flex-direction: column;
    gap: var(--snz-space-md);
  }

  .fields {
    display: grid;
    justify-items: start;
    gap: var(--snz-space-sm);
    padding: var(--snz-space-sm) var(--snz-space-md);

    // A notice spans the panel, not the width of its words.
    > :global(.notice) {
      justify-self: stretch;
    }
  }

  .keys {
    block-size: 6rem;
  }

  .update-state {
    justify-self: stretch;
  }

  .check {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--snz-space-sm);
  }

  .hint,
  .engine,
  .version,
  .built-with,
  .confirm {
    margin: 0;
  }

  .built-with {
    font-weight: var(--snz-font-weight-semibold);
  }

  .hint {
    font-size: var(--snz-font-size-small);
    color: var(--snz-fg-muted);
  }

  // Under its panel rather than inside it: the field fills the panel's body (TextArea).
  .keys-hint {
    margin-block-start: calc(-1 * var(--snz-space-sm));
  }
</style>
