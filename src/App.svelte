<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import { followAppearance } from "./lib/appearance";
  import { clearBlocker, copyBlocker, stopBlocker, swapBlocker, translateBlocker } from "./lib/blockers";
  import {
    AUTO,
    DEFAULT_PRIORITIES,
    detectionLabel,
    promptLanguages,
    sourceOptions,
    targetOptions,
  } from "./lib/languages";
  import {
    copyText,
    type DoubleCopy,
    launchClipboard,
    onDoubleCopy,
    onLaunchedAgain,
    pasteClipboard,
  } from "./lib/clipboard";
  import { allowsContextMenu } from "./lib/contextmenu";
  import { t, type Told } from "./lib/display-language.svelte";
  import { type EarlierUnit, earlierCountLabel, earlierUnits, translatedAgain } from "./lib/earlier";
  import { formatOptions } from "./lib/formats";
  import { type HistoryEntry, restore } from "./lib/history";
  import { settingsIndicator } from "./lib/indicator";
  import CmdQNoticeModal from "./CmdQNoticeModal.svelte";
  import EarlierModal from "./EarlierModal.svelte";
  import HistoryModal from "./HistoryModal.svelte";
  import {
    listModels,
    loadSettings,
    onOpenSettings,
    onSettingsChanged,
    onSettingsClosed,
    onSettingsSaved,
    openSettingsWindow,
    platform,
    priorities,
    type Settings,
    turnOffCmdQNotice,
  } from "./lib/settings";
  import {
    isCloseWindowShortcut,
    isCopyTranslationShortcut,
    isOpenSettingsShortcut,
    isTranslateShortcut,
  } from "./lib/shortcuts";
  import {
    DEFAULT_UNTRANSLATED_KEYS,
    detectFormat,
    detectLanguage,
    type Format,
    retranslate,
    stopTranslation,
    translate as translateText,
  } from "./lib/translate";
  import { announce } from "./lib/ui/announce";
  import Button from "./lib/ui/Button.svelte";
  import IconButton from "./lib/ui/IconButton.svelte";
  import Panel from "./lib/ui/Panel.svelte";
  import Select from "./lib/ui/Select.svelte";
  import TextArea from "./lib/ui/TextArea.svelte";
  import Toast from "./lib/ui/Toast.svelte";
  import { checkForUpdate, type UpdateState, updateWords, watchUpdate } from "./lib/update";

  let source = $state("");
  let target = $state("");
  let sourceLanguage = $state(AUTO);
  let targetLanguage = $state(AUTO);
  /** The format selector's choice: AUTO, or the Format to read the source as (doc-1 §7.2). */
  let sourceFormat = $state(AUTO);
  let translating = $state(false);
  /** Why the last translation, paste or copy could not be made, shown until the next one starts. */
  let failure = $state<Told | null>(null);
  /**
   * Whether 起動時のクリップボード翻訳 left the clipboard unread because macOS would have asked the
   * user (doc-1 §6.3); the empty source pane then says how to let the app read it.
   */
  let launchUnread = $state(false);
  let toast: Toast;
  /** The language the text in the translation pane is in, or null when it is not known. */
  let translatedInto = $state<string | null>(null);
  /** The parts of the translation on the screen that 翻訳メモリ gave (doc-1 §9), and what to name it by. */
  let earlier = $state<{ id: number; units: EarlierUnit[] } | null>(null);
  let earlierOpen = $state(false);
  /** The number of the part being translated again. */
  let retranslating = $state<number | null>(null);
  let earlierFailure = $state<Told | null>(null);
  /** Counts translations, so pieces and results of one that was stopped no longer reach the screen. */
  let current = 0;
  /**
   * The source language detected last (null for doc-1 §6.1's 判定なし), or null before the first
   * detection: shown only once there is one, so typing the first letters does not flash 「判定: 不明」.
   */
  let detection = $state<{ language: string | null } | null>(null);
  /** Counts detections, so an answer that arrives after a newer one was asked for is dropped. */
  let detecting = 0;
  /**
   * The format detected last from a source that is not blank. Detected whichever format is chosen,
   * so 自動 in the selector's list says what it would read the source as.
   */
  let formatDetection = $state<Format | null>(null);
  /** Counts format detections, as `detecting` does language ones. */
  let detectingFormat = 0;

  /** The language of the source text, as chosen or detected; undefined while neither tells. */
  let sourceTextLanguage = $derived(
    sourceLanguage === AUTO ? (detection?.language ?? undefined) : sourceLanguage,
  );

  // Long enough that a word typed at speed is detected once, short enough to read as immediate.
  const DETECT_DELAY_MS = 200;

  /** The settings in effect (TASK-21), or null while they are read or when they could not be. */
  let settings = $state<Settings | null>(null);
  // Translating waits for this, so 起動時のクリップボード翻訳 already uses the saved priorities. Settings that
  // cannot be read leave the defaults in place; the settings screen says why when it is opened.
  const settingsRead = loadSettings().then(
    (loaded) => {
      settings = loaded.settings;
    },
    () => {},
  );

  $effect(() => {
    const text = source;
    if (sourceLanguage !== AUTO || text.trim() === "") {
      return;
    }
    const id = ++detecting;
    const timer = setTimeout(async () => {
      try {
        const language = await detectLanguage(text);
        if (id === detecting) {
          detection = { language };
        }
      } catch {
        // The label keeps the last answer; translating detects again and reports its own failure.
      }
    }, DETECT_DELAY_MS);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    const text = source;
    if (text.trim() === "") {
      return;
    }
    const id = ++detectingFormat;
    const timer = setTimeout(async () => {
      try {
        const format = await detectFormat(text);
        if (id === detectingFormat) {
          formatDetection = format;
        }
      } catch {
        // The selector keeps the last answer; translating detects again and reports its own failure.
      }
    }, DETECT_DELAY_MS);
    return () => clearTimeout(timer);
  });

  async function translate() {
    const id = ++current;
    translating = true;
    failure = null;
    target = "";
    forgetEarlier();
    const text = source;
    const sourceSelected = sourceLanguage;
    const targetSelected = targetLanguage;
    const formatSelected = sourceFormat;
    try {
      await settingsRead;
      // Read again rather than taken from the notice, so a GGUF put in the directory by hand
      // counts at once.
      await checkModels();
      if (id !== current) {
        return;
      }
      if (modelMissing) {
        // Says where to fetch one, which the engine's own "no GGUF" would not.
        fail(() => t().main.noModel);
        return;
      }
      // Detected again from the text being translated, not taken from the labels, whose detection
      // may still be waiting out its delay.
      const [detected, format] = await Promise.all([
        sourceSelected === AUTO ? detectLanguage(text) : null,
        formatSelected === AUTO ? detectFormat(text) : (formatSelected as Format),
      ]);
      if (id !== current) {
        return;
      }
      if (sourceSelected === AUTO) {
        ++detecting;
        detection = { language: detected };
      }
      if (formatSelected === AUTO) {
        ++detectingFormat;
        formatDetection = format;
      }
      const request = {
        text,
        format,
        untranslatedKeys: settings?.untranslatedKeys ?? DEFAULT_UNTRANSLATED_KEYS,
        ...promptLanguages(
          sourceSelected,
          targetSelected,
          detected,
          settings === null ? DEFAULT_PRIORITIES : priorities(settings),
        ),
      };
      translatedInto = request.target;
      const translated = await translateText(request, (text) => {
        if (id === current) {
          target = text;
        }
      });
      if (id === current && translated.id !== null && translated.reused.length > 0) {
        earlier = { id: translated.id, units: earlierUnits(translated.reused) };
      }
    } catch (error) {
      if (id === current) {
        // The busy display goes first, then the failure is told (snz-design doc-8 §5.8).
        translating = false;
        fail(() => t().main.translateFailed(`${error}`));
      }
    } finally {
      if (id === current) {
        translating = false;
      }
    }
  }

  function fail(words: Told) {
    failure = words;
    announce(words());
  }

  function failEarlier(words: Told) {
    earlierFailure = words;
    announce(words());
  }

  function forgetEarlier() {
    earlier = null;
    earlierOpen = false;
    earlierFailure = null;
    retranslating = null;
  }

  // doc-1 §9: a translation like any other to the buttons, so 停止 stops it and nothing else runs
  // beside it.
  async function retranslateEarlier(unit: EarlierUnit) {
    if (earlier === null || translating) {
      return;
    }
    const id = ++current;
    translating = true;
    retranslating = unit.unit;
    earlierFailure = null;
    try {
      const result = await retranslate(earlier.id, unit.unit);
      if (id !== current || earlier === null) {
        return;
      }
      if (result.outcome === "done") {
        target = result.translation;
        earlier.units = translatedAgain(earlier.units, unit.unit, result.unit);
        announce(
          result.unit === unit.translation ? t().earlier.announceSame : t().earlier.announceChanged(result.unit),
        );
      } else if (result.outcome === "incomplete") {
        failEarlier(() => t().earlier.incomplete);
      }
    } catch (error) {
      if (id === current) {
        failEarlier(() => t().earlier.failed(`${error}`));
      }
    } finally {
      if (id === current) {
        translating = false;
        retranslating = null;
      }
    }
  }

  // The screen is back at rest at once, even while the engine is still loading: the translation
  // that was waiting for it sees the stop and sends nothing.
  function stop() {
    current += 1;
    translating = false;
    retranslating = null;
    void stopTranslation();
    announce(t().main.stopped);
  }

  // doc-1 §6.3, at launch and at every launch after it while the app runs (§5).
  async function translateClipboard() {
    let found: Awaited<ReturnType<typeof launchClipboard>>;
    try {
      found = await launchClipboard();
    } catch {
      // Nothing was asked for; the user brings the text in another way.
      return;
    }
    launchUnread = found.kind === "not-allowed";
    if (found.kind === "text") {
      source = found.text;
      void translate();
    }
  }

  // doc-1 §14: at launch, and at every launch after it while the app runs, since the app may stay
  // open for days. The app asks at most once a day and only when the settings allow it; a check
  // that fails says nothing, since no network is the normal case (R1).
  function checkUpdateQuietly() {
    checkForUpdate(false).catch(() => {});
  }

  let update = $state<UpdateState>({ phase: "none" });
  $effect(() => watchUpdate((state) => (update = state)));

  // Told when the offer appears and when it fails, as the notice on the main screen told them before
  // it moved into the settings (TASK-42): the mark on the settings button is not read until reached.
  let toldUpdate: string | null = null;
  $effect(() => {
    const words = update.phase === "available" || update.phase === "failed" ? updateWords(update) : null;
    // Told apart by the state rather than by the words, which also change with the display language.
    const telling = words === null ? null : JSON.stringify(update);
    if (words !== null && telling !== toldUpdate) {
      announce(t().main.updateFromSettings(words));
    }
    toldUpdate = telling;
  });

  // doc-1 §6.5: translated even when it is the text translated last, since the user asked for it.
  function translateDoubleCopy(copy: DoubleCopy) {
    if (copy.kind === "not-allowed") {
      fail(() => t().main.doubleCopyNotAllowed);
      return;
    }
    source = copy.text;
    void translate();
  }

  onMount(() => {
    void translateClipboard();
    checkUpdateQuietly();
    const stopLaunches = onLaunchedAgain(() => {
      void translateClipboard();
      checkUpdateQuietly();
    });
    const stopCopies = onDoubleCopy(translateDoubleCopy);
    const stopSettings = onOpenSettings(openSettings);
    // doc-1 §8.5: the settings window saves through Rust, which tells every window what is in effect.
    const stopSettingsChanges = onSettingsChanged((changed) => (settings = changed));
    const stopSaves = onSettingsSaved(() => toast.show(() => t().main.settingsSaved));
    // The settings window can fetch a model too.
    const stopSettingsClosed = onSettingsClosed(() => void checkModels());
    const stopAppearance = followAppearance();
    // Captured, so Cmd+Q and Ctrl+, are seen before a modal, which keeps every key from the screen
    // behind it: Cmd+W and Cmd+, are menu items, which act over a modal too.
    window.addEventListener("keydown", onCloseWindowKey, { capture: true });
    window.addEventListener("keydown", onOpenSettingsKey, { capture: true });
    return () => {
      stopLaunches();
      stopCopies();
      stopSettings();
      stopSettingsChanges();
      stopSaves();
      stopSettingsClosed();
      stopAppearance();
      window.removeEventListener("keydown", onCloseWindowKey, { capture: true });
      window.removeEventListener("keydown", onOpenSettingsKey, { capture: true });
    };
  });

  /** Only macOS gives Cmd+Q to the window (doc-1 §5.1); false until the OS is read. */
  let macos = false;
  /** Off macOS the screen takes Ctrl+, itself, having no menu to take it (doc-1 §8.1); false until the OS is read. */
  let windows = false;
  platform().then(
    (os) => {
      macos = os === "macos";
      windows = os === "windows";
    },
    () => {},
  );

  let cmdQNoticeOpen = $state(false);

  // doc-1 §5.1: Cmd+Q closes the window as Cmd+W does. The notice comes first only while 常駐 is on:
  // with it off the app ends, which needs no telling (2026-12-20 owner decision).
  function onCloseWindowKey(event: KeyboardEvent) {
    if (!macos || !isCloseWindowShortcut(event)) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    if (cmdQNoticeOpen) {
      return;
    }
    if (settings?.runInBackground && settings.cmdQNotice) {
      cmdQNoticeOpen = true;
      return;
    }
    closeWindow();
  }

  function closeCmdQNotice(hideFromNow: boolean) {
    cmdQNoticeOpen = false;
    if (hideFromNow) {
      if (settings !== null) {
        settings = { ...settings, cmdQNotice: false };
      }
      // Off for this launch even when it cannot be saved; the window is closing, so there is no one to tell.
      turnOffCmdQNotice().catch((error) => console.error(`could not save the Cmd+Q notice setting: ${error}`));
    }
    closeWindow();
  }

  /** Closes the window as its close button does, so 常駐 decides whether the app ends (doc-1 §5.1). */
  function closeWindow() {
    getCurrentWindow()
      .close()
      .catch((error) => console.error(`could not close the window: ${error}`));
  }

  function onContextmenu(event: MouseEvent) {
    if (!allowsContextMenu(event.target as Element | null)) {
      event.preventDefault();
    }
  }

  function onKeydown(event: KeyboardEvent) {
    if (isCopyTranslationShortcut(event)) {
      event.preventDefault();
      const reason = copyBlocker(target, "translation");
      if (reason !== null) {
        announce(reason);
        return;
      }
      void copyTarget();
      return;
    }
    if (!isTranslateShortcut(event)) {
      return;
    }
    event.preventDefault();
    if (translating) {
      return;
    }
    const reason = translateBlocker(source);
    if (reason !== null) {
      announce(reason);
      return;
    }
    void translate();
  }

  // doc-1 §6.2: the selectors trade values as they are, 自動 for 自動, and the translation becomes
  // the source.
  function swap() {
    const sourceWas = sourceTextLanguage ?? null;
    [sourceLanguage, targetLanguage] = [targetLanguage, sourceLanguage];
    [source, target] = [target, source];
    translatedInto = sourceWas;
    forgetEarlier();
    announce(t().main.swapped);
  }

  // Replaces the source without translating it (2026-11-07 owner decision): the user may still
  // want to edit it or pick the languages first.
  async function paste() {
    const text = await pasteClipboard().catch(() => null);
    if (text === null || text === "") {
      fail(() => t().main.nothingToPaste);
      return;
    }
    failure = null;
    source = text;
  }

  async function copy(text: string, what: "source" | "translation") {
    try {
      await copyText(text);
    } catch (error) {
      // A failure is a situation, not the operation's result: told where failures are, not in a toast (doc-9 §6.5).
      fail(() =>
        what === "source" ? t().main.sourceCopyFailed(`${error}`) : t().main.translationCopyFailed(`${error}`),
      );
      return;
    }
    toast.show(() => (what === "source" ? t().main.sourceCopied : t().main.translationCopied));
  }

  const copySource = () => copy(source, "source");
  const copyTarget = () => copy(target, "translation");

  function clearSource() {
    source = "";
    announce(t().main.sourceCleared);
  }

  let historyOpen = $state(false);

  // doc-1 §9. A translation still running is stopped first: what it would write is no longer what the
  // screen is about.
  function pickFromHistory(entry: HistoryEntry) {
    const stopped = translating;
    if (stopped) {
      current += 1;
      translating = false;
      void stopTranslation();
    }
    const restored = restore(entry);
    source = restored.source;
    target = restored.target;
    translatedInto = entry.targetLang;
    forgetEarlier();
    sourceLanguage = restored.sourceLanguage;
    targetLanguage = restored.targetLanguage;
    failure = null;
    historyOpen = false;
    announce(stopped ? t().main.stoppedAndRestored : t().main.restored);
  }

  // doc-1 §8.5: in a window of its own, one at a time; one already open comes to the front, its draft
  // untouched. Not under the Cmd+Q notice, which would be left behind the settings window while the
  // window it belongs to is closing anyway.
  function openSettings() {
    if (cmdQNoticeOpen) {
      return;
    }
    openSettingsWindow().catch((error) => {
      fail(() => t().main.openSettingsFailed(`${error}`));
    });
  }

  function onOpenSettingsKey(event: KeyboardEvent) {
    if (!windows || !isOpenSettingsShortcut(event)) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    openSettings();
  }

  /**
   * Whether the models directory holds no GGUF, so the settings button is marked (doc-1 §10.4);
   * false once it has one, or when it could not be read (translating then says why).
   */
  let modelMissing = $state(false);

  let indicator = $derived(settingsIndicator(modelMissing, update));

  async function checkModels() {
    try {
      const listed = await listModels();
      modelMissing = listed.models.length === 0;
    } catch {
      modelMissing = false;
    }
  }

  void checkModels();
