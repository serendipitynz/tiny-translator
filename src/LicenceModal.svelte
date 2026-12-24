<script lang="ts">
  import { t } from "./lib/display-language.svelte";
  import Button from "./lib/ui/Button.svelte";
  import Modal from "./lib/ui/Modal.svelte";
  import Panel from "./lib/ui/Panel.svelte";
  import LicenceText from "./LicenceText.svelte";

  interface Props {
    onclose: () => void;
  }

  let { onclose }: Props = $props();
</script>

<!-- doc-1 §10.3's D2 and D5: the conditions the user carries come before the full text, since
     they are easy to miss in it, and the text itself decides. -->
<Modal heading={t().licence.heading} {onclose}>
  <div class="sections">
    <Panel heading={t().licence.termsHeading}>
      {#snippet children()}
        <div class="terms">
          <p>{t().licence.termsLead}</p>
          <ul>
            {#each t().licence.terms as term (term)}
              <li>{term}</li>
            {/each}
          </ul>
        </div>
      {/snippet}
    </Panel>

    <Panel heading="PLaMo Community License">
      {#snippet children(headingId)}
        <LicenceText labelledby={headingId} />
      {/snippet}
    </Panel>
  </div>

  {#snippet actions()}
    <Button label={t().close} onpress={onclose} />
  {/snippet}
</Modal>

<style lang="scss">
  .sections {
    display: grid;
    gap: var(--snz-space-md);
  }

  .terms {
    display: grid;
    gap: var(--snz-space-sm);
    padding: var(--snz-space-sm) var(--snz-space-md);

    p,
    ul {
      margin: 0;
    }

    ul {
      display: grid;
      gap: var(--snz-space-xs);
      padding-inline-start: var(--snz-space-lg);
    }
  }
</style>
