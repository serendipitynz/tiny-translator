import { t } from "./display-language.svelte";
import { AUTO } from "./languages";
import type { Format } from "./translate";
import type { SelectOption } from "./ui/Select.svelte";

/** The formats known by a name of their own, which is the same in every language. */
const NAMED_FORMATS: readonly { value: Format; label: string }[] = [
  { value: "markdown", label: "Markdown" },
  { value: "json", label: "JSON" },
  { value: "arb", label: "ARB" },
  { value: "strings", label: ".strings" },
  { value: "html", label: "HTML" },
];

/**
 * The format selector's choices (doc-1 §7.2). 自動 names the format detected from the source, as
 * 「自動 (Markdown)」 (§8.1), once there is one.
 */
export function formatOptions(detected: Format | null): SelectOption[] {
  const formats = [{ value: "text", label: t().formatText }, ...NAMED_FORMATS];
  const name = formats.find((format) => format.value === detected)?.label ?? null;
  return [{ value: AUTO, label: t().autoFormat(name) }, ...formats];
}