</script>

<svelte:window onkeydown={onKeydown} oncontextmenu={onContextmenu} />

<!-- Out of sight: the window's title bar already shows the name, but the page keeps a top-level
     heading above the panes' own. -->
<h1 class="visually-hidden">tiny-translator</h1>

<main>
  <div class="panes">
    <Panel heading={t().main.source}>
      {#snippet lead()}
        <Select label={t().main.sourceLanguage} labelHidden options={sourceOptions()} bind:value={sourceLanguage} />
      {/snippet}
      {#snippet actions()}
        <IconButton icon="clipboard-paste" label={t().main.pasteIntoSource} onpress={paste} />
        <IconButton
          icon="copy"
          label={t().main.copySource}
          disabledReason={copyBlocker(source, "source")}
          onpress={copySource}
        />
        <IconButton icon="x" label={t().main.clearSource} disabledReason={clearBlocker(source)} onpress={clearSource} />
      {/snippet}
      {#snippet children(headingId)}
        <div class="field">
          <TextArea
            bind:value={source}
            labelledby={headingId}
            placeholder={t().main.sourcePlaceholder}
            lang={sourceTextLanguage}
          />
          {#if launchUnread && source === ""}
            <p class="launch-hint">{t().main.launchHint}</p>
          {/if}
          <div class="source-reading">
            <Select
              label={t().main.format}
              options={formatOptions(source.trim() === "" ? null : formatDetection)}
              bind:value={sourceFormat}
            />
            {#if sourceLanguage === AUTO && source.trim() !== "" && detection !== null}
              <p class="detection">{detectionLabel(detection.language)}</p>
            {/if}
          </div>
        </div>
      {/snippet}
    </Panel>
    <Panel heading={t().main.translation}>
      {#snippet lead()}
        <Select label={t().main.targetLanguage} labelHidden options={targetOptions()} bind:value={targetLanguage} />
      {/snippet}
      {#snippet actions()}
        <IconButton
          icon="copy"
          label={t().main.copyTranslation}
          disabledReason={copyBlocker(target, "translation")}
          onpress={copyTarget}
        />
        <IconButton
          icon="arrow-left-right"
          label={t().main.swap}
          disabledReason={swapBlocker(translating)}
          onpress={swap}
        />
      {/snippet}
      {#snippet children(headingId)}
        <div class="field">
          <TextArea
            bind:value={target}
            labelledby={headingId}
            placeholder={t().main.translationPlaceholder}
            lang={translatedInto ?? undefined}
            readonly
          />
          {#if earlier !== null}
            <div class="earlier">
              <p class="detection">{earlierCountLabel(earlier.units)}</p>
              <Button label={t().earlier.review} context={t().earlier.heading} onpress={() => (earlierOpen = true)} />
            </div>
          {/if}
        </div>
      {/snippet}
    </Panel>
  </div>

  <div class="actions">
    <div class="tools">
      <IconButton icon="history" label={t().main.history} onpress={() => (historyOpen = true)} />
      <IconButton icon="settings" label={t().main.settings} {indicator} onpress={openSettings} />
    </div>
    {#if failure !== null}
      <p class="failure">{failure()}</p>
    {/if}
    <div class="run">
      <Button label={t().main.stop} disabledReason={stopBlocker(translating)} onpress={stop} />
      <Button
        label={t().main.translate}
        busyLabel={t().main.translating}
        variant="primary"
        busy={translating}
        disabledReason={translateBlocker(source)}
        onpress={translate}
      />
    </div>
  </div>
</main>

{#if historyOpen}
  <HistoryModal onpick={pickFromHistory} onclose={() => (historyOpen = false)} notify={(words) => toast.show(words)} />
{/if}

{#if earlierOpen && earlier !== null}
  <EarlierModal
    units={earlier.units}
    running={retranslating}
    failure={earlierFailure?.() ?? null}
    sourceLang={sourceTextLanguage}
    targetLang={translatedInto ?? undefined}
    onretranslate={retranslateEarlier}
    onclose={() => (earlierOpen = false)}
  />
{/if}

{#if cmdQNoticeOpen}
  <CmdQNoticeModal onclose={closeCmdQNotice} />
{/if}

<Toast bind:this={toast} />

<style lang="scss">
  main {
    // The pane layout follows the room main has, not the window, so the rule stays right if a side
    // area (the history list, say) ever shares the window.
    container: main / inline-size;
    // Positioned for the labels out of sight inside it, as the settings window's body is: they would
    // make the page itself scroll past main's end.
    position: relative;
    display: grid;
    // The panes may not shrink below their own minimum; when the window is shorter than that, main
    // scrolls instead of the panes overlapping the translate button.
    grid-template-rows: minmax(min-content, 1fr) auto;
    gap: var(--snz-space-md);
    block-size: 100vh;
    box-sizing: border-box;
    padding: var(--snz-space-md);
    overflow-y: auto;
  }

  .panes {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--snz-space-md);
    min-block-size: 0;
  }

  // doc-1 §8.1: how the source is read — its format and language — sits under it, inside the pane, and
  // so do the parts of the translation that 翻訳メモリ gave.
  .field {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    min-block-size: 0;
  }

  .source-reading,
  .earlier,
  .launch-hint {
    padding: var(--snz-space-xs) var(--snz-space-md);
    border-block-start: var(--snz-border-line) solid var(--snz-line-divider);
  }

  .source-reading,
  .earlier {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--snz-space-xs) var(--snz-space-md);
  }

  .detection,
  .launch-hint {
    margin: 0;
    font-size: var(--snz-font-size-small);
    color: var(--snz-fg-muted);
  }

  // doc-1 §8.1: the tools that open another screen at the start, the translation's own at the end,
  // and between them why the last translation, paste or copy could not be made.
  .actions {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    grid-template-areas: "tools failure run";
    align-items: center;
    gap: var(--snz-space-sm);
  }

  .tools,
  .run {
    display: flex;
    align-items: center;
    gap: var(--snz-space-sm);
  }

  .tools {
    grid-area: tools;
    gap: var(--snz-space-xs);
  }

  .run {
    grid-area: run;
  }

  // Told in words, not colour alone (snz-design doc-8 §5.8); the buttons keep their places at the ends.
  .failure {
    grid-area: failure;
    margin: 0;
    color: var(--snz-danger);
    overflow-wrap: anywhere;
  }

  // doc-1 §8.1: on a narrow window the source and the translation stack.
  @container main (inline-size < 40rem) {
    .panes {
      grid-template-columns: minmax(0, 1fr);
      // Stacked, each pane keeps room for its heading and a couple of lines (TextArea has no floor).
      grid-template-rows: repeat(2, minmax(8rem, 1fr));
    }

    // Too little room between the buttons for a sentence: the failure takes a line of its own,
    // right above them (2026-12-08 owner decision).
    .actions {
      grid-template-areas:
        "failure failure failure"
        "tools . run";
    }
  }
</style>
