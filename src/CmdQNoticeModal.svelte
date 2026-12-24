<script lang="ts">
  import { t } from "./lib/display-language.svelte";
  import Button from "./lib/ui/Button.svelte";
  import Checkbox from "./lib/ui/Checkbox.svelte";
  import Modal from "./lib/ui/Modal.svelte";

  interface Props {
    /** Asked for by OK, ×, Escape and the scrim alike, with whether 今後表示しない was checked. */
    onclose: (hideFromNow: boolean) => void;
  }

  let { onclose }: Props = $props();

  let hideFromNow = $state(false);
</script>

<!-- doc-1 §5.1: shown only while 常駐 is on, where Cmd+Q leaves the app running with the window closed. -->
<Modal heading={t().cmdQNotice.heading} onclose={() => onclose(hideFromNow)}>
  <div class="body">
    <p>{t().cmdQNotice.body}</p>
    <Checkbox label={t().cmdQNotice.hideFromNow} bind:checked={hideFromNow} />
  </div>
  {#snippet actions()}
    <Button label="OK" variant="primary" autofocus onpress={() => onclose(hideFromNow)} />
  {/snippet}
</Modal>

<style lang="scss">
  .body {
    display: grid;
    gap: var(--snz-space-md);
  }

  p {
    margin: 0;
  }
</style>
