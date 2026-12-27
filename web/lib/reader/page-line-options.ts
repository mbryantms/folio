import type { PageLine } from "@/lib/reader/account-prefs-sync";

/** The page line setting's choices, the same in the reader's settings menu
 *  and in Settings → Reading. */
export const PAGE_LINE_OPTIONS: ReadonlyArray<{
  value: PageLine;
  label: string;
}> = [
  { value: "off", label: "Off" },
  { value: "controls", label: "With controls" },
  { value: "always", label: "Always" },
];
