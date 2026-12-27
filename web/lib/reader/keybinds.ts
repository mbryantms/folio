/**
 * Hotkey registry. Hosts both the **reader** scope (only active inside the
 * reader route, dispatched by `Reader.tsx`) and the **global** scope
 * (dispatched by the `<GlobalHotkeys />` component mounted in the root
 * layout). Each action maps to a default key spec.
 *
 * Key spec format: a `+`-joined chord, modifier prefixes followed by the
 * `KeyboardEvent.key` token. Example specs:
 *
 *   `"k"`            — bare letter key
 *   `"ArrowLeft"`    — special token
 *   `"Ctrl+k"`       — Ctrl chord
 *   `"Mod+,"`        — Cmd on macOS, Ctrl elsewhere (cross-platform default)
 *   `"Ctrl+Shift+f"` — multiple modifiers
 *
 * Recognized modifiers (case-insensitive): `Ctrl` / `Control`, `Shift`,
 * `Alt`, `Meta` / `Cmd`, and the platform-aware `Mod` alias.
 *
 * User preferences (persisted on the `users.keybinds` JSONB column via
 * `PATCH /me/preferences`) override the defaults action-by-action. Missing
 * actions fall back to defaults.
 */

export type KeybindScope = "global" | "reader";

export type KeybindAction =
  // global
  | "openSettings"
  | "openSearch"
  | "toggleSidebar"
  // reader
  | "nextPage"
  | "prevPage"
  | "firstPage"
  | "lastPage"
  | "toggleChrome"
  | "cycleFit"
  | "cycleViewMode"
  | "zoomIn"
  | "zoomOut"
  | "zoomReset"
  | "togglePageStrip"
  | "quitReader"
  // markers
  | "bookmarkPage"
  | "addNote"
  | "startHighlight"
  | "captureText"
  | "togglePageText"
  | "toggleMarkerDrawer"
  | "favoritePage"
  | "toggleMarkersHidden"
  | "nextBookmark"
  | "prevBookmark"
  | "nextIssue"
  | "prevIssue";

export const GLOBAL_KEYBIND_ACTIONS: readonly KeybindAction[] = [
  "openSettings",
  "openSearch",
  "toggleSidebar",
] as const;

export const READER_KEYBIND_ACTIONS: readonly KeybindAction[] = [
  "nextPage",
  "prevPage",
  "firstPage",
  "lastPage",
  "toggleChrome",
  "cycleFit",
  "cycleViewMode",
  "zoomIn",
  "zoomOut",
  "zoomReset",
  "togglePageStrip",
  "quitReader",
  "bookmarkPage",
  "addNote",
  "startHighlight",
  "captureText",
  "togglePageText",
  "toggleMarkerDrawer",
  "favoritePage",
  "toggleMarkersHidden",
  "nextBookmark",
  "prevBookmark",
  "nextIssue",
  "prevIssue",
] as const;

/** All actions in display order: global first, then reader. */
export const KEYBIND_ACTIONS: readonly KeybindAction[] = [
  ...GLOBAL_KEYBIND_ACTIONS,
  ...READER_KEYBIND_ACTIONS,
] as const;

export const KEYBIND_SCOPES: Record<KeybindAction, KeybindScope> = {
  openSettings: "global",
  openSearch: "global",
  toggleSidebar: "global",
  nextPage: "reader",
  prevPage: "reader",
  firstPage: "reader",
  lastPage: "reader",
  toggleChrome: "reader",
  cycleFit: "reader",
  cycleViewMode: "reader",
  zoomIn: "reader",
  zoomOut: "reader",
  zoomReset: "reader",
  togglePageStrip: "reader",
  quitReader: "reader",
  bookmarkPage: "reader",
  addNote: "reader",
  startHighlight: "reader",
  captureText: "reader",
  togglePageText: "reader",
  toggleMarkerDrawer: "reader",
  favoritePage: "reader",
  toggleMarkersHidden: "reader",
  nextBookmark: "reader",
  prevBookmark: "reader",
  nextIssue: "reader",
  prevIssue: "reader",
};

