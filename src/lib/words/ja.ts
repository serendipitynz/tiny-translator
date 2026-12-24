import type { LanguageCode } from "../languages";
import type { StartupDescriptions } from "../startup-descriptions";

const LANGUAGES: Record<LanguageCode, string> = {
  ja: "日本語",
  en: "英語",
  "zh-hans": "中国語 (簡体字)",
  "zh-hant": "中国語 (繁体字)",
  ko: "韓国語",
  az: "アゼルバイジャン語",
  ar: "アラビア語",
  hy: "アルメニア語",
  it: "イタリア語",
  id: "インドネシア語",
  uz: "ウズベク語",
  ur: "ウルドゥー語",
  et: "エストニア語",
  nl: "オランダ語",
  kk: "カザフ語",
  ca: "カタルーニャ語",
  gu: "グジャラート語",
  km: "クメール語",
  hr: "クロアチア語",
  jv: "ジャワ語",
  ka: "ジョージア語",
  si: "シンハラ語",
  es: "スペイン語",
  sk: "スロバキア語",
  sl: "スロベニア語",
  sw: "スワヒリ語",
  ceb: "セブアノ語",
  sr: "セルビア語",
  th: "タイ語",
  tl: "タガログ語",
  ta: "タミル語",
  te: "テルグ語",
  de: "ドイツ語",
  ne: "ネパール語",
  eu: "バスク語",
  hu: "ハンガリー語",
  pa: "パンジャブ語",
  hi: "ヒンディー語",
  fr: "フランス語",
  bg: "ブルガリア語",
  vi: "ベトナム語",
  he: "ヘブライ語",
  be: "ベラルーシ語",
  fa: "ペルシア語",
  bn: "ベンガル語",
  pl: "ポーランド語",
  mr: "マラーティー語",
  ml: "マラヤーラム語",
  ms: "マレー語",
  my: "ミャンマー語",
  lv: "ラトビア語",
  lt: "リトアニア語",
  ru: "ロシア語",
};

const STARTUP_MACOS: StartupDescriptions = {
  doubleCopy:
    "ほかのアプリで文を選んで Cmd+C を素早く 2 回押すと、ウィンドウを前面に出してその文を原文に入れて翻訳します。ウィンドウを閉じた後も使うには、常駐を有効にしてください。",
  runInBackground:
    "ウィンドウを閉じてもアプリを終了せず、翻訳エンジンだけを終了してメモリを返します。Dock のアイコンから開き直せます。アプリを終了するには、Option+Cmd+Q か Dock のメニューの「終了」を使います。",
};

const STARTUP_WINDOWS: StartupDescriptions = {
  doubleCopy:
    "ほかのアプリで文を選んで Ctrl+C を素早く 2 回押すと、ウィンドウを前面に出してその文を原文に入れて翻訳します。ウィンドウを閉じた後も使うには、常駐を有効にしてください。",
  runInBackground:
    "ウィンドウを閉じてもアプリを終了せず、翻訳エンジンだけを終了してメモリを返します。通知領域のアイコンから開き直せます。アプリを終了するには、通知領域のアイコンのメニューの「終了」を使います。",
};

/**
 * The app's words in Japanese, and through [`Words`] the list of what the other language has to
 * say: a word added here alone, or there alone, fails the type check (doc-1 §8.6).
 */
