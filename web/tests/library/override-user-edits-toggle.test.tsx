import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import {
  OverrideUserEditsToggle,
  countUserEditedFields,
} from "@/components/library/OverrideUserEditsToggle";

const row = (decision: string, current_set_by: string | null = null) => ({
  decision,
  current_set_by,
});

function render(
  rows: ReturnType<typeof row>[] | undefined,
  checked = false,
): string {
  return renderToStaticMarkup(
    createElement(OverrideUserEditsToggle, {
      rows,
      checked,
      onCheckedChange: () => undefined,
    }),
  );
}

describe("countUserEditedFields", () => {
  it("counts blocked rows and user-set rows once the override is on", () => {
    expect(
      countUserEditedFields([
        row("blocked_by_user", "user"),
        row("would_replace", "user"),
        row("would_fill"),
        row("no_change", "comicvine"),
      ]),
    ).toBe(2);
  });
});

describe("OverrideUserEditsToggle", () => {
  it("renders nothing when the diff has no user-edited fields", () => {
    expect(render([row("would_fill"), row("no_change", "metron")])).toBe("");
  });

  it("renders nothing while no diff is loaded", () => {
    expect(render(undefined)).toBe("");
  });

  it("shows a muted switch with the count when fields are user-edited", () => {
    const html = render([
      row("blocked_by_user", "user"),
      row("blocked_by_user", "user"),
      row("would_fill"),
    ]);
    expect(html).toContain("Also overwrite 2 user-edited fields");
    expect(html).toContain('id="mmd-override"');
    expect(html).toContain('data-size="sm"');
    expect(html).toContain("text-muted-foreground");
    // The audit action name stays out of the UI.
    expect(html).not.toContain("metadata_apply_force");
    // Off by default.
    expect(html).toContain('aria-checked="false"');
  });

  it("uses the singular for one field", () => {
    expect(render([row("blocked_by_user", "user")])).toContain(
      "Also overwrite 1 user-edited field<",
    );
  });

  it("stays visible while on so it can be switched back off", () => {
    const html = render([row("would_fill")], true);
    expect(html).toContain("Also overwrite user-edited fields");
    expect(html).toContain('aria-checked="true"');
  });
});