export const KEYBIND_LABELS: Record<KeybindAction, string> = {
  openSettings: "Open settings",
  openSearch: "Open search",
  toggleSidebar: "Toggle sidebar",
  nextPage: "Next page",
  prevPage: "Previous page",
  firstPage: "First page",
  lastPage: "Last page",
  toggleChrome: "Toggle controls",
  cycleFit: "Cycle fit mode",
  cycleViewMode: "Cycle view mode",
  zoomIn: "Zoom in",
  zoomOut: "Zoom out",
  zoomReset: "Reset zoom",
  // The id predates the page wall; it stays so remapped keys survive.
  togglePageStrip: "All pages",
  quitReader: "Exit reader",
  bookmarkPage: "Bookmark this page",
  addNote: "Add note",
  startHighlight: "Start highlight",
  captureText: "Capture text (OCR)",
  togglePageText: "Show page text",
  toggleMarkerDrawer: "Show markers in this issue",
  favoritePage: "Favorite this page",
  toggleMarkersHidden: "Show / hide markers",
  nextBookmark: "Next bookmark",
  prevBookmark: "Previous bookmark",
  nextIssue: "Next issue",
  prevIssue: "Previous issue",
};

export const KEYBIND_DEFAULTS: Record<KeybindAction, string> = {
  // `Mod+` is Ctrl on Linux/Windows and Cmd on macOS. The user asked for
  // `Ctrl + K` / `Ctrl + ,` as the defaults; using Mod keeps the muscle
  // memory consistent on each platform.
  openSettings: "Mod+,",
  openSearch: "Mod+k",
  toggleSidebar: "Mod+b",
  nextPage: "ArrowRight",
  prevPage: "ArrowLeft",
  firstPage: "Home",
  lastPage: "End",
  toggleChrome: "t",
  cycleFit: "f",
  cycleViewMode: "d",
  // `+` / `-` / `0` for transform zoom (audit C9). `+` is special-cased
  // by the chord parser; `-` and `0` are bare single keys.
  zoomIn: "+",
  zoomOut: "-",
  zoomReset: "0",
  togglePageStrip: "m",
  quitReader: "Escape",
  bookmarkPage: "b",
  addNote: "n",
  startHighlight: "h",
  // `x` for text-extract — `t` is toggleChrome. Enters select-text
  // mode: detected bubbles light up for tap-to-OCR, drag still works.
  captureText: "x",
  // `r` for read — opens the page-text panel (WP-4.8): the page's OCR
  // text in reading order, for screen readers and small lettering.
  togglePageText: "r",
  // `l` for list — opens the marker drawer (WP-5.2): every marker on
  // this issue in page order; Enter jumps to the page.
  toggleMarkerDrawer: "l",
  // `s` for star — `f` is taken by `cycleFit`. Toggles the favorite
  // flag on the current page's bookmark, creating one if needed.
  favoritePage: "s",
  // `o` for overlays — toggles every marker overlay (regions, pins,
  // page-line dots) without touching the saved data.
  toggleMarkersHidden: "o",
  // Vim-flavored bookmark navigation. `]` jumps forward to the next
  // bookmark-kind marker on a later page; `[` jumps back.
  nextBookmark: "]",
  prevBookmark: "[",
  // `n` is taken by `addNote` so we use the shifted variant; same
  // "N for next" muscle memory. Calls the next-up resolver and
  // navigates to whatever it picks (CBL > series).
  nextIssue: "Shift+N",
  // Symmetric with nextIssue; "P for prev." Pure sequential nav (no
  // finished-state filter) — back-by-one regardless of read state.
  prevIssue: "Shift+P",
};