export const ja = {
  close: "閉じる",
  cancel: "キャンセル",

  languages: LANGUAGES,
  /** Detected Chinese, which is neither written form in particular. */
  chinese: "中国語",
  autoSource: "自動判定",
  autoTarget: "自動 (優先順位)",
  detected: (language: string | null) => `判定: ${language ?? "不明"}`,

  formatText: "テキスト",
  autoFormat: (detected: string | null) => (detected === null ? "自動" : `自動 (${detected})`),

  main: {
    source: "原文",
    translation: "訳文",
    sourceLanguage: "翻訳元",
    targetLanguage: "翻訳先",
    format: "形式",
    pasteIntoSource: "原文に貼り付け",
    copySource: "原文をコピー",
    clearSource: "原文をクリア",
    copyTranslation: "訳文をコピー",
    swap: "翻訳元と翻訳先を入れ替える",
    sourcePlaceholder: "翻訳する文を入力",
    translationPlaceholder: "訳文はここに出ます",
    launchHint:
      "起動時にクリップボードを翻訳するには、システム設定の「プライバシーとセキュリティ」にある「ほかのアプリからのペースト」で tiny-translator を許可してください。一覧に無いときは、先に貼り付けボタンを一度押して確認に答えると並びます。⌘V でも貼り付けられます。",
    doubleCopyNotAllowed:
      "2 回コピーした文を翻訳するには、システム設定の「プライバシーとセキュリティ」にある「ほかのアプリからのペースト」で tiny-translator を許可してください。一覧に無いときは、先に貼り付けボタンを一度押して確認に答えると並びます。",
    history: "翻訳履歴",
    settings: "設定",
    stop: "停止",
    translate: "翻訳",
    translating: "翻訳中…",
    noModel: "翻訳に使うモデルがありません。設定からモデルを入手してください",
    translateFailed: (reason: string) => `翻訳できませんでした: ${reason}`,
    stopped: "翻訳を停止しました",
    settingsSaved: "設定を保存しました",
    swapped: "翻訳元と翻訳先を入れ替えました",
    nothingToPaste: "クリップボードに貼り付けられる文字列がありません",
    sourceCopied: "原文をコピーしました",
    translationCopied: "訳文をコピーしました",
    sourceCopyFailed: (reason: string) => `原文をコピーできませんでした: ${reason}`,
    translationCopyFailed: (reason: string) => `訳文をコピーできませんでした: ${reason}`,
    sourceCleared: "原文をクリアしました",
    restored: "翻訳履歴から戻しました",
    stoppedAndRestored: "翻訳を停止して、翻訳履歴から戻しました",
    openSettingsFailed: (reason: string) => `設定を開けませんでした: ${reason}`,
    updateFromSettings: (update: string) => `${update} 設定から操作できます。`,
  },

  blockers: {
    emptySource: "原文が空なので翻訳できません",
    noSourceToCopy: "原文が空なのでコピーできません",
    noTranslationToCopy: "訳文が空なのでコピーできません",
    sourceAlreadyEmpty: "原文はすでに空です",
    notTranslating: "翻訳していないので停止できません",
    swapWhileTranslating: "翻訳中は入れ替えられません",
  },

  /** What the settings button's mark says. */
  indicator: {
    noModel: "翻訳に使うモデルがありません。設定から入手できます",
    updateAvailable: (version: string) => `新しいバージョン ${version} があります。設定から更新できます`,
    updating: (version: string) => `新しいバージョン ${version} に更新しています`,
    updateFailed: (version: string) => `新しいバージョン ${version} に更新できませんでした。詳しくは設定にあります`,
    join: (words: readonly string[]) => words.join("。"),
  },

  earlier: {
    heading: "以前の訳文",
    count: (count: number) => `以前の訳文: ${count} 件`,
    countWithAgain: (count: number, again: number) => `以前の訳文: ${count} 件 (訳し直し済み ${again} 件)`,
    review: "確認する",
    hint: "以前に同じモデルで訳した文と同じ文には、翻訳履歴にある訳文を使いました。前後の文に合わないものは、1 件ずつ訳し直せます。訳し直した訳文は翻訳履歴にも保存し、次からはそちらを使います。",
    retranslate: "訳し直す",
    retranslating: "訳し直し中…",
    otherRunning: "ほかの箇所を訳し直しています",
    changed: "訳し直しました",
    same: "訳し直しましたが、同じ訳文になりました",
    announceSame: "同じ訳文になりました",
    announceChanged: (translation: string) => `訳し直しました: ${translation}`,
    incomplete: "モデルが最後まで訳せなかったため、以前の訳文を残しました",
    failed: (reason: string) => `訳し直せませんでした: ${reason}`,
  },

  history: {
    heading: "翻訳履歴",
    listLabel: "翻訳履歴の一覧",
    search: "検索",
    clearSearch: "検索語をクリア",
    loading: "読み込み中…",
    loadFailed: (reason: string) => `翻訳履歴を読み込めませんでした: ${reason}`,
    columns: { savedAt: "日時", languages: "言語", source: "原文", translation: "訳文" },
    count: (count: number) => `${count} 件`,
    countOf: (count: number, total: number) => `${count} 件 / 全 ${total} 件`,
    undetermined: "判定なし",
    empty: "翻訳履歴はまだありません。翻訳が終わるたびにここへ保存されます。",
    nothingFound: (terms: readonly string[]) =>
      `${terms.map((term) => `「${term}」`).join("と")}を含む翻訳はありません。`,
    delete: (savedAt: string) => `${savedAt} の翻訳を削除`,
    deleted: "翻訳を削除しました",
    deleteFailed: (reason: string) => `翻訳を削除できませんでした: ${reason}`,
    clear: "全件削除",
    nothingToClear: "削除する翻訳がありません",
    confirmHeading: "翻訳履歴をすべて削除しますか",
    /** `total` is null when the history could not be counted; `filtered` while a search narrows the list. */
    confirm: (total: number | null, filtered: boolean) =>
      `${total === null ? "保存しているすべての翻訳" : `保存している ${total} 件の翻訳`}を削除します。${
        filtered ? "検索で絞り込んでいるものに限らず、すべて削除します。" : ""
      }削除した翻訳は元に戻せず、以前の訳文として使うこともなくなります。`,
    clearAll: "すべて削除",
    clearing: "削除中…",
    cancelWhileClearing: "削除が終わるまで取り消せません",
    closeWhileClearing: "削除が終わるまで閉じられません",
    cleared: "翻訳履歴をすべて削除しました",
    clearFailed: (reason: string) => `翻訳履歴を削除できませんでした: ${reason}`,
  },

  cmdQNotice: {
    heading: "アプリは動き続けます",
    body: "アプリを終了させるには Option+Cmd+Q を押すか、Dock のメニューの「終了」を選択してください。",
    hideFromNow: "今後表示しない",
  },

  settings: {
    heading: "設定",
    loading: "設定を読み込んでいます",
    loadFailedShort: "設定を読み込めませんでした",
    loadFailed: (reason: string) => `設定を読み込めませんでした: ${reason}`,
    save: "保存",
    saving: "保存中…",
    saveFailed: (reason: string) =>
      `設定を保存できませんでした。この起動の間だけ、選んだ設定で動きます。(${reason})`,
    appearanceSaveFailed: "配色の選択を保存できませんでした。この起動の間だけ、選んだ配色で表示します。",
    closeWhileSaving: "保存が終わるまで閉じられません",
    cancelWhileSaving: "保存が終わるまで取り消せません",
    closeWhileFetching: "モデルの入手を停止すると閉じられます",
    discardHeading: "変更を破棄しますか",
    discardBody: "設定の変更をまだ保存していません。破棄すると、変更前の設定のままになります。",
    keepEditing: "編集に戻る",
    discard: "破棄して閉じる",

    fileMoved: (path: string) =>
      `設定ファイルを読めなかったため、既定の設定で起動しました。読めなかったファイルは ${path} に移してあります。`,
    fileUnmovable: (reason: string) =>
      `設定ファイルを読めず、別の名前に移すこともできませんでした。ファイルを上書きしないよう、ここで変えた設定は保存しません。この起動の間だけ効きます。(${reason})`,
    fileNewer:
      "設定ファイルはこのバージョンより新しいバージョンのアプリが保存したものです。そのアプリの設定を消さないよう、ここで変えた設定は保存しません。この起動の間だけ効きます。",

    direction: "翻訳の向き",
    firstLanguage: "第一優先言語",
    secondLanguage: "第二優先言語",
    directionHint:
      "翻訳先が「自動 (優先順位)」のとき、原文が第一優先言語なら第二優先言語へ、それ以外なら第一優先言語へ翻訳します。",
    samePriorities: "第一優先言語と第二優先言語には別の言語を選んでください",
    unlistedLanguages: (codes: readonly string[]) =>
      `保存されている優先言語「${codes.join("・")}」は選べる言語にありません。既定の言語で翻訳しています。`,

    engine: "翻訳エンジン",
    engineReading: "状態を読み込んでいます",
    engineStates: { stopped: "停止中", loading: "読み込み中", ready: "待機中" },
    engineStopped: (state: string) => `状態: ${state} (メモリを使っていません)`,
    /** `memory` is null until it is read. */
    engineRunning: (state: string, memory: string | null) =>
      memory === null ? `状態: ${state}` : `状態: ${state}・メモリ使用量の目安: ${memory}`,
    engineFailed: (reason: string) => `翻訳エンジンを起動できませんでした: ${reason}`,
    size: (amount: string) => `約 ${amount}`,
    modelsFailed: (reason: string) => `モデルの一覧を読み込めませんでした: ${reason}`,
    noModel: (dir: string) => `モデルの GGUF がありません。モデルを入手するか、${dir} に置くと、次の翻訳から使えます。`,
    /** `used` is null when it cannot be named. */
    missingModel: (missing: string, used: string | null) =>
      `保存されているモデル「${missing}」が見つからないため、${used ?? "既定のモデル"} を使っています。`,
    model: "モデル",
    modelNotFound: (name: string) => `${name} (見つかりません)`,
    modelHint: (dir: string) =>
      `${dir} にある GGUF から選びます。括弧の中のサイズが、読み込んだときのメモリ使用量の目安です。保存すると、翻訳エンジンが選んだモデルを読み込み直します。`,
    getModel: "モデルを入手",
    idleRelease: "自動解放までの時間",
    idleReleaseHint:
      "最後の翻訳からこの時間が過ぎると翻訳エンジンを終了し、使っていたメモリを返します。次の翻訳で起動し直します。",
    minutes: (minutes: number) => `${minutes} 分`,
    neverRelease: "解放しない",
    byDefault: (label: string) => `${label} (既定)`,

    translationMemory: "翻訳メモリ",
    reuse: "以前の訳文を使う",
    reuseDescription:
      "同じモデルで以前に訳した文と同じ文には、翻訳履歴にある訳文を使います。翻訳が速くなり、訳語もそろいます。使った箇所は訳文の下に件数で示し、1 件ずつ訳し直せます。翻訳履歴から削除した翻訳の訳文は使いません。",

    startup: "起動と終了",
    startupMacos: STARTUP_MACOS,
    startupWindows: STARTUP_WINDOWS,
    launchClipboard: "起動時にクリップボードを翻訳する",
    launchClipboardDescription:
      "起動したときと、起動中のアプリをもう一度開いたときに、クリップボードの文字列を原文に入れて翻訳します。",
    doubleCopy: "2 回コピーで翻訳する",
    runInBackground: "ウィンドウを閉じても常駐する",
    hideDockIcon: "常駐中は Dock にアイコンを出さない",
    hideDockIconDescription:
      "ウィンドウを閉じている間は、Dock にもメニューバーにもアイコンを出しません。開き直すには、Finder か Spotlight からアプリをもう一度開くか、2 回コピーで翻訳します。終了するには、開き直してから Option+Cmd+Q を押します。",
    cmdQNotice: "Cmd+Q を押したときの注意を表示する",
    cmdQNoticeDescription:
      "Cmd+Q は、Cmd+W と同じくウィンドウを閉じます。そのときに、アプリを終了する方法を知らせます。",

    untranslatedKeys: "翻訳しないキー",
    untranslatedKeysPlaceholder: "1 行に 1 つ (例: id)",
    untranslatedKeysHint:
      "JSON・ARB・.strings を翻訳するとき、ここに書いた名前のキーの値は訳さずに残します。キーの名前が完全に一致すれば、どの深さでも残し、値が配列やオブジェクトなら中身もすべて残します。",

    updates: "更新",
    version: (version: string) => `このバージョン: ${version}`,
    updateCheck: "新しいバージョンを自動で確認する",
    updateCheckDescription:
      "起動したときに 1 日 1 回まで、GitHub から新しいバージョンの情報を取得します。翻訳する文や設定は送りません。新しいバージョンがあれば画面でお知らせし、更新するかはそのときに選べます。",
    checkNow: "今すぐ確認",
    checking: "確認中…",
    checkWhileUpdating: "更新が終わるまで確認できません",
    checkFailed: (reason: string) => `新しいバージョンを確認できませんでした: ${reason}`,
    upToDate: "最新のバージョンです",

    displayLanguage: "表示言語",
    followOs: "OS 追従",

    appearance: "外観",
    colorFamily: "配色系統",
    colorFamilies: { standard: "標準", solarized: "Solarized" },
    colorMode: "明暗",
    colorModes: { light: "Light", dark: "Dark", auto: "OS 追従" },
    appearanceUnreadable: "配色の保存先を読めません。ここで選んだ配色は、次回の起動時には残らないことがあります。",
    appearanceUnrecorded: (lacking: readonly string[], family: string, mode: string) =>
      `保存されている配色の選択「${lacking.join("・")}」はこのバージョンにありません。${family}・${mode}で表示しています。保存されている値は、配色を選び直して保存するまで消しません。`,

    licence: "ライセンス",
    licenceBody: "翻訳に使うモデル PLaMo 3 Translate は、Preferred Networks の PLaMo Community License で提供されています。",
    showLicence: "ライセンスを表示",
  },

  update: {
    available: (version: string) => `新しいバージョン ${version} があります。更新するとアプリを再起動します。`,
    downloading: (version: string) => `新しいバージョン ${version} をダウンロードしています`,
    installing: (version: string) => `新しいバージョン ${version} に入れ替えています。終わるとアプリを再起動します。`,
    failed: (version: string, reason: string) =>
      `新しいバージョン ${version} に更新できませんでした。今のバージョンのまま使えます。(${reason})`,
    install: "更新して再起動",
    retry: "もう一度試す",
  },

  model: {
    heading: "モデルを入手",
    model: "モデル",
    catalogLoading: "入手できるモデルを読み込んでいます",
    catalogFailedShort: "入手できるモデルを読み込めませんでした",
    catalogFailed: (reason: string) => `入手できるモデルを読み込めませんでした: ${reason}`,
    noneLeft: "入手できるモデルがありません",
    agreeFirst: "ライセンスに同意すると入手できます",
    allPresent: (dir: string) => `入手できるモデルは、すべて ${dir} にあります。`,
    /** What each size is for (doc-1 §4.4), by the size's name. */
    sizeNotes: { "0.8B": "省メモリ", "2B": "既定", "8B": "VRAM 8 GB の機械向け" } as Record<string, string>,
    sizeWithNote: (size: string, note: string) => `${size}・${note}`,
    from: (repo: string, dir: string) =>
      `Hugging Face の ${repo} から取得し、SHA-256 を照合してから ${dir} に置きます。入手した後は、翻訳にネットワークを使いません。`,
    resume: (readout: string) => `前回の入手で取得した ${readout} の続きから取得します。`,
    agree: "PLaMo Community License に同意する",
    agreeDescription:
      "18 歳以上か、居住国で単独で契約できる年齢に達していること、またはそうでないときは親権者か法定代理人が同意していることを含みます (第 2 条)。",
    get: "入手",
    getting: "入手中…",
    stop: "停止",
    closeWhileRunning: "入手を停止すると閉じられます",
    running: (size: string, repo: string) =>
      `${size} のモデルを Hugging Face の ${repo} から入手しています。「停止」で止めても、次は続きから取得します。`,
    fetching: "モデルを取得しています",
    verifying: "SHA-256 を照合しています",
    failed: (reason: string) => `モデルを入手できませんでした: ${reason}`,
    cancelled: "入手を停止しました。次に入手するときは続きから取得します",
    done: (size: string) => `${size} のモデルを入手しました`,
  },

  licence: {
    heading: "ライセンス",
    termsHeading: "利用者が守る条件",
    termsLead:
      "翻訳に使うモデル PLaMo 3 Translate は、Preferred Networks の PLaMo Community License で提供されています。このうち、使う人自身が守る主な条件は次のとおりです。正確な内容は下の全文によります。",
    terms: [
      "業務で使うとき (組織の中での利用や、製品・サービスの開発を含む) は、使う人自身が PFN の登録ページで事前に登録します。使う人かその関係会社の直近の事業年度の収入か売上が 10 億円を超えるときは、登録では足りず、別に商用のライセンスが要ります (第 3 条 (3))。私的な利用と学術の利用は、これに当たりません (第 1 条 (10))。",
      "訳文を書籍・論文など独立した長文の公表物の全部か実質的な部分として公表するときは、奥付・謝辞・末尾などに PLaMo を翻訳に使ったことを書きます (第 5 条 (2))。",
      "訳文を他の人へ渡すときや公開するときは、その訳文で学習したモデルにこの契約が適用されることを、受け取る人が分かる形で示します (第 5 条 (4))。",
      "法律・医療・金融・人物評価など重要な事項の決定で、訳文を唯一の根拠にしません (第 7 条 (2))。",
    ],
    language: "言語",
    revised: "2026 年 11 月 9 日改定。入手できるモデルと同じコミットにある条文です。",
  },

  notice: {
    failure: "失敗",
    degraded: "使えない機能があります",
    info: "お知らせ",
    dismiss: "お知らせを閉じる",
  },
  dismissToast: "通知を閉じる",
};

export type Words = typeof ja;
