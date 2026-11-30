"use client";

import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import type { ScalarDiffRow } from "@/lib/api/types";

/** How many rows of a candidate diff hold a user-edited value — the
 *  fields the override would unlock. Counts `current_set_by = "user"`
 *  as well as `blocked_by_user`, so the number holds once the override
 *  is on (the server then classifies those rows as fills/replaces). */
export function countUserEditedFields(
  rows: ReadonlyArray<Pick<ScalarDiffRow, "decision" | "current_set_by">>,
): number {
  return rows.filter(
    (r) => r.decision === "blocked_by_user" || r.current_set_by === "user",
  ).length;
}

/**
 * Admin-only "overwrite user-edited fields" toggle on the candidate
 * diff (sends `override_user_edits`, audited as `metadata_apply_force`
 * server-side). Rarely used, so it stays out of the way: nothing renders
 * unless the open diff has user-edited fields, or the override is
 * already on (so it can always be switched back off).
 */
export function OverrideUserEditsToggle({
  rows,
  checked,
  onCheckedChange,
}: {
  /** Rows of the open diff; `undefined` while no diff is loaded. */
  rows:
    | ReadonlyArray<Pick<ScalarDiffRow, "decision" | "current_set_by">>
    | undefined;
  checked: boolean;
  onCheckedChange: (next: boolean) => void;
}) {
  const count = rows ? countUserEditedFields(rows) : 0;
  if (count === 0 && !checked) return null;
  return (
    <div className="text-muted-foreground flex items-center gap-2 pb-2 text-xs">
      <Switch
        id="mmd-override"
        size="sm"
        checked={checked}
        onCheckedChange={onCheckedChange}
      />
      <Label
        htmlFor="mmd-override"
        className="block cursor-pointer text-xs leading-snug font-normal"
      >
        {count > 0
          ? `Also overwrite ${count} user-edited field${count === 1 ? "" : "s"}`
          : "Also overwrite user-edited fields"}
      </Label>
    </div>
  );
}
