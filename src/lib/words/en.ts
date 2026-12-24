import type { Words } from "./ja";

const counted = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;

const quoted = (words: readonly string[]) => words.map((word) => `“${word}”`).join(" and ");

/** The app's words in English. American spelling, as macOS and Windows use in theirs. */
export const en: Words = {
  close: "Close",
  cancel: "Cancel",

  languages: {
    ja: "Japanese",
    en: "English",
    "zh-hans": "Chinese (Simplified)",
    "zh-hant": "Chinese (Traditional)",
    ko: "Korean",
    az: "Azerbaijani",
    ar: "Arabic",
    hy: "Armenian",
    it: "Italian",
    id: "Indonesian",
    uz: "Uzbek",
    ur: "Urdu",
    et: "Estonian",
    nl: "Dutch",
    kk: "Kazakh",
    ca: "Catalan",
    gu: "Gujarati",
    km: "Khmer",
    hr: "Croatian",
    jv: "Javanese",
    ka: "Georgian",
    si: "Sinhala",
    es: "Spanish",
    sk: "Slovak",
    sl: "Slovenian",
    sw: "Swahili",
    ceb: "Cebuano",
    sr: "Serbian",
    th: "Thai",
    tl: "Tagalog",
    ta: "Tamil",
    te: "Telugu",
    de: "German",
    ne: "Nepali",
    eu: "Basque",
    hu: "Hungarian",
    pa: "Punjabi",
    hi: "Hindi",
    fr: "French",
    bg: "Bulgarian",
    vi: "Vietnamese",
    he: "Hebrew",
    be: "Belarusian",
    fa: "Persian",
    bn: "Bengali",
    pl: "Polish",
    mr: "Marathi",
    ml: "Malayalam",
    ms: "Malay",
    my: "Burmese",
    lv: "Latvian",
    lt: "Lithuanian",
    ru: "Russian",
  },
  chinese: "Chinese",
  autoSource: "Auto-detect",
  autoTarget: "Auto (by priority)",
  detected: (language) => `Detected: ${language ?? "unknown"}`,

  formatText: "Plain text",
  autoFormat: (detected) => (detected === null ? "Auto" : `Auto (${detected})`),

  main: {
    source: "Source",
    translation: "Translation",
    sourceLanguage: "Translate from",
    targetLanguage: "Translate into",
    format: "Format",
    pasteIntoSource: "Paste into the source",
    copySource: "Copy the source",
    clearSource: "Clear the source",
    copyTranslation: "Copy the translation",
    swap: "Swap the source and the translation",
    sourcePlaceholder: "Enter text to translate",
    translationPlaceholder: "The translation appears here",
    launchHint:
      "To translate the clipboard when the app starts, allow tiny-translator in System Settings → Privacy & Security → Paste from Other Apps. If it is not listed there, press the paste button once and answer the prompt, and it will be. You can also paste with ⌘V.",
    doubleCopyNotAllowed:
      "To translate text you copy twice, allow tiny-translator in System Settings → Privacy & Security → Paste from Other Apps. If it is not listed there, press the paste button once and answer the prompt, and it will be.",
    history: "Translation history",
    settings: "Settings",
    stop: "Stop",
    translate: "Translate",
    translating: "Translating…",
    noModel: "There is no model to translate with. Get one in Settings",
    translateFailed: (reason) => `Could not translate: ${reason}`,
    stopped: "Translation stopped",
    settingsSaved: "Settings saved",
    swapped: "Swapped the source and the translation",
    nothingToPaste: "There is no text on the clipboard to paste",
    sourceCopied: "Copied the source",
    translationCopied: "Copied the translation",
    sourceCopyFailed: (reason) => `Could not copy the source: ${reason}`,
    translationCopyFailed: (reason) => `Could not copy the translation: ${reason}`,
    sourceCleared: "Cleared the source",
    restored: "Restored from the translation history",
    stoppedAndRestored: "Stopped translating and restored from the translation history",
    openSettingsFailed: (reason) => `Could not open Settings: ${reason}`,
    updateFromSettings: (update) => `${update} See Settings.`,
  },

  blockers: {
    emptySource: "There is no source text to translate",
    noSourceToCopy: "There is no source text to copy",
    noTranslationToCopy: "There is no translation to copy",
    sourceAlreadyEmpty: "The source is already empty",
    notTranslating: "Nothing is being translated",
    swapWhileTranslating: "You cannot swap while translating",
  },

  indicator: {
    noModel: "There is no model to translate with. You can get one in Settings",
    updateAvailable: (version) => `Version ${version} is available. You can update in Settings`,
    updating: (version) => `Updating to version ${version}`,
    updateFailed: (version) => `Could not update to version ${version}. See Settings for details`,
    join: (words) => words.join(". "),
  },

  earlier: {
    heading: "Earlier translations",
    count: (count) => `Earlier translations: ${count}`,
    countWithAgain: (count, again) => `Earlier translations: ${count} (${again} translated again)`,
    review: "Review",
    hint: "Text that the same model translated before was given its translation from the translation history. If one does not fit the text around it, you can have it translated again. The new translation is saved to the history too and is used from then on.",
    retranslate: "Translate again",
    retranslating: "Translating…",
    otherRunning: "Another part is being translated again",
    changed: "Translated again",
    same: "Translated again, with the same result",
    announceSame: "The translation came out the same",
    announceChanged: (translation) => `Translated again: ${translation}`,
    incomplete: "The model could not finish, so the earlier translation was kept",
    failed: (reason) => `Could not translate it again: ${reason}`,
  },

  history: {
    heading: "Translation history",
    listLabel: "Saved translations",
    search: "Search",
    clearSearch: "Clear the search",
    loading: "Loading…",
    loadFailed: (reason) => `Could not load the translation history: ${reason}`,
    columns: { savedAt: "Date", languages: "Languages", source: "Source", translation: "Translation" },
    count: (count) => counted(count, "translation", "translations"),
    countOf: (count, total) => `${count} of ${counted(total, "translation", "translations")}`,
    undetermined: "Undetermined",
    empty: "There are no translations yet. Each one is saved here when it finishes.",
    nothingFound: (terms) => `No translation contains ${quoted(terms)}.`,
    delete: (savedAt) => `Delete the translation of ${savedAt}`,
    deleted: "Deleted the translation",
    deleteFailed: (reason) => `Could not delete the translation: ${reason}`,
    clear: "Delete all",
    nothingToClear: "There are no translations to delete",
    confirmHeading: "Delete the whole translation history?",
    confirm: (total, filtered) =>
      `This deletes ${
        total === null ? "every saved translation" : total === 1 ? "the 1 saved translation" : `all ${total} saved translations`
      }${
        filtered ? ", not only the ones your search found" : ""
      }. Deleted translations cannot be restored and are no longer reused as earlier translations.`,
    clearAll: "Delete all",
    clearing: "Deleting…",
    cancelWhileClearing: "You cannot cancel until the deletion finishes",
    closeWhileClearing: "You cannot close this until the deletion finishes",
    cleared: "Deleted the whole translation history",
    clearFailed: (reason) => `Could not delete the translation history: ${reason}`,
  },

  cmdQNotice: {
    heading: "The app keeps running",
    body: "To quit the app, press Option+Cmd+Q or choose “Quit” in its Dock menu.",
    hideFromNow: "Do not show this again",
  },

  settings: {
    heading: "Settings",
    loading: "Loading the settings",
    loadFailedShort: "The settings could not be loaded",
    loadFailed: (reason) => `Could not load the settings: ${reason}`,
    save: "Save",
    saving: "Saving…",
    saveFailed: (reason) =>
      `Could not save the settings. The ones you chose are in effect until you quit the app. (${reason})`,
    appearanceSaveFailed: "Could not save the colors. The ones you chose are shown until you quit the app.",
    closeWhileSaving: "You cannot close this until the settings are saved",
    cancelWhileSaving: "You cannot cancel until the settings are saved",
    closeWhileFetching: "To close this, stop getting the model first",
    discardHeading: "Discard your changes?",
    discardBody: "Your changes to the settings are not saved yet. If you discard them, the settings stay as they were.",
    keepEditing: "Keep editing",
    discard: "Discard and close",

    fileMoved: (path) =>
      `The settings file could not be read, so the app started with the default settings. The unreadable file was moved to ${path}.`,
    fileUnmovable: (reason) =>
      `The settings file could not be read, nor moved to another name. To avoid overwriting it, changes you make here are not saved and last only until you quit the app. (${reason})`,
    fileNewer:
      "The settings file was saved by a newer version of the app. To keep that version’s settings, changes you make here are not saved and last only until you quit the app.",

    direction: "Translation direction",
    firstLanguage: "First-priority language",
    secondLanguage: "Second-priority language",
    directionHint:
      "With “Auto (by priority)” as the language to translate into, text in the first-priority language is translated into the second-priority language, and all other text into the first-priority language.",
    samePriorities: "Choose different languages for the first and second priority",
    unlistedLanguages: (codes) =>
      `The saved priority ${codes.length === 1 ? "language" : "languages"} ${quoted(codes)} cannot be chosen here. The default languages are used instead.`,

    engine: "Translation engine",
    engineReading: "Reading the status",
    engineStates: { stopped: "Stopped", loading: "Loading", ready: "Ready" },
    engineStopped: (state) => `Status: ${state} (using no memory)`,
    engineRunning: (state, memory) =>
      memory === null ? `Status: ${state}` : `Status: ${state} – Memory in use: ${memory}`,
    engineFailed: (reason) => `Could not start the translation engine: ${reason}`,
    size: (amount) => `~${amount}`,
    modelsFailed: (reason) => `Could not read the list of models: ${reason}`,
    noModel: (dir) => `There is no model (GGUF file). Get one, or put one in ${dir}, and the next translation uses it.`,
    missingModel: (missing, used) =>
      `The saved model “${missing}” was not found, so ${used ?? "the default model"} is used instead.`,
    model: "Model",
    modelNotFound: (name) => `${name} (not found)`,
    modelHint: (dir) =>
      `Lists the GGUF files in ${dir}. The size in parentheses is roughly the memory the model takes once loaded. When you save, the translation engine loads the model you chose.`,
    getModel: "Get a model",
    idleRelease: "Release memory after",
    idleReleaseHint:
      "When this much time has passed since the last translation, the translation engine quits and gives back its memory. The next translation starts it again.",
    minutes: (minutes) => counted(minutes, "minute", "minutes"),
    neverRelease: "Never",
    byDefault: (label) => `${label} (default)`,

    translationMemory: "Translation memory",
    reuse: "Reuse earlier translations",
    reuseDescription:
      "Text that the same model translated before gets its translation from the translation history. This is faster and keeps the wording consistent. The number of reused parts is shown under the translation, and you can have each one translated again. Translations you deleted from the history are not reused.",

    startup: "Starting and quitting",
    startupMacos: {
      doubleCopy:
        "Select text in any app and press Cmd+C twice quickly: the window comes to the front and translates that text. To use this after closing the window, let the app keep running in the background.",
      runInBackground:
        "Closing the window does not quit the app; only the translation engine quits, giving back its memory. Click the Dock icon to open the window again. To quit the app, press Option+Cmd+Q or choose “Quit” in its Dock menu.",
    },
    startupWindows: {
      doubleCopy:
        "Select text in any app and press Ctrl+C twice quickly: the window comes to the front and translates that text. To use this after closing the window, let the app keep running in the background.",
      runInBackground:
        "Closing the window does not exit the app; only the translation engine exits, giving back its memory. Click the icon in the notification area to open the window again. To exit the app, choose “Exit” in that icon’s menu.",
    },
    launchClipboard: "Translate the clipboard at startup",
    launchClipboardDescription:
      "When you start the app, or open it again while it is running, the text on the clipboard is put in the source and translated.",
    doubleCopy: "Translate when you copy twice",
    runInBackground: "Keep running in the background when the window is closed",
    hideDockIcon: "Hide the Dock icon while running in the background",
    hideDockIconDescription:
      "While the window is closed, the app has no icon in the Dock or the menu bar. To open the window again, open the app from Finder or Spotlight, or copy text twice to translate it. To quit, open the window again and press Option+Cmd+Q.",
    cmdQNotice: "Show a reminder when you press Cmd+Q",
    cmdQNoticeDescription: "Cmd+Q closes the window, as Cmd+W does. The reminder tells you how to quit the app.",

    untranslatedKeys: "Keys to leave untranslated",
    untranslatedKeysPlaceholder: "One per line (for example, id)",
    untranslatedKeysHint:
      "When JSON, ARB or .strings is translated, the values of the keys named here are left as they are. A key matches at any depth if its whole name is the same, and if its value is an array or an object, everything inside is left too.",

    updates: "Updates",
    version: (version) => `This version: ${version}`,
    updateCheck: "Check for new versions automatically",
    updateCheckDescription:
      "At startup, at most once a day, the app asks GitHub for information about new versions. The text you translate and your settings are not sent. If there is a new version, the app tells you, and you choose whether to update.",
    checkNow: "Check now",
    checking: "Checking…",
    checkWhileUpdating: "You cannot check until the update finishes",
    checkFailed: (reason) => `Could not check for a new version: ${reason}`,
    upToDate: "You have the latest version",

    displayLanguage: "Display language",
    followOs: "Match the OS",

    appearance: "Appearance",
    colorFamily: "Color theme",
    colorFamilies: { standard: "Standard", solarized: "Solarized" },
    colorMode: "Light or dark",
    colorModes: { light: "Light", dark: "Dark", auto: "Match the OS" },
    appearanceUnreadable:
      "The place where the colors are saved cannot be read. The colors you choose here may not be kept the next time the app starts.",
    appearanceUnrecorded: (lacking, family, mode) =>
      `This version does not have the saved color choice ${quoted(lacking)}. “${family}” and “${mode}” are shown instead. The saved choice is kept until you choose colors again and save.`,

    licence: "License",
    licenceBody:
      "PLaMo 3 Translate, the model that translates, is provided by Preferred Networks under the PLaMo Community License.",
    showLicence: "Show the license",
  },

  update: {
    available: (version) => `Version ${version} is available. Updating restarts the app.`,
    downloading: (version) => `Downloading version ${version}`,
    installing: (version) => `Installing version ${version}. The app restarts when it is done.`,
    failed: (version, reason) =>
      `Could not update to version ${version}. You can keep using the current version. (${reason})`,
    install: "Update and restart",
    retry: "Try again",
  },

  model: {
    heading: "Get a model",
    model: "Model",
    catalogLoading: "Loading the models you can get",
    catalogFailedShort: "The models you can get could not be loaded",
    catalogFailed: (reason) => `Could not load the models you can get: ${reason}`,
    noneLeft: "There are no more models to get",
    agreeFirst: "Agree to the license to get the model",
    allPresent: (dir) => `Every model you can get is already in ${dir}.`,
    sizeNotes: { "0.8B": "uses less memory", "2B": "default", "8B": "for machines with 8 GB of VRAM" },
    sizeWithNote: (size, note) => `${size} – ${note}`,
    from: (repo, dir) =>
      `Downloads from ${repo} on Hugging Face, checks the SHA-256, and puts the file in ${dir}. After that, translating does not use the network.`,
    resume: (readout) => `Continues from the ${readout} downloaded last time.`,
    agree: "I agree to the PLaMo Community License",
    agreeDescription:
      "This includes that you are 18 or older or have reached the age of legal capacity in your country of residence, or otherwise that your legal guardian or legal representative has consented (Article 2).",
    get: "Get",
    getting: "Getting…",
    stop: "Stop",
    closeWhileRunning: "To close this, stop the download first",
    running: (size, repo) =>
      `Getting the ${size} model from ${repo} on Hugging Face. If you press “Stop”, the next download continues from there.`,
    fetching: "Downloading the model",
    verifying: "Checking the SHA-256",
    failed: (reason) => `Could not get the model: ${reason}`,
    cancelled: "Stopped the download. The next one continues from there",
    done: (size) => `The ${size} model is ready to use`,
  },

  licence: {
    heading: "License",
    termsHeading: "What you must observe",
    termsLead:
      "PLaMo 3 Translate, the model that translates, is provided by Preferred Networks under the PLaMo Community License. These are its main conditions for you as the user. The full text below is what counts.",
    terms: [
      "To use it for commercial purposes, which include use within an organization and developing products or services, you must first register on PFN’s registration page yourself. If your or your affiliated company’s revenue or sales in the most recent fiscal year exceed 1 billion yen, registering is not enough and you need a separate commercial license (Article 3 (3)). Personal and academic use are not commercial (Article 1 (10)).",
      "If you publish translations as all or a substantial part of a book, a paper or another standalone long-form publication, state in it that PLaMo was used for the translation, for example on the copyright page, in the acknowledgments or at the end (Article 5 (2)).",
      "If you give translations to others or make them public, indicate, in a way the recipients can recognize, that this agreement applies to any model trained on them (Article 5 (4)).",
      "Do not use translations as the sole basis for important decisions, such as legal, medical or financial ones or assessments of people (Article 7 (2)).",
    ],
    language: "Language",
    revised: "Revised on November 9, 2026. This is the text in the same commit as the models you can get.",
  },

  notice: {
    failure: "Failure",
    degraded: "Some features are unavailable",
    info: "Information",
    dismiss: "Dismiss this notice",
  },
  dismissToast: "Dismiss this message",
};
