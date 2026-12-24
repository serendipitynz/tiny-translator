<script lang="ts">
  import { t, type Told } from "./lib/display-language.svelte";
  import {
    type Catalog,
    type CatalogModel,
    cancelFetch,
    catalogOptions,
    type FetchProgress,
    fetchModel,
    firstChoice,
    loadCatalog,
    progressReadout,
  } from "./lib/models";
  import { announce } from "./lib/ui/announce";
  import Button from "./lib/ui/Button.svelte";
  import Checkbox from "./lib/ui/Checkbox.svelte";
  import Modal from "./lib/ui/Modal.svelte";
  import Notice from "./lib/ui/Notice.svelte";
  import Panel from "./lib/ui/Panel.svelte";
  import Progress from "./lib/ui/Progress.svelte";
  import Select from "./lib/ui/Select.svelte";
  import LicenceText from "./LicenceText.svelte";

  interface Props {
    /** A model is now in the models directory; the caller closes the modal. */
    onfetched: () => void;
    onclose: () => void;
    /** Tells the result of an operation done here (snz-design doc-9 §6.5). */
    notify: (words: Told) => void;
    /**
     * Told whether a fetch is running, for a caller that would otherwise go away from under it. Called as
     * the fetch starts and ends, before onfetched, so the caller already knows when it removes the modal.
     */
    onrunning?: (running: boolean) => void;
  }

  let { onfetched, onclose, notify, onrunning }: Props = $props();

  let catalog = $state<Catalog | null>(null);
  let loadFailure = $state<Told | null>(null);
  let choice = $state("");
  let agreed = $state(false);
  /** The model being fetched and how far it has got; null while nothing is fetched. */
  let running = $state<{ model: CatalogModel; progress: FetchProgress } | null>(null);
  let failure = $state<Told | null>(null);

  async function reload() {
    try {
      const loaded = await loadCatalog();
      catalog = loaded;
      if (!loaded.models.some((model) => model.name === choice && !model.present)) {
        choice = firstChoice(loaded.models);
      }
    } catch (error) {
      loadFailure = () => t().model.catalogFailed(`${error}`);
    }
  }

  void reload();

  let options = $derived(catalog === null ? [] : catalogOptions(catalog.models));
  let chosen = $derived(catalog?.models.find((model) => model.name === choice) ?? null);

  let blocker = $derived(
    catalog === null
      ? loadFailure === null
        ? t().model.catalogLoading
        : t().model.catalogFailedShort
      : chosen === null
        ? t().model.noneLeft
        : agreed
          ? null
          : t().model.agreeFirst,
  );

  async function start() {
    if (chosen === null || blocker !== null || running !== null) {
      return;
    }
    const model = chosen;
    failure = null;
    running = { model, progress: { phase: "fetching", bytes: model.partial } };
    onrunning?.(true);
    let outcome: "done" | "cancelled";
    try {
      outcome = await fetchModel(model.name, (progress) => {
        if (running !== null) {
          running = { model, progress };
        }
      });
    } catch (error) {
      running = null;
      onrunning?.(false);
      failure = () => t().model.failed(`${error}`);
      announce(failure());
      await reload();
      return;
    }
    running = null;
    onrunning?.(false);
    if (outcome === "cancelled") {
      announce(t().model.cancelled);
      await reload();
      return;
    }
    notify(() => t().model.done(model.size));
    onfetched();
  }

  function stop() {
    void cancelFetch();
  }

  function progressLabel(progress: FetchProgress): string {
    return progress.phase === "fetching" ? t().model.fetching : t().model.verifying;
  }
</script>

<Modal
  heading={t().model.heading}
  closeBlocker={running === null ? null : t().model.closeWhileRunning}
  onclose={onclose}
>
  <div class="sections">
    {#if loadFailure !== null}
      <Notice level="failure" words={loadFailure()} />
    {/if}
    {#if failure !== null}
      <Notice level="failure" words={failure()} />
    {/if}

    {#if running !== null}
      <!-- While it runs, the choice and the licence are settled and only the progress is news; shown
           alone, it is not pushed out of view below them. -->
      <p class="running">{t().model.running(running.model.size, running.model.repo)}</p>
      <Progress
        label={progressLabel(running.progress)}
        total={running.model.bytes}
        done={running.progress.bytes}
        readout={progressReadout(running.progress.bytes, running.model.bytes)}
      />
    {:else if catalog !== null}
      {#if options.length === 0}
        <Notice level="info" words={t().model.allPresent(catalog.dir)} />
      {:else}
        <div class="fields">
          <Select label={t().model.model} options={options} bind:value={choice} />
          {#if chosen !== null}
            <p class="hint">{t().model.from(chosen.repo, catalog.dir)}</p>
            {#if chosen.partial > 0}
              <p class="hint">{t().model.resume(progressReadout(chosen.partial, chosen.bytes))}</p>
            {/if}
          {/if}
        </div>

        <Panel heading="PLaMo Community License">
          {#snippet children(headingId)}
            <LicenceText labelledby={headingId} />
          {/snippet}
        </Panel>

        <Checkbox
          label={t().model.agree}
          description={t().model.agreeDescription}
          bind:checked={agreed}
        />
      {/if}
    {/if}
  </div>

  {#snippet actions()}
    <!-- One button that changes its job, so the focus stays on it when a press of 停止 ends the run. -->
    <Button label={running === null ? t().close : t().model.stop} onpress={running === null ? onclose : stop} />
    <Button
      label={t().model.get}
      busyLabel={t().model.getting}
      variant="primary"
      busy={running !== null}
      disabledReason={blocker}
      onpress={start}
    />
  {/snippet}
</Modal>

<style lang="scss">
  .sections {
    display: grid;
    gap: var(--snz-space-md);
  }

  .fields {
    display: grid;
    justify-items: start;
    gap: var(--snz-space-sm);
  }

  .running {
    margin: 0;
  }

  .hint {
    margin: 0;
    font-size: var(--snz-font-size-small);
    color: var(--snz-fg-muted);
  }
</style>