/**
 * Pull the `keybinds` override map off a `useMe()` result. Centralises
 * the cast that several global / sidebar / shortcuts-sheet components
 * used to inline (`(me.data?.keybinds ?? null) as Record<string,
 * string> | null`). The cast was always safe — `MeView.keybinds` is
 * already typed `Record<string, string>` — but inlining duplicated the
 * shape in three files. M5 of code-quality-cleanup-1.0.
 */
export function readMeKeybinds(me: {
  // `MeView.keybinds` codegen-types as `unknown` (Rust source is
  // `serde_json::Value`). At runtime the server always emits
  // `Record<string, string>`; cast at this boundary.
  data?: { keybinds?: unknown } | null;
}): Record<string, string> | null {
  const v = me.data?.keybinds;
  if (v == null) return null;
  return v as Record<string, string>;
}

/**
 * Merge user overrides into the defaults. Any action absent from `overrides`
 * keeps its default binding.
 */
export function resolveKeybinds(
  overrides: Record<string, string> | undefined | null,
): Record<KeybindAction, string> {
  const out = { ...KEYBIND_DEFAULTS };
  if (!overrides) return out;
  for (const action of KEYBIND_ACTIONS) {
    const v = overrides[action];
    if (typeof v === "string" && v.length > 0) {
      out[action] = v;
    }
  }
  return out;
}

/**
 * Should this keystroke be ignored by global / reader hotkey dispatchers?
 * Returns true when focus is inside an input-like surface so that typing
 * "b" in a search field doesn't fire the bookmark-page action. Uses
 * `closest()` so contentEditable + nested inputs inside custom components
 * are caught even when `e.target` isn't the input element itself.
 */
export function shouldSkipHotkey(e: KeyboardEvent): boolean {
  // Another handler (a dialog, a menu, an input's own keydown) already
  // claimed the stroke — a window-level dispatcher must not double-act
  // (post-audit T2.5).
  if (e.defaultPrevented) return true;
  // Mid-IME composition: the key is part of a character being composed.
  if (e.isComposing) return true;
  // Defensive: `HTMLElement` is undefined in the SSR / test (node) env;
  // there are no key events there anyway, so "don't skip" is the safe
  // default and lets node-env vitests exercise the function.
  if (typeof HTMLElement === "undefined") return false;
  const t = e.target;
  if (!(t instanceof HTMLElement)) return false;
  if (
    t.closest(
      'input, textarea, select, [contenteditable="true"], [contenteditable=""]',
    )
  ) {
    return true;
  }
  // A focused control owns its activation keys: Space / Enter on a
  // button, link, menu item, slider or disclosure activate *it*, they
  // never also turn a page or fire a global shortcut. Arrow / Home / End
  // keys stay global (page turns still work with a toolbar button
  // focused) except inside widgets that navigate with them.
  if (ACTIVATION_KEYS.has(e.key)) {
    return !!t.closest(FOCUSED_CONTROL_SELECTOR);
  }
  if (NAVIGATION_KEYS.has(e.key)) {
    return !!t.closest(ARROW_OWNING_WIDGET_SELECTOR);
  }
  return false;
}

const ACTIVATION_KEYS: ReadonlySet<string> = new Set([" ", "Enter"]);
const NAVIGATION_KEYS: ReadonlySet<string> = new Set([
  "ArrowLeft",
  "ArrowRight",
  "ArrowUp",
  "ArrowDown",
  "Home",
  "End",
]);
/** Elements whose Space / Enter is theirs. `tabindex="-1"` elements are
 *  excluded on purpose: the reader's tap zones and chrome buttons carry
 *  it precisely so focus never lands on them. */
