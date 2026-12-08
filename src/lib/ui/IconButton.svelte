<script lang="ts">
  import Icon from "../icons/Icon.svelte";
  import type { IconName } from "../icons/lucide";
  import type { Indicator } from "../indicator";
  import { announce } from "./announce";

  interface Props {
    icon: IconName;
    /** The words a screen reader announces; required because the button shows none (doc-8 §6.2). */
    label: string;
    /** Disabled exactly when a reason is given (doc-8 §5.4). */
    disabledReason?: string | null;
    /** A mark on the button's corner; its words describe the button, read after the label. */
    indicator?: Indicator | null;
    onpress: () => void;
  }

  let { icon, label, disabledReason = null, indicator = null, onpress }: Props = $props();

  const reasonId = $props.id();
  const indicatorId = `${reasonId}-indicator`;
  let disabled = $derived(disabledReason !== null);
  let describedBy = $derived(
    [disabled ? reasonId : null, indicator !== null ? indicatorId : null].filter((id) => id !== null).join(" ") ||
      undefined,
  );
  let tooltip = $derived(
    [disabledReason ?? label, indicator?.words].filter((words) => words !== undefined).join("\n"),
  );

  function press() {
    if (disabledReason !== null) {
      announce(disabledReason);
      return;
    }
    onpress();
  }
</script>

<!-- The quiet variant of doc-8 §6.1: no face or outline at rest, so a row of these reads as tools
     rather than as a row of buttons competing with the primary one. -->
<button
  type="button"
  class="icon-button"
  aria-label={label}
  aria-disabled={disabled ? "true" : undefined}
  aria-describedby={describedBy}
  title={tooltip}
  onclick={press}
>
  <Icon name={icon} />
  {#if indicator !== null}
    <!-- Told apart by shape as well as colour (snz-design doc-5 §3.2, WCAG 1.4.1): an alert carries
         「!」, information is a plain dot. -->
    <span class="indicator" data-level={indicator.level} aria-hidden="true">{indicator.level === "alert" ? "!" : ""}</span>
  {/if}
</button>
{#if disabled}
  <span id={reasonId} class="visually-hidden">{disabledReason}</span>
{/if}
{#if indicator !== null}
  <span id={indicatorId} class="visually-hidden">{indicator.words}</span>
{/if}

<style lang="scss">
  @use "../../styles/mixins" as *;

  .icon-button {
    position: relative;
    display: inline-grid;
    place-items: center;
    // The press area is sized apart from the figure (doc-8 §6.2): a 20px figure in a control-high square.
    inline-size: var(--snz-size-control);
    block-size: var(--snz-size-control);
    padding: 0;
    background: none;
    border: var(--snz-border-line) solid transparent;
    border-radius: var(--snz-radius-md);
    cursor: pointer;
    transition: background-color var(--snz-motion-state);

    &:hover {
      background: var(--snz-surface-hover);
    }

    &:active {
      background: var(--snz-surface-pressed);
    }

    &:focus-visible {
      @include focus-ring;
    }

    // With no outline at rest there is nothing to break into dashes, so the disabled state draws one.
    &[aria-disabled="true"] {
      @include disabled-control;

      border-color: var(--snz-line-control);

      &:hover,
      &:active {
        background: none;
      }
    }
  }

  // Ringed in the canvas colour so the mark stands apart from the figure it overlaps, whatever the
  // scheme.
  .indicator {
    position: absolute;
    display: grid;
    place-items: center;
    border: 2px solid var(--snz-canvas);
    border-radius: 50%;
    font-size: 0.625rem;
    font-weight: var(--snz-font-weight-bold);
    line-height: 1;
    pointer-events: none;

    &[data-level="alert"] {
      inset-block-start: 0;
      inset-inline-end: 0;
      inline-size: 1rem;
      block-size: 1rem;
      color: var(--snz-on-danger);
      background: var(--snz-danger);
    }

    &[data-level="info"] {
      inset-block-start: 0.25rem;
      inset-inline-end: 0.25rem;
      inline-size: 0.75rem;
      block-size: 0.75rem;
      background: var(--snz-accent);
    }
  }
</style>
