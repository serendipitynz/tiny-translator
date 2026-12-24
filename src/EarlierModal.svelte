<script lang="ts">
  import { t } from "./lib/display-language.svelte";
  import { againLabel, type EarlierUnit } from "./lib/earlier";
  import Button from "./lib/ui/Button.svelte";
  import Modal from "./lib/ui/Modal.svelte";

  interface Props {
    units: readonly EarlierUnit[];
    /** The number of the part being translated again, or null while none is. */
    running: number | null;
    /** Why the last part could not be translated again, told above the list. */
    failure: string | null;
    /** The languages of the originals and of the translations, when they are known. */
    sourceLang?: string;
    targetLang?: string;
    onretranslate: (unit: EarlierUnit) => void;
    onclose: () => void;
  }

  let { units, running, failure, sourceLang, targetLang, onretranslate, onclose }: Props = $props();

  function blocker(unit: EarlierUnit): string | null {
    return running !== null && running !== unit.unit ? t().earlier.otherRunning : null;
  }
</script>

<!-- doc-1 §9: which parts of the translation on the screen 翻訳メモリ gave, and the way to have the
     model translate one of them again. -->
<Modal heading={t().earlier.heading} {onclose}>
  <div class="content">
    <p class="hint">{t().earlier.hint}</p>
    {#if failure !== null}
      <p class="failure">{failure}</p>
    {/if}
    <ul>
      {#each units as unit (unit.unit)}
        <li>
          <div class="texts">
            <p class="original" lang={sourceLang}>{unit.original}</p>
            <p class="translation" lang={targetLang}>{unit.translation}</p>
            {#if unit.again !== null}
              <p class="hint">{againLabel(unit.again)}</p>
            {/if}
          </div>
          <Button
            label={t().earlier.retranslate}
            busyLabel={t().earlier.retranslating}
            context={unit.original}
            busy={running === unit.unit}
            disabledReason={blocker(unit)}
            onpress={() => onretranslate(unit)}
          />
        </li>
      {/each}
    </ul>
  </div>

  {#snippet actions()}
    <Button label={t().close} onpress={onclose} />
  {/snippet}
</Modal>

<style lang="scss">
  .content {
    container: earlier / inline-size;
    display: grid;
    gap: var(--snz-space-sm);
  }

  p {
    margin: 0;
  }

  .hint {
    font-size: var(--snz-font-size-small);
    color: var(--snz-fg-muted);
  }

  // Told in words, not colour alone (doc-8 §5.8).
  .failure {
    color: var(--snz-danger);
    overflow-wrap: anywhere;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    border-block-start: var(--snz-border-line) solid var(--snz-line-divider);
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--snz-space-sm) var(--snz-space-md);
    padding: var(--snz-space-sm);
    border-block-end: var(--snz-border-line) solid var(--snz-line-divider);
  }

  .texts {
    display: grid;
    gap: var(--snz-space-xs);
  }

  // Whole and with their line breaks, unlike the history's rows: the two are here to be compared.
  .original,
  .translation {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .original {
    color: var(--snz-fg-muted);
  }

  @container earlier (inline-size < 28rem) {
    li {
      grid-template-columns: minmax(0, 1fr);
      justify-items: start;
    }
  }
</style>