export const FOCUSED_CONTROL_SELECTOR = [
  "button",
  "a[href]",
  "summary",
  '[role="button"]',
  '[role="link"]',
  '[role="menuitem"]',
  '[role="menuitemcheckbox"]',
  '[role="menuitemradio"]',
  '[role="option"]',
  '[role="tab"]',
  '[role="switch"]',
  '[role="checkbox"]',
  '[role="radio"]',
  '[role="slider"]',
  '[tabindex]:not([tabindex="-1"])',
].join(", ");
/** Widgets that move their own selection with arrow keys. */
export const ARROW_OWNING_WIDGET_SELECTOR = [
  '[role="slider"]',
  '[role="menu"]',
  '[role="menubar"]',
  '[role="listbox"]',
  '[role="tablist"]',
  '[role="radiogroup"]',
  '[role="tree"]',
  '[role="grid"]',
].join(", ");

// ─────────────────────────── chord parsing ──────────────────────────

interface Chord {
  ctrl: boolean;
  shift: boolean;
  alt: boolean;
  meta: boolean;
  /** `KeyboardEvent.key` value, lowercased for single-character keys. */
  key: string;
}

function isMacPlatform(): boolean {
  if (typeof navigator === "undefined") return false;
  const ua = navigator.userAgent || "";
  return /Mac|iPhone|iPad|iPod/i.test(ua);
}

function normalizeKey(raw: string): string {
  if (raw === " ") return "Space";
  return raw.length === 1 ? raw.toLowerCase() : raw;
}

/**
 * Parse a key spec (`"Ctrl+k"`, `"Mod+,"`, `"ArrowLeft"`, `"Space"`, …)
 * into a `Chord`. The `Mod` token is expanded to Meta on macOS and Ctrl
 * elsewhere so a single default works cross-platform.
 */
export function parseChord(spec: string): Chord {
  const out: Chord = {
    ctrl: false,
    shift: false,
    alt: false,
    meta: false,
    key: "",
  };
  if (!spec) return out;
  // Special-case bare `+` so a literal "+" key works as a binding.
  if (spec === "+") {
    out.key = "+";
    return out;
  }
  const parts = spec.split("+").filter((s) => s.length > 0);
  const mac = isMacPlatform();
  for (const part of parts) {
    const tag = part.toLowerCase();
    switch (tag) {
      case "ctrl":
      case "control":
        out.ctrl = true;
        break;
      case "shift":
        out.shift = true;
        break;
      case "alt":
      case "option":
        out.alt = true;
        break;
      case "meta":
      case "cmd":
      case "command":
        out.meta = true;
        break;
      case "mod":
        if (mac) out.meta = true;
        else out.ctrl = true;
        break;
      default:
        out.key = normalizeKey(part);
        break;
    }
  }
  return out;
}

/** Snapshot the relevant fields of a `KeyboardEvent` into a `Chord`. */
function chordFromEvent(e: {
  key: string;
  ctrlKey?: boolean;
  shiftKey?: boolean;
  altKey?: boolean;
  metaKey?: boolean;
}): Chord {
  return {
    ctrl: !!e.ctrlKey,
    shift: !!e.shiftKey,
    alt: !!e.altKey,
    meta: !!e.metaKey,
    key: normalizeKey(e.key),
  };
}

function chordsMatch(a: Chord, b: Chord): boolean {
  return (
    a.ctrl === b.ctrl &&
    a.shift === b.shift &&
    a.alt === b.alt &&
    a.meta === b.meta &&
    a.key === b.key
  );
}

/**
 * Build a key spec from a captured `KeyboardEvent`. Modifier order is
 * stable (`Ctrl`, `Alt`, `Shift`, `Meta`) so two captures of the same
 * combo round-trip identically.
 */
export function comboFromEvent(e: KeyboardEvent): string {
  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push("Meta");
  parts.push(normalizeKey(e.key));
  return parts.join("+");
}

/**
 * Render a key spec as a human-readable label. Modifier glyphs follow
 * platform convention: `⌘ ⌥ ⇧ ⌃` on macOS, full words on Linux/Windows.
 */
