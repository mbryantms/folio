"use client";

/* Folio wrapper over the vendored shadcn Sidebar (components/ui is
 * pristine). What Folio adds, and nothing else:
 *  - `AppSidebarProvider`: the upstream provider plus the user-rebindable
 *    `toggleSidebar` keybind (and the palette's `SIDEBAR_TOGGLE_EVENT`). The vendored provider already handles
 *    Mod+B itself, so that exact combination is left to it (a second
 *    listener would toggle twice and cancel out).
 *  - `AppSidebar`: icon-collapsible, positioned under Folio's full-width
 *    sticky topbar (the upstream "sidebar below the header" pattern:
 *    `top-(--topbar-h)` + a height that subtracts it), and the mobile
 *    sheet closes when a link inside it is followed. The rail is
 *    `sticky`, not upstream's `fixed`: iOS pins a fixed box to the
 *    viewport during the rubber-band bounce, so the rail stood still
 *    while the sticky topbar and the page slid down over it (iPad,
 *    2026-10-30). A sticky rail is part of the scrolling document and
 *    bounces with them, as the pre-#1346 `<aside>` did.
 *  - `SidebarGroupLabel`: the upstream label plus `pointer-events-none`
 *    while the rail is collapsed. Upstream hides it with `opacity-0` and
 *    pulls it up 2rem (`-mt-8`) over whatever sits above it, so an
 *    invisible label swallowed clicks on that row: the admin "Back to
 *    library" arrow, which the admin title label follows, did nothing on
 *    a collapsed desktop rail (2026-11-27).
 * App code imports from here, never from components/ui (ESLint enforces
 * it). */
import * as React from "react";

import {
  Sidebar as UiSidebar,
  SidebarGroupLabel as UiSidebarGroupLabel,
  SidebarProvider as UiSidebarProvider,
  useSidebar,
} from "@/components/ui/sidebar";
import { TooltipProvider } from "@/components/ui/tooltip";
import { useMe } from "@/lib/api/queries";
import {
  actionForKey,
  readMeKeybinds,
  resolveKeybinds,
  shouldSkipHotkey,
} from "@/lib/reader/keybinds";
import { SIDEBAR_TOGGLE_EVENT } from "@/lib/ui/shell-events";
import { cn } from "@/lib/utils";

export * from "@/components/ui/sidebar";

function SidebarKeybind() {
  const { toggleSidebar } = useSidebar();
  const me = useMe();
  const meKeybinds = readMeKeybinds(me);
  const bindings = React.useMemo(
    () => resolveKeybinds(meKeybinds),
    [meKeybinds],
  );
  React.useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (shouldSkipHotkey(e)) return;
      // The vendored provider owns Mod+B.
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "b") return;
      if (actionForKey(e, bindings) !== "toggleSidebar") return;
      e.preventDefault();
      toggleSidebar();
    };
    // The command palette sits above this provider and asks by event.
    const onRequest = () => toggleSidebar();
    window.addEventListener("keydown", handler);
    window.addEventListener(SIDEBAR_TOGGLE_EVENT, onRequest);
    return () => {
      window.removeEventListener("keydown", handler);
      window.removeEventListener(SIDEBAR_TOGGLE_EVENT, onRequest);
    };
  }, [bindings, toggleSidebar]);
  return null;
}

/** Closes the phone nav sheet when the layout leaves the phone width. The
 *  vendored provider keeps `openMobile` while the sheet is unmounted, so on
 *  a foldable (iPhone Duo: 669px upright, 951px on its side) a sheet left
 *  open before unfolding reopened by itself, with the page locked behind
 *  it, as soon as the phone was folded or turned upright again. */
function SidebarMobileReset() {
  const { isMobile, openMobile, setOpenMobile } = useSidebar();
  React.useEffect(() => {
    if (!isMobile && openMobile) setOpenMobile(false);
  }, [isMobile, openMobile, setOpenMobile]);
  return null;
}

export function AppSidebarProvider({
  children,
  ...props
}: React.ComponentProps<typeof UiSidebarProvider>) {
  return (
    // The vendored SidebarMenuButton renders the vendored Tooltip, which
    // needs a provider above it; the shells carry it here rather than
    // the root layout so routes without a sidebar (the reader) never load
    // the tooltip package.
    <TooltipProvider delayDuration={0}>
      <UiSidebarProvider {...props}>
        <SidebarKeybind />
        <SidebarMobileReset />
        {children}
      </UiSidebarProvider>
    </TooltipProvider>
  );
}

export function AppSidebar({
  className,
  children,
  ...props
}: React.ComponentProps<typeof UiSidebar>) {
  const { isMobile, setOpenMobile } = useSidebar();
  return (
    <UiSidebar
      collapsible="icon"
      className={cn(
        // `sticky` outranks upstream's `fixed` through tailwind-merge; the
        // gap div before the container has no height, so the rail sits at
        // the wrapper's top and the row's stretched height is its track.
        // Height comes from the measured visible viewport
        // (`--visual-height`, VisualViewportSync), not `100svh`: in the
        // installed iPad app the OS reserves the status bar (26.1+) and
        // the viewport is shorter than the screen, while `svh` can still
        // span the screen, which pushed the account footer off the bottom
        // (2026-11-01). `100svh` is only the pre-hydration fallback. The
        // bottom pad keeps the footer clear of the home indicator.
        "sticky top-(--topbar-h) h-[calc(var(--visual-height,100svh)-var(--topbar-h))] pb-(--safe-bottom)",
        className,
      )}
      {...props}
    >
      {/* Catches bubbled clicks on the nav links so the phone sheet
          closes after navigation; the links are the interactive
          elements, hence `role="presentation"`. */}
      <div
        role="presentation"
        className="flex h-full min-h-0 flex-col"
        onClick={(e) => {
          if (isMobile && (e.target as HTMLElement).closest("a")) {
            setOpenMobile(false);
          }
        }}
      >
        {children}
      </div>
    </UiSidebar>
  );
}

/** The upstream label, click-through while the rail is icon-only (see the
 *  file header). Shadows the `export *` re-export above. */
export function SidebarGroupLabel({
  className,
  ...props
}: React.ComponentProps<typeof UiSidebarGroupLabel>) {
  return (
    <UiSidebarGroupLabel
      className={cn(
        "group-data-[collapsible=icon]:pointer-events-none",
        className,
      )}
      {...props}
    />
  );
}

/** `true` while the desktop rail is in its icon-only state. On phones the
 *  sheet always shows the full labels. */
export function useSidebarCollapsed(): boolean {
  const { state, isMobile } = useSidebar();
  return !isMobile && state === "collapsed";
}