export function formatKey(spec: string): string {
  if (!spec) return "—";
  if (spec === "+") return "+";
  const parts = spec.split("+").filter((s) => s.length > 0);
  if (parts.length === 0) return "—";
  const mac = isMacPlatform();
  const out: string[] = [];
  for (const part of parts) {
    const tag = part.toLowerCase();
    if (tag === "ctrl" || tag === "control") out.push(mac ? "⌃" : "Ctrl");
    else if (tag === "alt" || tag === "option") out.push(mac ? "⌥" : "Alt");
    else if (tag === "shift") out.push(mac ? "⇧" : "Shift");
    else if (tag === "meta" || tag === "cmd" || tag === "command")
      out.push(mac ? "⌘" : "Meta");
    else if (tag === "mod") out.push(mac ? "⌘" : "Ctrl");
    else out.push(formatSingleKey(part));
  }
  return out.join(mac ? " " : " + ");
}

function formatSingleKey(key: string): string {
  switch (key) {
    case " ":
    case "Space":
      return "Space";
    case "ArrowLeft":
      return "←";
    case "ArrowRight":
      return "→";
    case "ArrowUp":
      return "↑";
    case "ArrowDown":
      return "↓";
    case "Escape":
      return "Esc";
    case "Enter":
      return "Enter";
    case "Tab":
      return "Tab";
    case "Backspace":
      return "Backspace";
    case "Home":
      return "Home";
    case "End":
      return "End";
    default:
      return key.length === 1 ? key.toUpperCase() : key;
  }
}

/**
 * Find an action whose binding collides with the candidate chord, ignoring
 * `excludeAction` (the row currently being edited). Used by the settings
 * editor to warn before two actions silently share a chord — `actionForKey`
 * resolves to the first match in registry order, so a collision would just
 * make the lower-priority action dead. Comparison is scope-blind: a global
 * chord that matches a reader chord still counts, because the global
 * dispatcher fires inside the reader too.
 */
export function findConflict(
  chord: string,
  excludeAction: KeybindAction,
  resolved: Record<KeybindAction, string>,
): KeybindAction | null {
  const target = parseChord(chord);
  if (!target.key) return null;
  for (const action of KEYBIND_ACTIONS) {
    if (action === excludeAction) continue;
    const other = parseChord(resolved[action]);
    if (chordsMatch(other, target)) return action;
  }
  return null;
}

/**
 * Reverse-lookup: given a `KeyboardEvent` (or a bare key string for the
 * legacy single-key call sites), which action does the bindings table
 * fire? Returns `null` for keys that aren't bound.
 */
export function actionForKey(
  input:
    | string
    | {
        key: string;
        ctrlKey?: boolean;
        shiftKey?: boolean;
        altKey?: boolean;
        metaKey?: boolean;
      },
  bindings: Record<KeybindAction, string>,
): KeybindAction | null {
  const target = chordFromEvent(
    typeof input === "string" ? { key: input } : input,
  );
  for (const action of KEYBIND_ACTIONS) {
    const want = parseChord(bindings[action]);
    if (chordsMatch(want, target)) return action;
  }
  return null;
}

/** RTL arrow-swap (audit CQ-TEST-5): in RTL reading direction the VISUAL
 *  arrows invert — right goes backwards, left goes forwards — while
 *  non-arrow bindings (space, n/p, custom keys) keep their logical
 *  meaning. Pure so the swap is directly testable; `use-keymap` routes
 *  both page-nav actions through it. */
export function pageNavForKey(
  action: "nextPage" | "prevPage",
  key: string,
  direction: "ltr" | "rtl",
): "next" | "prev" {
  const isArrow = key === "ArrowRight" || key === "ArrowLeft";
  if (direction === "rtl" && isArrow) {
    if (action === "nextPage") {
      return key === "ArrowRight" ? "prev" : "next";
    }
    return key === "ArrowLeft" ? "next" : "prev";
  }
  return action === "nextPage" ? "next" : "prev";
}
