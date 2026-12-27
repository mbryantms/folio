"use client";

import {
  type CSSProperties,
  memo,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  useSyncExternalStore,
} from "react";
import { useRouter } from "next/navigation";
import { toast } from "sonner";
import { useReaderStore, type FitMode } from "@/lib/reader/store";
import {
  detectDirection,
  detectInitialViewMode,
  type Direction,
  type SeriesDirection,
  type ViewMode,
} from "@/lib/reader/detect";
import { resolveKeybinds } from "@/lib/reader/keybinds";
import {
  hasSeenReaderFirstRun,
  markReaderFirstRunSeen,
  readerFirstRunServerSnapshot,
  subscribeReaderFirstRun,
} from "@/lib/reader/first-run";
import { useReadingSession } from "@/lib/reader/session";
import {
  computeSpreadGroups,
  firstPageOfGroup,
  groupIndexForPage,
  isEffectiveSpread,
  type SpreadGroup,
} from "@/lib/reader/spreads";
import { useSpreadOverrides } from "@/lib/reader/use-spread-overrides";
import { useReaderProgressWrite } from "@/lib/reader/use-progress-write";

import {
  type FinishScope,
  seriesFinishProgress,
} from "@/lib/reader/finish-progress";
import { useReaderPrefetch } from "@/lib/reader/use-prefetch";
import { useSeededPage } from "@/lib/reader/use-seeded-page";
import { pageBytesSrcSet, withContentVersion } from "@/lib/urls";
import { EDGE_GUARD_ATTR, useReaderGestures } from "@/lib/reader/use-swipe";
import { useWheelZoom } from "@/lib/reader/use-wheel-zoom";
import { usePinchZoom } from "@/lib/reader/use-pinch-zoom";
import { useReaderKeymap } from "@/lib/reader/use-keymap";
import {
  DOUBLE_TAP_MS,
  DOUBLE_TAP_ZOOM,
  ZOOM_IDENTITY,
  clampPan,
  clampZoomPan,
  nextZoomStep,
  readerTouchAction,
  sameZoom,
  zoomAboutPoint,
  zoomAfterPageTurn,
  zoomOriginPercent,
  type ZoomState,
} from "@/lib/reader/zoom";
import {
  useCblList,
  useIssueMarkers,
  useNextUp,
  usePrevUp,
  useSavedView,
  useSeries,
} from "@/lib/api/queries-reader";
import {
  type AccountReaderPrefs,
  flushAccountPrefs,
  setAccountPrefTransport,
} from "@/lib/reader/account-prefs-sync";
import {
  READER_FILTER_PROPERTY,
  READER_FILTER_VAR,
  composeFilter,
} from "@/lib/reader/filters";
// Direct shard imports, not the `@/lib/api/mutations` barrel: the barrel
// would put every mutation hook in the app into first-load JS.
import {
  useSetIssueNote,
  useSetIssueRating,
} from "@/lib/api/mutations/issue-user-state";
import { useUpdatePreferences } from "@/lib/api/mutations/preferences";
import { summarizeMarkers, type WrapUpProps } from "@/lib/reader/wrap-up";
import { readerUrl } from "@/lib/urls";
import { exitReader, noteReplace } from "@/lib/ui/back-flight";
import { usePageMarkerToggle } from "@/lib/markers/use-page-marker-toggle";
import type {
  IssueSummaryView,
  NextUpView,
  PageInfo,
  PageOverridesView,
} from "@/lib/api/types";

import {
  computeWebtoonWindow,
  placeholderStyle,
  type MeasuredSlot,
} from "@/lib/reader/webtoon-window";
import {
  usePageTransition,
  type PageTransitionResult,
} from "@/lib/reader/use-page-transition";
import { usePageCurl } from "@/lib/reader/use-page-curl";
import { useReducedMotion, useVisualEffect } from "@/lib/visual-effects";
import { useDragTurn } from "@/lib/reader/use-drag-turn";

// Everything not needed to paint page one is code-split — see `./lazy`
// for the pattern (WP-4.4 reader bundle budget). Import new overlays /
// sheets / panels from there, not directly.
import {
  AmbientGlow,
  DragTurnPeek,
  EndOfIssueCard,
  MarkerEditor,
  MarkerModePill,
  MarkerDrawer,
  MarkerOverlay,
  PageStrip,
  PageTextPanel,
  PageWall,
  ProgressUnavailableBanner,
  ReaderChrome,
  ReaderFirstRunOverlay,
  WebtoonEndFooter,
  preloadDragTurnPeek,
} from "./lazy";
import { ReaderSkipLinks } from "./ReaderSkipLinks";
import { usePageAltText, usePageTextPanel } from "@/lib/reader/page-text";
import { useMarkerDrawer } from "@/lib/reader/marker-drawer";
import { usePageWall } from "@/lib/reader/page-wall";
import {
  flushSeriesPrefs,
  setSeriesPrefTransport,
} from "@/lib/reader/series-prefs-sync";
import { apiMutate } from "@/lib/api/mutations/_core";
import type { SeriesReaderPrefsView } from "@/lib/api/types";
import { PageImage } from "./PageImage";
import type { DragPeekPages } from "./DragTurnPeek";

const NO_NEXT_UP: NextUpView = { source: "none" };
/** Pan offset + origin of a re-centred page — the identity zoom minus
 *  its scale, so a zoom step lands centred. Module-level: the zoom
 *  callbacks that spread it carry no render-scoped dependency
 *  (audit N-R12). */
const RECENTER = {
  offset: ZOOM_IDENTITY.offset,
  origin: ZOOM_IDENTITY.origin,
};

export function Reader({
  issueId,
  seriesId,
  cblSavedViewId,
  collectionId = null,
  viaViewId = null,
  serverSeriesPrefs = null,
  exitUrl,
  totalPages,
  initialPage,
  initialRun,
  restartRun,
  pages,
  pageUrlVersion,
  manga,
  userDefaultDirection,
  libraryDefaultDirection,
  seriesReadingDirection,
  userDefaultFitMode,
  userDefaultViewMode,
  userDefaultPageStrip,
  userDefaultPageAnimation,
  userDefaultCoverSolo,
  userReaderPrefs = null,
  userKeybinds,
  activityTrackingEnabled,
  incognito = false,
  initialPeek = false,
  progressUnavailable = false,
  readingMinActiveMs,
  readingMinPages,
  readingIdleMs,
  initialPageOverrides = null,
  storedPageOverrides = null,
  seriesSlug = null,
  issueSlug = null,
  issueLabel = "This issue",
  initiallyFinished = false,
  initialUserRating = null,
  initialUserNote = null,
  nextUpOverride,
  prevUpOverride,
  onNextIssue,
  onExit,
}: {
  issueId: string;
  seriesId: string | null;
  /** Route slugs of the open issue — the Wrap up rating / closing-note
   *  mutations address `/series/{s}/issues/{i}/…`. Null (the offline
   *  reader) disables Wrap up: the end card renders without the strip. */
  seriesSlug?: string | null;
  issueSlug?: string | null;
  /** "Saga #11" — names the finished issue on the Wrap up pane. */
  issueLabel?: string;
  /** The issue was already finished when the reader opened (a re-read):
   *  finishing it again doesn't move the series' progress. */
  initiallyFinished?: boolean;
  /** The caller's rating / closing note as of page load (from the
   *  issue detail the page already fetched). */
  initialUserRating?: number | null;
  initialUserNote?: string | null;
  /** The offline reader's Up Next, resolved from the device instead of
   *  the server (`null` = nothing next). When set, the next-up / prev-up
   *  queries do not run. */
  nextUpOverride?: NextUpView | null;
  /** The offline reader's previous issue (`Shift+P`), resolved from the
   *  device (`null` = at the first issue). When set, the prev-up query
   *  does not run. */
  prevUpOverride?: NextUpView | null;
  /** With `nextUpOverride` / `prevUpOverride`: opens the resolved issue
   *  (the offline shell navigates within its own document rather than
   *  to `/read/…`). */
  onNextIssue?: (target: IssueSummaryView) => void;
  /** Leaves the reader instead of `exitReader` (the offline shell, which
   *  returns to its downloads list within its own document). */
  onExit?: () => void;
  /** Saved-view id of the CBL the user is reading through. When set,
   *  the next-up resolver picks from that list instead of the parent
   *  series. Forwarded onto the next-issue URL when source === "cbl"
   *  so the CBL session persists across issues. */
  cblSavedViewId: string | null;
  /** Saved-view id of the collection the user is reading through
   *  (`?collection=`). Wins over `cblSavedViewId` server-side; forwarded
   *  onto the next-issue URL when source === "collection". */
  collectionId?: string | null;
  /** Linked reading lists: the list view the reader came from into the
   *  `?cbl=` event (`?via=`); the event's end returns there. */
  viaViewId?: string | null;
  /** The account's per-series reader overrides (post-audit T4.4), or
   *  `null` when the page could not fetch them. See `store.init`. */
  serverSeriesPrefs?: SeriesReaderPrefsView | null;
  /** URL to exit the reader to (the issue detail page). Computed by the
   * page wrapper from the slug params. */
  exitUrl: string;
  totalPages: number;
  initialPage: number;
  /** Reading run of the saved record; see `useReaderProgressWrite`. */
  initialRun?: number;
  /** Open a new reading run with the first progress write. */
  restartRun?: boolean;
  pages: PageInfo[];
  /** Archive-content stamp (`issue.last_rewrite_at`) appended as `?v=` to
   *  every page/thumb URL, so a page edit changes the URLs and bypasses
   *  cache entries pinned under the old immutable policy. Null until the
   *  archive is first rewritten (URLs stay historical + warm). */
  pageUrlVersion: string | null;
  manga: string | null;
  userDefaultDirection: Direction | null;
  /** Parent library's `default_reading_direction`. Fallback in the
   *  resolution chain below `userDefaultDirection` but above LTR.
   *  See `manga-and-bulk-metadata-1.0` M1. */
  libraryDefaultDirection: Direction | null;
  /** Parent series' `reading_direction` override. Sits in the
   *  resolution chain between ComicInfo `<Manga>` and the user pref.
   *  See `manga-and-bulk-metadata-1.0` M2. `ttb` selects webtoon view
   *  instead (WP-4.2, `detectInitialViewMode`). */
  seriesReadingDirection: SeriesDirection | null;
  userDefaultFitMode: FitMode | null;
  userDefaultViewMode: ViewMode | null;
  userDefaultPageStrip: boolean;
  /** v0.3.44 / v0.3.45 — `'off' | 'slide' | 'fade' | null`. Null
   *  falls back to the built-in default of `'slide'` (fresh
   *  users start here). */
  userDefaultPageAnimation: "off" | "slide" | "fade" | null;
  userDefaultCoverSolo: boolean;
  /** The account's global display prefs (brightness, sepia, filters, zoom
   *  persist; F7), or `null` when `/auth/me` could not be fetched. See
   *  `store.init`. */
  userReaderPrefs?: AccountReaderPrefs | null;
  userKeybinds: Record<string, string>;
  activityTrackingEnabled: boolean;
  /** When true, suppress per-page progress writes and the reading-session
   *  tracker for this read. Set by `?incognito=1` on the read page. */
  incognito?: boolean;
  /** When true on mount, the reader starts in **peek mode** — like
   *  incognito but flippable by the user via the peek banner's
   *  "Continue from here" button. Used by bookmark "Jump to page"
   *  navigation (`?peek=1`) so glancing at a marker doesn't generate
   *  activity. No timeout; the user controls when peek ends. */
  initialPeek?: boolean;
  /** The SSR fetch of the saved position failed (not "no record"), so
   *  `initialPage` is a guess. Shows a banner with Retry (post-audit
   *  T2.2). */
  progressUnavailable?: boolean;
  readingMinActiveMs: number;
  readingMinPages: number;
  readingIdleMs: number;
  /** SSR prefetch of the user's manual spread controls (WP-4.3) so the
   *  first paint already pairs with them applied. */
  initialPageOverrides?: PageOverridesView | null;
  /** The device's stored copy of the spread controls (the offline
   *  reader's download record): stands in while the live fetch is
   *  pending or failed, so an offline open pairs as online did. */
  storedPageOverrides?: PageOverridesView | null;
}) {
  // Not compiled by the React Compiler. Until audit N-R12 the four
  // `exhaustive-deps` suppressions below made the compiler skip this
  // component silently; compiling it adds ~4.3 KB gzip of memo-cache code
  // to the reader's first-load chunk (141.5 → 145.9 KB, over the 145 KB
  // ceiling in `scripts/check-bundle-size.mjs`) for a component whose
  // hot paths are already memoized by hand. The page views below stay
  // compiled.
  "use no memo";
  const router = useRouter();
  const init = useReaderStore((s) => s.init);
  const { currentPage, storeReady } = useSeededPage({
    issueId,
    initialPage,
    totalPages,
  });
  const fitMode = useReaderStore((s) => s.fitMode);
  const viewMode = useReaderStore((s) => s.viewMode);
  const direction = useReaderStore((s) => s.direction);
  const brightness = useReaderStore((s) => s.brightness);
  const sepia = useReaderStore((s) => s.sepia);
  const grayscale = useReaderStore((s) => s.grayscale);
  const invert = useReaderStore((s) => s.invert);
  const warmth = useReaderStore((s) => s.warmth);
  const contrast = useReaderStore((s) => s.contrast);
  const coverSolo = useReaderStore((s) => s.coverSolo);
  const setPage = useReaderStore((s) => s.setPage);
  const nextPage = useReaderStore((s) => s.nextPage);
  const prevPage = useReaderStore((s) => s.prevPage);
  const cycleFitMode = useReaderStore((s) => s.cycleFitMode);
  const cycleViewMode = useReaderStore((s) => s.cycleViewMode);
  const toggleChrome = useReaderStore((s) => s.toggleChrome);
  const togglePageStrip = useReaderStore((s) => s.togglePageStrip);
  const chromeVisible = useReaderStore((s) => s.chromeVisible);
  const pageStripVisible = useReaderStore((s) => s.pageStripVisible);
  const dismissChrome = useReaderStore((s) => s.dismissChrome);
  const toggleMarkersHidden = useReaderStore((s) => s.toggleMarkersHidden);
  const beginMarkerEdit = useReaderStore((s) => s.beginMarkerEdit);
  const setMarkerMode = useReaderStore((s) => s.setMarkerMode);
  const markerModeForKeybinds = useReaderStore((s) => s.markerMode);
  const pendingMarkerForKeybinds = useReaderStore((s) => s.pendingMarker);
  // Mount the lazy marker editor once a marker edit first opens, then keep
  // it mounted so the Sheet's close animation plays and re-opens are
  // instant ("adjust state during render" recipe — no effect).
  const [markerEditorMounted, setMarkerEditorMounted] = useState(false);
  if (pendingMarkerForKeybinds !== null && !markerEditorMounted) {
    setMarkerEditorMounted(true);
  }
  // Same mount-once recipe for the page-text panel (WP-4.8). Its open
  // flag lives in a tiny standalone store; close it when the reader
  // unmounts so the next issue doesn't open with the panel up.
  const pageTextOpen = usePageTextPanel((s) => s.open);
  const togglePageText = usePageTextPanel((s) => s.toggle);
  const [pageTextMounted, setPageTextMounted] = useState(false);
  if (pageTextOpen && !pageTextMounted) {
    setPageTextMounted(true);
  }
  useEffect(
    () => () => {
      const panel = usePageTextPanel.getState();
      panel.setOpen(false);
      // The per-page first lines behind the image alts are issue-scoped;
      // drop them so the map does not grow across issues.
      panel.clearFirstText();
    },
    [],
  );
  // Same recipe for the marker drawer (WP-5.2).
  const markerDrawerOpen = useMarkerDrawer((s) => s.open);
  const toggleMarkerDrawer = useMarkerDrawer((s) => s.toggle);
  const [markerDrawerMounted, setMarkerDrawerMounted] = useState(false);
  if (markerDrawerOpen && !markerDrawerMounted) {
    setMarkerDrawerMounted(true);
  }
  useEffect(() => () => useMarkerDrawer.getState().setOpen(false), []);
  // And for the page wall.
  const pageWallOpen = usePageWall((s) => s.open);
  const [pageWallMounted, setPageWallMounted] = useState(false);
  if (pageWallOpen && !pageWallMounted) {
    setPageWallMounted(true);
  }
  useEffect(() => () => usePageWall.getState().setOpen(false), []);

  // First-run orientation overlay (audit C5). Read the localStorage flag
  // via useSyncExternalStore so it's SSR-safe (server snapshot = "seen",
  // no hydration flash, no setState-in-effect). Dismissal marks the
  // global flag and flips local state so it disappears immediately and
  // never returns.
  const firstRunSeen = useSyncExternalStore(
    subscribeReaderFirstRun,
    hasSeenReaderFirstRun,
    readerFirstRunServerSnapshot,
  );
  const [firstRunDismissed, setFirstRunDismissed] = useState(false);
  const showFirstRun = !firstRunSeen && !firstRunDismissed;
  const dismissFirstRun = useCallback(() => {
    markReaderFirstRunSeen();
    setFirstRunDismissed(true);
  }, []);

  // Per-issue marker fetch — drives the overlay, the page-strip dots,
  // and the bookmark toggle's "is this page already bookmarked?"
  // lookup. One round-trip, shared via TanStack Query cache.
  const issueMarkers = useIssueMarkers(issueId);
  // Prefetch the "what's next?" target on mount so the `Shift+N` keybind
  // (and the M4 end-of-issue card) can navigate without waiting on a
  // round-trip. The hook handles the CBL > series > none resolution
  // server-side; the client just consumes the result.
  const listContext = {
    cbl: cblSavedViewId,
    collection: collectionId,
    via: viaViewId,
  };
  const overridden = nextUpOverride !== undefined;
  const liveNextUp = useNextUp(issueId, listContext, { enabled: !overridden });
  const nextUp = useMemo(
    () =>
      overridden
        ? {
            data: nextUpOverride ?? NO_NEXT_UP,
            isLoading: false,
            isError: false,
            refetch: () => Promise.resolve(),
          }
        : liveNextUp,
    [liveNextUp, nextUpOverride, overridden],
  );
  // Post-audit T2.6: the end card / webtoon footer show a Retry when the
  // resolver failed instead of claiming "You're caught up".
  const retryNextUp = useCallback(() => {
    void nextUp.refetch();
  }, [nextUp]);
  // CBL self-healing: when the server tells us `?cbl=<id>` pointed at a
  // CBL the current issue isn't in (entry deleted, shared link from a
  // sibling list, etc.), strip the dead param from the URL so a refresh
  // / shared link doesn't carry it forward. `router.replace` keeps the
  // browser history clean. Render-phase setState-style guard: a state
  // flag prevents repeated replaces if the resolver's data sticks
  // around in cache across renders.
  // End-of-issue Wrap up: rating + closing note for the issue just
  // finished, plus a per-kind tally of its markers (same payload the
  // overlay renders). Optimistic local state; the hooks toast on error
  // and the state rolls back.
  const wrapUpEnabled = !!seriesSlug && !!issueSlug;
  const setRatingMut = useSetIssueRating(seriesSlug ?? "", issueSlug ?? "");
  const setNoteMut = useSetIssueNote(seriesSlug ?? "", issueSlug ?? "");
  const [userRating, setUserRating] = useState<number | null>(
    initialUserRating,
  );
  const [userNote, setUserNote] = useState<string | null>(initialUserNote);
  const onRate = useCallback(
    (next: number | null) => {
      setUserRating((prev) => {
        setRatingMut.mutate(
          { rating: next },
          { onError: () => setUserRating(prev) },
        );
        return next;
      });
    },
    [setRatingMut],
  );
  const onSaveNote = useCallback(
    (body: string | null) => {
      setUserNote((prev) => {
        setNoteMut.mutate(
          { body },
          {
            onSuccess: (view) => setUserNote(view?.body ?? null),
            onError: () => setUserNote(prev),
          },
        );
        return body;
      });
    },
    [setNoteMut],
  );
  const markerCounts = useMemo(
    () => summarizeMarkers(issueMarkers.data?.items),
    [issueMarkers.data],
  );
  // A `?cbl=` or `?via=` the server no longer recognises is dropped from
  // the URL. An effect, one param at a time: removing `cbl` re-renders
  // with the next answer, which may then flag `via`.
  const staleParam =
    cblSavedViewId && nextUp.data?.cbl_param_was_stale === true
      ? "cbl"
      : viaViewId && nextUp.data?.via_param_was_stale === true
        ? "via"
        : null;
  useEffect(() => {
    if (!staleParam) return;
    const url = new URL(window.location.href);
    if (!url.searchParams.has(staleParam)) return;
    url.searchParams.delete(staleParam);
    router.replace(url.pathname + url.search);
  }, [staleParam, router]);
  // Collection self-healing (post-audit D7): the collection was edited
  // mid-read and no longer contains this issue, so the resolver fell
  // back to series order. Say so once, then drop the dead param the
  // same way the CBL scrub does. Effect (not render-phase) because the
  // toast is a side effect; the ref keeps strict-mode double-invocation
  // and refetches from repeating it.
  const collectionStale =
    !!collectionId && nextUp.data?.collection_param_was_stale === true;
  const collectionScrubbed = useRef(false);
  useEffect(() => {
    if (!collectionStale || collectionScrubbed.current) return;
    collectionScrubbed.current = true;
    toast.info("This collection changed — continuing in series order.");
    const url = new URL(window.location.href);
    url.searchParams.delete("collection");
    router.replace(url.pathname + url.search);
  }, [collectionStale, router]);
  const goNextIssue = useCallback(() => {
    const data = nextUp.data;
    if (!data || !data.target) {
      // Either the resolver hasn't loaded yet, or it returned source =
      // "none" — both translate to "nothing to do" from the user's POV.
      // A soft toast keeps the action discoverable instead of feeling
      // broken when the user mashes the key on the last issue.
      if (data && data.source === "none") {
        toast.message("You're caught up — no next issue.");
      }
      return;
    }
    if (onNextIssue) {
      onNextIssue(data.target);
      return;
    }
    // Forward the list context only when the resolver also picked that
    // list — a series fallback means the user is no longer following it
    // and the next read should reset to series-only context. Replace, not
    // push (audit U-02): one reader entry however many issues are read,
    // so the exit still goes back to where reading started.
    const target = data.target;
    const go = (cbl: string | null, via: string | null) => {
      const href = readerUrl(target, {
        cbl,
        collection: data.source === "collection" ? collectionId : null,
        via,
      });
      noteReplace(href);
      router.replace(href);
    };
    // Linked reading lists: the target is in the next part, or back in
    // the list an event is part of — read it with that list's view.
    const sw = data.switch_to;
    if (sw?.collection) {
      // Back to the collection the list was read from as a detour.
      const href = readerUrl(target, { collection: sw.view_id });
      noteReplace(href);
      router.replace(href);
      return;
    }
    const listId = sw?.list_id;
    if (sw && listId) {
      // Loaded on use: it is only needed at a list switch, and a static
      // import puts the view-ensuring mutation in first-load JS (bundle
      // budget, `lazy.tsx`).
      void import("@/lib/reader/list-context")
        .then((m) => m.ensureListView(listId, sw.view_id))
        .then((v) => {
          if (!v) toast.error(`Couldn't open ${sw.name} as a list.`);
          go(v, null);
        });
      return;
    }
    go(
      data.source === "cbl" ? cblSavedViewId : null,
      data.source === "cbl" ? viaViewId : null,
    );
  }, [
    cblSavedViewId,
    collectionId,
    viaViewId,
    nextUp.data,
    onNextIssue,
    router,
  ]);

  // Symmetric to useNextUp for the `Shift+P` keybind. Pure sequential
  // back-navigation (no finished-state filter); the resolver returns
  // source=none when the user is already at the first issue.
  const prevOverridden = prevUpOverride !== undefined;
  const livePrevUp = usePrevUp(issueId, listContext, {
    enabled: !overridden && !prevOverridden,
  });
  const prevUpData = prevOverridden
    ? (prevUpOverride ?? NO_NEXT_UP)
    : livePrevUp.data;
  const goPrevIssue = useCallback(() => {
    const data = prevUpData;
    if (!data || !data.target) {
      if (data && data.source === "none") {
        toast.message("Already at the first issue.");
      }
      return;
    }
    if (onNextIssue) {
      onNextIssue(data.target);
      return;
    }
    // Replaces the reader entry, as `goNextIssue` does.
    const href = readerUrl(data.target, {
      cbl: data.source === "cbl" ? cblSavedViewId : null,
      collection: data.source === "collection" ? collectionId : null,
    });
    noteReplace(href);
    router.replace(href);
  }, [cblSavedViewId, collectionId, onNextIssue, prevUpData, router]);

  // End-of-issue side panel. Opens only when the user *attempts to
  // advance past* the last page (e.g., right-arrow / spacebar / swipe
  // forward / right-tap zone). Reaching the last page is not by itself
  // a trigger — the panel must never sit on top of the comic the user
  // is still reading. `goNext` does the intercept (see below).
  //
  // Auto-dismiss when the page state moves back below the last page so
  // a `goPrev` after the panel opens closes it cleanly. No once-per-
  // mount gate is needed: the trigger is user-initiated, not implicit.
  // The guard itself lives below, once the spread groups are known —
  // in double-page view the state page is the group's *first* page, so
  // a final pair `[n-2, n-1]` must be judged by its last page.
  const [showEndCard, setShowEndCard] = useState(false);
  const [endCardArmed, setEndCardArmed] = useState(false);
  const dismissEndCard = useCallback(() => setShowEndCard(false), []);
  const continueFromEndCard = useCallback(() => {
    setShowEndCard(false);
    goNextIssue();
  }, [goNextIssue]);
  // "Review" on the Wrap up pane: close the card and open the marker
  // drawer over the last page; paging forward again reopens the card.
  const reviewMarkersFromEndCard = useCallback(() => {
    setShowEndCard(false);
    useMarkerDrawer.getState().setOpen(true);
  }, []);
  const wrapUp: WrapUpProps | undefined = useMemo(
    () =>
      wrapUpEnabled
        ? {
            issueLabel,
            rating: userRating,
            onRate,
            note: userNote,
            onSaveNote,
            noteSaving: setNoteMut.isPending,
            markerCounts,
            onReviewMarkers: reviewMarkersFromEndCard,
          }
        : undefined,
    [
      wrapUpEnabled,
      issueLabel,
      userRating,
      onRate,
      userNote,
      onSaveNote,
      setNoteMut.isPending,
      markerCounts,
      reviewMarkersFromEndCard,
    ],
  );
  // Per-page natural dimensions, populated as pages load — but only for
  // an `<img>` that loaded the original bytes (no `srcSet`): with width
  // variants the browser's natural size follows the variant and the
  // layout, not the page. The last source of `resolvePageSize`, after the
  // server's sizes; the marker editor reads it for Detect text. Stored in
  // a ref so a slider that rebuilds PageImage doesn't re-render here.
  const pageNaturalSize = useRef<
    Map<number, { width: number; height: number }>
  >(new Map());
  // Top-of-page snap state for single/double mode (see the page-change
  // effect below for the full rationale). Declared here so the natural-
  // size handler can re-assert the top once a freshly-turned page
  // decodes. `snapTopRef` stays armed from the page turn until the page
  // loads or the reader scrolls on purpose; `programmaticScrollRef`
  // marks our own `scrollTo` so it isn't mistaken for a user scroll.
  const snapTopRef = useRef(false);
  const programmaticScrollRef = useRef(false);
  const scrollWindowToTop = useCallback(() => {
    if (typeof window === "undefined") return;
    const reduced = window.matchMedia?.(
      "(prefers-reduced-motion: reduce)",
    ).matches;
    programmaticScrollRef.current = true;
    window.scrollTo({
      top: 0,
      left: 0,
      behavior: reduced ? "auto" : "instant",
    });
    requestAnimationFrame(() => {
      programmaticScrollRef.current = false;
    });
  }, []);
  const handleNaturalSize = useCallback(
    (page: number) => (width: number, height: number, original: boolean) => {
      if (original) pageNaturalSize.current.set(page, { width, height });
      // The image just decoded and the wrapper jumped from ~0 to full
      // height. If this is the page we just turned to and the reader
      // hasn't scrolled away on purpose, snap the (possibly drifted)
      // viewport back to the top so every fresh page starts at the top.
      if (
        snapTopRef.current &&
        page === useReaderStore.getState().currentPage
      ) {
        scrollWindowToTop();
      }
    },
    [scrollWindowToTop],
  );

  // Bookmark-toggle helper: looks up an existing page-level bookmark
  // for `currentPage` and creates/deletes accordingly. Used by the
  // `b` keybind so it mirrors the chrome's bookmark button.
  // `b` / `s` keybinds — share one toggle hook with the chrome's
  // BookmarkToggleButton / FavoriteToggleButton (kills the duplicated
  // find-existing → create/delete-with-Undo logic, audit G9). The
  // removal toast copy stays here so the keybind path keeps its exact
  // wording ("Removed bookmark on page N"); "Bookmarked page N" comes from
  // `useCreateMarker`.
  const bookmarkToggle = usePageMarkerToggle(issueId, currentPage, "bookmark");
  const favoriteToggle = usePageMarkerToggle(issueId, currentPage, "favorite");
  const toggleBookmark = useCallback(
    () =>
      bookmarkToggle.toggle({
        removed: `Removed bookmark on page ${currentPage + 1}`,
      }),
    [bookmarkToggle, currentPage],
  );
  const toggleFavorite = useCallback(
    () =>
      favoriteToggle.toggle({
        removed: `Unstarred page ${currentPage + 1}`,
      }),
    [favoriteToggle, currentPage],
  );

  const initialDirection = useMemo<Direction>(
    () =>
      detectDirection(
        manga,
        userDefaultDirection,
        libraryDefaultDirection,
        seriesReadingDirection,
      ),
    [
      manga,
      userDefaultDirection,
      libraryDefaultDirection,
      seriesReadingDirection,
    ],
  );
  // Series `ttb` > user default > auto-detection on first mount; per-series
  // localStorage still wins over all of them (see store.init).
  const initialViewMode = useMemo<ViewMode>(
    () =>
      detectInitialViewMode(pages, userDefaultViewMode, seriesReadingDirection),
    [pages, userDefaultViewMode, seriesReadingDirection],
  );
  // No account default → null, and `init` picks from the viewport
  // (`autoFitMode`: Screen fit on a wide window, width on a phone).
  const initialFitMode: FitMode | null = userDefaultFitMode ?? null;
  const openingPage = pages[Math.max(0, Math.min(totalPages - 1, initialPage))];
  const initialPageAspect =
    openingPage?.image_width && openingPage.image_height
      ? openingPage.image_width / openingPage.image_height
      : null;

  // Per-series overrides follow the account (post-audit T4.4): install the
  // network sender before `init` can queue an adoption push, and send
  // whatever is still batched when the reader unmounts.
  useEffect(() => {
    setSeriesPrefTransport((sid, patch) =>
      apiMutate<SeriesReaderPrefsView>({
        path: `/me/series/${encodeURIComponent(sid)}/reader-prefs`,
        method: "PUT",
        body: patch,
      }),
    );
    return () => {
      flushSeriesPrefs();
      setSeriesPrefTransport(null);
    };
  }, []);

  // The global display prefs follow the account the same way (F7): one
  // coalesced PATCH `/me/preferences` per burst of slider changes, sent
  // through the account mutation so the cached `me` refreshes for every
  // `useMe()` consumer and a failure surfaces as the usual error toast
  // (one toast per burst via `toastId`, not one per slider tick). The
  // local cache already holds the change; the sync module re-queues a
  // failed patch for the next push.
  const updatePreferences = useUpdatePreferences({
    silent: true,
    toastId: "reader-account-prefs",
  });
  const pushPreferences = updatePreferences.mutateAsync;
  useEffect(() => {
    setAccountPrefTransport((patch) => pushPreferences(patch));
    return () => {
      flushAccountPrefs();
      setAccountPrefTransport(null);
    };
  }, [pushPreferences]);

  // Initial mount: hydrate the store from props (see `useSeededPage`).
  useEffect(() => {
    init({
      issueId,
      seriesId,
      totalPages,
      initialPage,
      initialDirection,
      initialViewMode,
      initialFitMode,
      initialPageAspect,
      initialPageStripVisible: userDefaultPageStrip,
      initialCoverSolo: userDefaultCoverSolo,
      serverSeriesPrefs,
      serverAccountPrefs: userReaderPrefs,
    });
  }, [
    init,
    issueId,
    seriesId,
    totalPages,
    initialPage,
    initialDirection,
    initialViewMode,
    initialFitMode,
    initialPageAspect,
    userDefaultPageStrip,
    userDefaultCoverSolo,
    serverSeriesPrefs,
    userReaderPrefs,
  ]);

  // Resolve user → defaults at mount; pinned in a ref so the listener below
  // doesn't churn when the keymap object identity changes.
  const bindings = useMemo(() => resolveKeybinds(userKeybinds), [userKeybinds]);

  // Spread-group derivation (Phase B). In double-page view we navigate
  // between groups (a solo cover, a pair, a solo spread) instead of raw
  // page indices, so a {4,5} pair never lands on {5,6} on the next flip.
  // Single + webtoon modes don't pair pages and use the raw `currentPage`
  // for navigation as before.
  // WP-4.3: the user's manual spread controls win over `double_page` +
  // aspect detection.
  const spreadOverrides = useSpreadOverrides(
    issueId,
    initialPageOverrides,
    storedPageOverrides,
  );
  const groups = useMemo<ReadonlyArray<SpreadGroup>>(
    () =>
      computeSpreadGroups(pages, {
        coverSolo,
        totalPages,
        overrides: spreadOverrides,
      }),
    [pages, coverSolo, totalPages, spreadOverrides],
  );
  const currentGroupIdx = useMemo(
    () => groupIndexForPage(groups, currentPage),
    [groups, currentPage],
  );
  const visiblePages = useMemo<readonly number[]>(
    () => groups[currentGroupIdx] ?? [currentPage],
    [groups, currentGroupIdx, currentPage],
  );
  // Furthest page on screen (post-audit T1.4). Only double-page view
  // shows more than the state page; single/webtoon render `currentPage`
  // alone even though `groups` is always derived.
  const furthestVisiblePage =
    viewMode === "double" && visiblePages.length > 0
      ? Math.max(currentPage, ...visiblePages)
      : currentPage;
  const onLastVisiblePage = furthestVisiblePage >= totalPages - 1;
  if (showEndCard && !onLastVisiblePage) {
    setShowEndCard(false);
  }
  // The card is a lazy chunk (`./lazy`). Mount it — closed — once the
  // reader is within two pages of the end (or it is asked to open), and
  // keep it mounted, so its chunk is loaded and the slide-in animation
  // plays from the closed state when the user pages past the end.
  const nearEnd = furthestVisiblePage >= totalPages - 2;
  if (!endCardArmed && (nearEnd || showEndCard)) {
    setEndCardArmed(true);
  }

  // Optional visual effects (Settings → Theme → Effects). Page curl
  // takes over adjacent key / click / tap-zone turns in paged mode on
  // fine-pointer devices (`usePageCurl`); swipes, jumps and everything
  // else keep the page-turn animation below, which steps aside via
  // `skip` for the turns the curl animates.
  const ambientGlowOn = useVisualEffect("ambient_glow");
  const pageCurlOn = useVisualEffect("page_curl");
  const pageCurl = usePageCurl({
    enabled:
      pageCurlOn && viewMode !== "webtoon" && markerModeForKeybinds === "idle",
    position: viewMode === "double" ? currentGroupIdx : currentPage,
    direction,
  });

  // Direction-aware navigation. In RTL, "next" should respond to ← and the
  // right tap zone (so a swipe-right feels like turning the page forward).
  //
  // End-of-issue intercept: when the user attempts to advance past the
  // last page (or last spread-group in double mode), open the
  // EndOfIssueCard side panel instead of no-opping. Don't hijack while
  // a marker is in flight — same suppression rule the rest of the
  // reader uses for incidental UI.
  const goNext = useCallback(() => {
    const markerActive =
      markerModeForKeybinds !== "idle" || pendingMarkerForKeybinds !== null;
    if (viewMode === "double" && groups.length > 0) {
      const atLastGroup = currentGroupIdx >= groups.length - 1;
      if (atLastGroup) {
        if (!markerActive) setShowEndCard(true);
        return;
      }
      const target = currentGroupIdx + 1;
      setPage(firstPageOfGroup(groups, target));
    } else {
      const atLastPage = totalPages > 0 && currentPage >= totalPages - 1;
      if (atLastPage) {
        if (!markerActive) setShowEndCard(true);
        return;
      }
      nextPage();
    }
  }, [
    viewMode,
    groups,
    currentGroupIdx,
    currentPage,
    totalPages,
    markerModeForKeybinds,
    pendingMarkerForKeybinds,
    setPage,
    nextPage,
  ]);
  const goPrev = useCallback(() => {
    if (viewMode === "double" && groups.length > 0) {
      const target = Math.max(0, currentGroupIdx - 1);
      setPage(firstPageOfGroup(groups, target));
    } else {
      prevPage();
    }
  }, [viewMode, groups, currentGroupIdx, setPage, prevPage]);
  // Non-swipe turns (keys, tap zones) arm the page curl first; the swipe
  // gesture calls goNext / goPrev directly (animated by the drag itself
  // under `useDragTurn`, or by the regular slide under reduced motion).
  const { arm: armCurl } = pageCurl;
  const turnNext = useCallback(() => {
    armCurl(true);
    goNext();
  }, [armCurl, goNext]);
  const turnPrev = useCallback(() => {
    armCurl(false);
    goPrev();
  }, [armCurl, goPrev]);
  const onLeftZone = direction === "rtl" ? turnNext : turnPrev;
  const onRightZone = direction === "rtl" ? turnPrev : turnNext;

  // Drag-to-turn with momentum (single / double view): the page follows
  // the finger, a flick or a drag past ~30% of the width turns, anything
  // else springs back. The gesture stays in `useReaderGestures` below;
  // this hook owns the motion of `dragTrackRef` (see use-drag-turn.ts).
  // Off under reduced motion — swipes then just turn.
  const reducedMotion = useReducedMotion();
  const dragTrackRef = useRef<HTMLDivElement>(null);
  const dragPosition = viewMode === "double" ? currentGroupIdx : currentPage;
  const dragTurn = useDragTurn({
    enabled:
      viewMode !== "webtoon" &&
      !reducedMotion &&
      markerModeForKeybinds === "idle" &&
      pendingMarkerForKeybinds === null,
    position: dragPosition,
    canNext:
      viewMode === "double"
        ? currentGroupIdx < groups.length - 1
        : currentPage < totalPages - 1,
    canPrev: dragPosition > 0,
    direction,
    onNext: goNext,
    onPrev: goPrev,
    trackRef: dragTrackRef,
    warm: preloadDragTurnPeek,
  });

  // v0.3.44 / v0.3.45 page-turn animation. Webtoon mode skips
  // entirely (continuous scroll is its own animation). The hook
  // also gates on `prefers-reduced-motion` internally. Turns the page
  // curl or a drag already animated skip it.
  const { skipTransition: curlSkip } = pageCurl;
  const { consumeSkip: dragSkip } = dragTurn;
  const skipTransition = useCallback(
    () => curlSkip() || dragSkip(),
    [curlSkip, dragSkip],
  );
  const pageTransition = usePageTransition({
    currentPage,
    direction,
    mode:
      viewMode === "webtoon" ? "off" : (userDefaultPageAnimation ?? "slide"),
    skip: skipTransition,
  });

  // Bookmark-page list precomputed for the keymap hook's
  // `nextBookmark` / `prevBookmark` jumps. Sorted ascending so the
  // `find` / linear walk inside the hook can short-circuit.
  const bookmarkPages = useMemo<readonly number[]>(
    () =>
      (issueMarkers.data?.items ?? [])
        .filter((m) => m.kind === "bookmark")
        .map((m) => m.page_index)
        .sort((a, b) => a - b),
    [issueMarkers.data],
  );

  // The keymap's `quitReader` action either dismisses the end-card
  // (first Esc) or exits the reader (subsequent Esc). The hook only
  // owns dispatch; this component owns the end-card visibility and the
  // exit. Every exit control (chrome, end card, webtoon footer) calls this:
  // back to the page reading started from, or the issue page on a cold
  // load (`exitReader`).
  const handleQuitReader = useCallback(() => {
    if (onExit) onExit();
    else exitReader(router, exitUrl);
  }, [exitUrl, onExit, router]);

  // `addNote` / `startHighlight` keymap actions are forwarded through
  // these wrappers so the hook doesn't need to know about the marker
  // store's `beginMarkerEdit` / `setMarkerMode` shape.
  const beginAddNote = useCallback(() => {
    beginMarkerEdit({
      kind: "note",
      page_index: currentPage,
      region: null,
      selection: null,
      body: "",
      is_favorite: false,
      tags: [],
    });
  }, [beginMarkerEdit, currentPage]);
  const beginHighlight = useCallback(() => {
    setMarkerMode("select-rect");
  }, [setMarkerMode]);
  const beginCaptureText = useCallback(() => {
    setMarkerMode("select-text");
  }, [setMarkerMode]);

  // `toggleMarkersHidden` from the store flips visibility silently;
  // the keymap wants a toast confirming the new state (the visual
  // delta isn't obvious with few markers on the current page).
  const toggleMarkersHiddenWithToast = useCallback(() => {
    toggleMarkersHidden();
    const nowHidden = useReaderStore.getState().markersHidden;
    toast.message(nowHidden ? "Markers hidden" : "Markers shown");
  }, [toggleMarkersHidden]);

  // Reader keymap — §7.4 (M7.5). Bindings already resolved against
  // user prefs above; the hook owns the global keydown listener,
  // `g g` / `Shift+G` vim aliases, RTL arrow-key flip, and end-card
  // Esc-then-exit two-step. Marker-mode active state suppresses
  // page-nav so a highlight drag isn't interrupted; the marker
  // overlay's capture-phase handler still owns Esc in that mode.
  // Transform zoom (audit C9, WP-4.2). Single- and double-page view;
  // resets on fit / view / marker-mode change (the last so a CSS
  // transform never desyncs the offset-positioned MarkerOverlay while
  // drawing) and — unless the "keep zoom between pages" preference is on
  // — on page turn. `+`/`-` walk a discrete ladder and re-center;
  // ctrl+wheel / trackpad pinch zooms continuously at the cursor; the
  // drag-to-pan clamps the offset to the page edges.
  const [zoom, setZoom] = useState<ZoomState>(ZOOM_IDENTITY);
  const zoomPersist = useReaderStore((s) => s.zoomPersist);
  // Overflow (audit C4): a fit=height/original page rendered wider/taller
  // than the viewport. Reported up from SinglePageView; makes a drag pan
  // the page (rather than turn it) so the cropped sides are reachable.
  const [overflowing, setOverflowing] = useState(false);
  // Kept fresh for the gesture callbacks (which close over stale state).
  const zoomRef = useRef(zoom);
  useEffect(() => {
    zoomRef.current = zoom;
  }, [zoom]);
  // Rendered content vs visible-box sizes for clamping the pan — owned
  // by SinglePageView (it has the img + wrapper refs), read here.
  const panMetricsRef = useRef<{
    content: { w: number; h: number };
    container: { w: number; h: number };
  }>({ content: { w: 0, h: 0 }, container: { w: 0, h: 0 } });
  const panStartRef = useRef<{ x: number; y: number }>({ x: 0, y: 0 });

  const zoomIn = useCallback(
    () => setZoom((z) => ({ scale: nextZoomStep(z.scale, "in"), ...RECENTER })),
    [],
  );
  const zoomOut = useCallback(
    () =>
      setZoom((z) => ({ scale: nextZoomStep(z.scale, "out"), ...RECENTER })),
    [],
  );
  const zoomReset = useCallback(() => setZoom(ZOOM_IDENTITY), []);
  // Double-tap / double-click toggles 1× ↔ 2× at the tapped point.
  const zoomToggleAt = useCallback(
    (rectX: number, rectY: number, rect: { w: number; h: number }) => {
      setZoom((z) =>
        z.scale > 1
          ? ZOOM_IDENTITY
          : {
              scale: DOUBLE_TAP_ZOOM,
              offset: { x: 0, y: 0 },
              origin: zoomOriginPercent(rectX, rectY, rect),
            },
      );
    },
    [],
  );

  // Pan (C4/C9). The gesture hook forwards drag movement here so panning
  // works *through* the TapZones overlay: drags bubble up to the gesture
  // container while taps stay with the zones.
  // Overflow-pan is single-page only (a wide double-page pair scrolls
  // natively); gating on the view also stops a stale single-view
  // `overflowing` from hijacking drags after a switch to double.
  const panActive =
    (zoom.scale > 1 || (viewMode === "single" && overflowing)) &&
    markerModeForKeybinds === "idle";
  const onPanStart = useCallback(() => {
    panStartRef.current = zoomRef.current.offset;
  }, []);
  const onPan = useCallback((dx: number, dy: number) => {
    const { content, container } = panMetricsRef.current;
    const raw = {
      x: panStartRef.current.x + dx,
      y: panStartRef.current.y + dy,
    };
    setZoom((z) => ({
      ...z,
      // Zoomed: exact origin-aware clamp (double-tap / page-turn carry
      // pin a non-center origin). 1× overflow: natural-size clamp.
      offset:
        z.scale > 1
          ? clampZoomPan(raw, z.scale, z.origin, container)
          : clampPan(raw, content, container),
    }));
  }, []);

  // The zoom surface is whichever view element carries `data-zoom-surface`;
  // its untransformed layout box is its parent's rect origin + its own
  // offset size (getBoundingClientRect on the surface itself would
  // include the transform). Shared by the wheel and the touch-pinch paths.
  const zoomSurfaceBox = useCallback(() => {
    const surface = gestureRef.current?.querySelector<HTMLElement>(
      "[data-zoom-surface]",
    );
    const parent = surface?.parentElement;
    if (!surface || !parent) return null;
    const r = parent.getBoundingClientRect();
    return {
      left: r.left,
      top: r.top,
      w: surface.offsetWidth,
      h: surface.offsetHeight,
    };
  }, []);
  // Ctrl+wheel / trackpad-pinch zoom at the cursor (audit UX-3).
  const onZoomTo = useCallback(
    (scale: number, clientX: number, clientY: number) => {
      const s = zoomSurfaceBox();
      if (!s) return;
      setZoom((z) =>
        zoomAboutPoint(
          z,
          scale,
          { x: clientX - s.left, y: clientY - s.top },
          { w: s.w, h: s.h },
        ),
      );
    },
    [zoomSurfaceBox],
  );

  // Reset transient zoom/pan when the fit / view / marker-mode key
  // changes, and carry-or-reset it on a page turn (`zoomAfterPageTurn`:
  // 1× unless "keep zoom between pages" is on) — React's "adjust state
  // during render" recipe (no effect, no extra paint). The marker-mode
  // reset also sidesteps the CSS-transform-vs-offset-positioned-overlay
  // desync while drawing.
  const zoomResetKey = `${fitMode}|${viewMode}|${markerModeForKeybinds}`;
  const [zoomKey, setZoomKey] = useState({
    mode: zoomResetKey,
    page: currentPage,
  });
  if (zoomKey.mode !== zoomResetKey || zoomKey.page !== currentPage) {
    const next =
      zoomKey.mode !== zoomResetKey
        ? ZOOM_IDENTITY
        : zoomAfterPageTurn(zoom, zoomPersist, direction);
    setZoomKey({ mode: zoomResetKey, page: currentPage });
    if (!sameZoom(next, zoom)) setZoom(next);
  }

  useReaderKeymap({
    bindings,
    viewMode,
    direction,
    groups,
    totalPages,
    currentPage,
    markerActive:
      markerModeForKeybinds !== "idle" || pendingMarkerForKeybinds !== null,
    modalOpen: pageWallOpen,
    showEndCard,
    chromeOrStripVisible: chromeVisible || pageStripVisible,
    bookmarkPages,
    setPage,
    onNext: turnNext,
    onPrev: turnPrev,
    onNextIssue: goNextIssue,
    onPrevIssue: goPrevIssue,
    toggleChrome,
    cycleFitMode,
    cycleViewMode,
    zoomIn,
    zoomOut,
    zoomReset,
    togglePageStrip,
    toggleBookmark,
    toggleFavorite,
    toggleMarkersHidden: toggleMarkersHiddenWithToast,
    beginAddNote,
    beginHighlight,
    beginCaptureText,
    togglePageText,
    toggleMarkerDrawer,
    onQuitReader: handleQuitReader,
    onDismissEndCard: dismissEndCard,
    onCollapseChrome: dismissChrome,
  });

  // Peek mode: when on, both the progress write and the session
  // tracker no-op. Starts from the `?peek=1` URL flag (set by bookmark
  // "Jump to page" navigation) and stays on until the user clicks
  // "Continue from here" in the peek banner — no timeout, fully
  // user-controlled. Flipping it off re-runs the progress effect
  // (peek is in its deps), which fires a fresh write at the current
  // page so the user's resume position is captured immediately.
  const [peekActive, setPeekActive] = useState<boolean>(initialPeek);
  const exitPeek = useCallback(() => {
    setPeekActive(false);
    // Drop `?peek=1` from the URL so a refresh / shared link doesn't
    // re-enable peek for the same session. `router.replace` keeps the
    // browser history clean.
    if (typeof window !== "undefined") {
      const url = new URL(window.location.href);
      if (url.searchParams.has("peek")) {
        url.searchParams.delete("peek");
        router.replace(url.pathname + url.search);
      }
    }
  }, [router]);
  const suppressWrites = incognito || peekActive;

  // Finishing moment: the finished count, captured once per issue as the
  // end nears (before this read's finishing write lands) — the ring
  // animates from it to now. Reading through a reading list (CBL) it's
  // the list's progress (read of the entries in your library), else the
  // series'. Online only; the offline reader has neither endpoint.
  const online = endCardArmed && nextUpOverride === undefined;
  const cblListId =
    nextUp.data?.source === "cbl" ? (nextUp.data.cbl_list_id ?? null) : null;
  const listProgressQ = useCblList(online && cblListId ? cblListId : "");
  // The list's own (renameable) name reads better than the imported CBL
  // title ("[Marvel] … (WEB-CBRO)"); the CBL title is the fallback.
  const listViewQ = useSavedView(
    online && cblListId && cblSavedViewId ? cblSavedViewId : "",
  );
  // Reading through a collection, next-up carries the collection's own
  // finished count (taken before this read's finishing write lands).
  const collectionCounts =
    nextUp.data?.source === "collection" &&
    nextUp.data.collection_finished != null &&
    nextUp.data.collection_total
      ? {
          name: nextUp.data.collection_name ?? "",
          finished: nextUp.data.collection_finished,
          total: nextUp.data.collection_total,
        }
      : null;
  const seriesProgressQ = useSeries(
    online && !cblListId && !collectionCounts && seriesId ? seriesId : "",
  );
  const [seriesSnap, setSeriesSnap] = useState<{
    issueId: string;
    scope: FinishScope;
    name: string;
    finished: number;
    total: number;
  } | null>(null);
  // Opened from a list (`?cbl=`): wait for next-up to say whether the
  // list applies before falling back to the series.
  const listPending = (!!cblSavedViewId || !!collectionId) && !nextUp.data;
  if (seriesSnap?.issueId !== issueId && !listPending) {
    const list = cblListId ? listProgressQ.data : undefined;
    const summary =
      cblListId || collectionCounts
        ? undefined
        : seriesProgressQ.data?.progress_summary;
    if (online && collectionCounts) {
      setSeriesSnap({ issueId, scope: "collection", ...collectionCounts });
    } else if (list && !listProgressQ.isFetching) {
      setSeriesSnap({
        issueId,
        scope: "list",
        name: nextUp.data?.cbl_list_name ?? list.parsed_name,
        finished: list.stats.read_count,
        total: list.stats.matched,
      });
    } else if (summary && !seriesProgressQ.isFetching) {
      setSeriesSnap({
        issueId,
        scope: "series",
        name: seriesProgressQ.data?.name ?? "",
        finished: summary.finished,
        total: summary.total,
      });
    }
  }
  const snap = seriesSnap?.issueId === issueId ? seriesSnap : null;
  const finishedMoment = useMemo(
    () => ({
      issueLabel,
      progress: seriesFinishProgress(
        (snap?.scope === "list" ? listViewQ.data?.name : null) ??
          snap?.name ??
          "",
        snap,
        !initiallyFinished && !suppressWrites,
        snap?.scope,
      ),
    }),
    [issueLabel, snap, initiallyFinished, suppressWrites, listViewQ.data?.name],
  );

  useReaderProgressWrite({
    issueId,
    currentPage,
    initialPage,
    initialRun,
    restartRun,
    totalPages,
    // A final spread pair finishes the issue even though the resume
    // anchor stays on its first page (post-audit T1.4).
    furthestPage: furthestVisiblePage,
    incognito: suppressWrites,
    // Webtoon scroll-tracking drives `currentPage` both ways; persist a
    // monotonic high-water page so a scroll-up can't regress progress
    // (audit risk #5). Single/double keep raw writes — jumps are intent.
    monotonic: viewMode === "webtoon",
    ready: storeReady,
  });

  // M6a — capture the reading session (idempotent 30s heartbeat + final
  // flush). Coexists with the per-page progress write above; one source
  // (currentPage), two sinks (progress immediate / session aggregator).
  // Pass `visiblePages` so paired pages both count toward the session
  // envelope (start/end/distinct) in double-page mode.
  useReadingSession({
    issueId,
    totalPages,
    currentPage,
    viewMode,
    visiblePages,
    trackingEnabled: activityTrackingEnabled && !suppressWrites,
    minActiveMs: readingMinActiveMs,
    minPages: readingMinPages,
    idleMs: readingIdleMs,
    ready: storeReady,
  });

  useReaderPrefetch({
    issueId,
    totalPages,
    currentPage,
    currentGroupIdx,
    groups,
    viewMode,
    // FEP-1: warm the same variant the visible <img> will pick so the
    // decode-and-retain cache hits by exact URL. Original-fit and zoom
    // read full-res, so warms follow suit.
    pageWidths: pages.map((p) => p.image_width ?? null),
    variantsEnabled: fitMode !== "original" && zoom.scale === 1,
    urlVersion: pageUrlVersion,
  });

  // Reset scroll on page change in single/double mode so each new page
  // starts at the top. Webtoon manages its own scroll position via the
  // continuous-scroll layout.
  //
  // `snapTopRef` stays armed from the page turn until either (a) the new
  // page's image finishes decoding — at which point `handleNaturalSize`
  // re-asserts the top, because the wrapper only grows to full height on
  // load and a slow decode could otherwise leave the viewport parked
  // mid-page — or (b) the reader scrolls on purpose, which disarms it so
  // we never yank a deliberately-scrolled reader back to the top.
  useEffect(() => {
    if (viewMode === "webtoon") return;
    snapTopRef.current = true;
    scrollWindowToTop();
  }, [currentPage, viewMode, scrollWindowToTop]);
  useEffect(() => {
    if (viewMode === "webtoon") return;
    const onScroll = () => {
      if (programmaticScrollRef.current) return;
      snapTopRef.current = false;
    };
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => window.removeEventListener("scroll", onScroll);
  }, [viewMode]);

  // Tailwind v4 preflight applies `max-width: 100%; height: auto` to every
  // `<img>`, which makes a naive empty-class "original" identical to
  // "max-w-full h-auto" for any page narrower than the viewport. Each mode
  // therefore overrides the preflight explicitly so the three behaviors
  // are actually distinct:
  //
  //   - width   → always fills viewport width (scales up if narrower).
  //               In double-page view the pair fills viewport width 50/50
  //               (via `paneClass` on the pane wrapper); in webtoon each
  //               image fills viewport width.
  //   - height  → always fills viewport height (overflows horizontally
  //               for wide spreads — body scrolls).
  //   - original → image at its intrinsic pixel size, no constraints.
  //   - contain → the whole page on screen (WP-4.2): width is
  //               `min(available width, safe viewport height × aspect)`,
  //               with the aspect from `--page-ar` (set by PageImage), so
  //               it up- as well as down-scales and the img box stays the
  //               rendered art (marker overlay aligns). Double view caps
  //               each page of a pair at half the viewport; webtoon is
  //               width-fit by construction, so contain falls back to it.
  // `pairLen`: pages in the spread group being laid out (the current
  // one, or a neighbour shown beside it during a drag-to-turn).
  const fitClassFor = (pairLen: number) =>
    fitMode === "width" || (fitMode === "contain" && viewMode === "webtoon")
      ? "w-full h-auto max-w-none"
      : fitMode === "contain"
        ? viewMode === "double" && pairLen === 2
          ? "h-auto max-w-none w-[min(calc(50vw_-_2px),calc((100dvh_-_var(--reader-top)_-_var(--safe-bottom))*var(--page-ar,0.6667)))]"
          : viewMode === "double"
            ? "h-auto max-w-none w-[min(100vw,calc((100dvh_-_var(--reader-top)_-_var(--safe-bottom))*var(--page-ar,0.6667)))]"
            : "h-auto max-w-none w-[min(100%,calc((100dvh_-_var(--reader-top)_-_var(--safe-bottom))*var(--page-ar,0.6667)))]"
        : fitMode === "height"
          ? // Fit-height fills the *safe* viewport, not the raw 100vh — on an
            // iOS PWA (status-bar-translucent + viewport-fit=cover) the top/bottom
            // insets are non-zero, so the page sits in the safe band and the
            // status bar / home indicator land on the black letterbox instead of
            // the art. Off-iOS the insets are 0, so this is exactly 100dvh.
            "h-[calc(100dvh_-_var(--reader-top)_-_var(--safe-bottom))] w-auto max-w-none"
          : "max-w-none w-auto h-auto";
  const fitClass = fitClassFor(visiblePages.length);
  // Double-page panes need different wrapper sizing depending on fitMode.
  // In width mode each pane is forced to share the viewport row (flex-1
  // with min-w-0 so the inner img can shrink); in height/original modes
  // the pane is content-sized so the natural image width drives layout.
  const doublePaneClass =
    fitMode === "width" ? "flex-1 min-w-0" : "inline-block";
  // Solo-page width cap (audit C8): in double-page width-fit mode a lone
  // page (the solo cover or a trailing odd page) otherwise stretches across
  // the whole spread — twice the scale of the paired pages around it, which
  // reads as a jarring zoom on every cover. Cap it to one-page width UNLESS
  // the lone page is itself a spread (wide art that genuinely wants both
  // halves of the opening).
  const soloPaneCapped =
    viewMode === "double" &&
    fitMode === "width" &&
    visiblePages.length === 1 &&
    !isEffectiveSpread(pages, visiblePages[0]!, spreadOverrides);

  // Pages revealed beside the current one while a drag-to-turn is in
  // progress, by visual side (LTR: next on the right; RTL: on the left).
  // Mounted only during the drag.
  let dragPeek: DragPeekPages | null = null;
  if (dragTurn.dragging && viewMode !== "webtoon") {
    const nextPages =
      viewMode === "double"
        ? (groups[currentGroupIdx + 1] ?? null)
        : currentPage + 1 < totalPages
          ? [currentPage + 1]
          : null;
    const prevPages =
      viewMode === "double"
        ? (groups[currentGroupIdx - 1] ?? null)
        : currentPage > 0
          ? [currentPage - 1]
          : null;
    dragPeek =
      direction === "rtl"
        ? { left: nextPages, right: prevPages }
        : { left: prevPages, right: nextPages };
  }
  const peekPaneClass = (group: readonly number[]) =>
    viewMode === "double" &&
    fitMode === "width" &&
    group.length === 1 &&
    !isEffectiveSpread(pages, group[0]!, spreadOverrides)
      ? "w-1/2 min-w-0"
      : doublePaneClass;
  const renderPeek = (side: "left" | "right") => {
    const group = dragPeek?.[side];
    if (!group || group.length === 0) return null;
    return (
      <DragTurnPeek
        side={side}
        pages={group}
        issueId={issueId}
        pageInfos={pages}
        pageUrlVersion={pageUrlVersion}
        direction={direction}
        fitClass={fitClassFor(group.length)}
        paneClass={viewMode === "double" ? peekPaneClass(group) : undefined}
        sizes={viewMode === "double" ? "50vw" : "100vw"}
        variants={fitMode !== "original"}
      />
    );
  };
  const dragPeekNode = dragPeek ? (
    <>
      {renderPeek("left")}
      {renderPeek("right")}
    </>
  ) : null;

  // Gestures: horizontal drag (swipe) for page nav; a two-finger pinch
  // is the reader's transform zoom (audit N-R9, `use-pinch-zoom.ts`) in
  // single + double view so the fixed chrome stays put — the browser
  // used to own it as native page zoom, which scaled the chrome along
  // with the art. Pinch used to cycle fit modes (v0.3.x and earlier);
  // fit-mode toggling stays on the `f` key and the chrome button.
  //
  // Webtoon mode skips swipe and keeps native pinch — vertical scroll
  // is the native interaction there and a transform over the windowed
  // strip is not safe.
  const gestureRef = useRef<HTMLDivElement>(null);
  const pinchEnabled =
    viewMode !== "webtoon" && markerModeForKeybinds === "idle";
  const { isPinching } = usePinchZoom({
    target: gestureRef,
    enabled: pinchEnabled,
    getZoom: () => zoomRef.current,
    setZoom,
    getSurface: zoomSurfaceBox,
  });
  // Disable swipe while the user is drawing a highlight or has a
  // pending marker editor open: `@use-gesture/react` attaches
  // native pointer listeners on this container that fire BEFORE
  // React's synthetic handlers on the SVG overlay, so a horizontal
  // drag in highlight mode was being interpreted as a page-flip
  // swipe. Switching off the gesture entirely is cleaner than
  // racing `stopPropagation` on the native handlers.
  useReaderGestures({
    target: gestureRef,
    enabled:
      markerModeForKeybinds === "idle" && pendingMarkerForKeybinds === null,
    viewMode,
    direction,
    onNext: goNext,
    onPrev: goPrev,
    // When zoomed or a page overflows the viewport, the drag pans the
    // page (the gesture container receives the drag even though the
    // TapZones overlay is the pointer target); otherwise it turns pages.
    panActive,
    onPanStart,
    onPan,
    isPinching,
    onTurnDrag: reducedMotion ? undefined : dragTurn.onTurnDrag,
    onTurnDragEnd: reducedMotion ? undefined : dragTurn.onTurnDragEnd,
  });
  useWheelZoom({
    target: gestureRef,
    enabled: pinchEnabled,
    getScale: () => zoomRef.current.scale,
    onZoomTo,
  });

  return (
    <div
      ref={gestureRef}
      // `touch-action` (see `readerTouchAction`): native vertical scroll
      // stays, the horizontal axis is left for the JS swipe-to-turn
      // handler above, and `pinch-zoom` is dropped only while the
      // reader's own pinch is live (single / double view, no marker
      // being drawn) — webtoon and marker drawing keep native pinch.
      //
      // `overflow-anchor: none` opts the whole reader subtree out of
      // the browser's scroll-anchoring heuristic. Page images carry no
      // reserved height, so a freshly-turned page's wrapper grows from
      // ~0 to full height as the bytes decode; with anchoring on, the
      // browser would scroll *down* to "preserve" the content it had
      // anchored around the (vertically-centered) collapsed placeholder,
      // landing the viewport mid-page. Off, our explicit scroll-to-top
      // stays put and new pages always start at the top.
      // While panning (zoom/overflow) the JS gesture owns the drag, so
      // native pan/scroll drops to "none".
      style={{
        touchAction: readerTouchAction(panActive, pinchEnabled),
        overflowAnchor: "none",
      }}
      // Reader surface token (see globals.css `--reader-bg`): the
      // route-level loading skeleton consumes the same token so the
      // fallback never flashes white before the reader paints.
      data-surface="reader"
      className="bg-reader-bg min-h-screen text-neutral-200"
    >
      {ambientGlowOn && viewMode !== "webtoon" ? (
        // Paged views only: in webtoon mode pages run edge to edge down a
        // scrolling column, so there is no settled page to frame.
        <AmbientGlow
          urls={glowPages(
            viewMode === "double" ? visiblePages : [currentPage],
            direction,
          ).map((p) => pageStripThumb(issueId, p, pageUrlVersion))}
          preloadUrls={glowPages(
            viewMode === "double"
              ? (groups[currentGroupIdx + 1] ?? [])
              : currentPage + 1 < totalPages
                ? [currentPage + 1]
                : [],
            direction,
          ).map((p) => pageStripThumb(issueId, p, pageUrlVersion))}
        />
      ) : null}
      <ReaderSkipLinks
        toggleChromeKey={bindings.toggleChrome}
        pageTextKey={bindings.togglePageText}
      />
      <ReaderChrome
        seriesId={seriesId}
        issueId={issueId}
        exitUrl={exitUrl}
        onExit={handleQuitReader}
        totalPages={totalPages}
        visiblePages={viewMode === "double" ? visiblePages : undefined}
        progressCurrent={viewMode === "double" ? currentGroupIdx : currentPage}
        progressTotal={viewMode === "double" ? groups.length : totalPages}
        incognito={incognito}
        pageUrlVersion={pageUrlVersion}
      />

      {/* Status-bar backing for standalone PWA mode. Fitted pages sit
       * below the safe-area inset, but webtoon scroll and pinch-zoomed
       * pages run artwork under the status bar — this keeps the system
       * glyphs legible. Solid, not a fade: iOS 26 extends a single solid
       * colour at the top edge but blurs over anything multi-coloured
       * (see the `standalone` variant in globals.css), so a gradient here
       * invited the system blur on top of our own fade. Height is
       * `--reader-top`: the inset itself in a browser tab (0 on desktop),
       * and never under 12px in the installed app, because WebKit ignores
       * edge bars 10px or thinner — with `--safe-top` pinned to 0 (iOS
       * 26.1+) and the chrome hidden, the blur ran over the artwork.
       * Pages pad by the same var so the bar never covers fitted art.
       * z-20 keeps it under the chrome (z-30); mirrors PageStrip's
       * `--safe-bottom` bar on the home-indicator side. */}
      <div
        aria-hidden="true"
        className="pointer-events-none fixed inset-x-0 top-0 z-20 h-(--reader-top) bg-black"
      />

      {progressUnavailable && !peekActive && <ProgressUnavailableBanner />}

      {peekActive && (
        // Peek-mode banner. Fixed at the top, below the safe-area
        // inset so it clears the iPhone notch / Dynamic Island. z-30
        // keeps it above the reader content but below modals
        // (MarkerEditor uses z-50). `pointer-events-auto` on the
        // banner so clicks reach the button even when the outer
        // wrapper sets pointer-events for the chrome.
        <div
          className="pointer-events-none fixed inset-x-0 top-0 z-30 flex justify-center px-3 pt-(--safe-top)"
          aria-live="polite"
        >
          <div className="border-border bg-background/95 text-foreground pointer-events-auto mt-3 flex w-full max-w-md items-center gap-3 rounded-lg border px-3 py-2 shadow-lg backdrop-blur">
            <p className="flex-1 text-xs leading-tight">
              <span className="font-medium">Peek mode.</span>{" "}
              <span className="text-muted-foreground">
                Your reading isn&apos;t being tracked.
              </span>
            </p>
            <button
              type="button"
              onClick={exitPeek}
              className="bg-primary text-primary-foreground hover:bg-primary/90 shrink-0 rounded-md px-3 py-1.5 text-xs font-medium"
            >
              Continue from here
            </button>
          </div>
        </div>
      )}

      <div aria-live="polite" aria-atomic="true" className="sr-only">
        {viewMode === "double" && visiblePages.length === 2
          ? `Pages ${visiblePages[0]! + 1} and ${visiblePages[1]! + 1} of ${totalPages}`
          : `Page ${currentPage + 1} of ${totalPages}`}
      </div>

      <div
        style={
          {
            // One composed filter for every colour adjustment (F6),
            // published as a custom property the page `<img>`s read
            // (`PageImage`, the exit frame below) so overlays keep their
            // colours; absent at the defaults.
            [READER_FILTER_PROPERTY]: composeFilter({
              brightness,
              sepia,
              grayscale,
              invert,
              warmth,
              contrast,
            }),
          } as CSSProperties
        }
      >
        {viewMode === "webtoon" ? (
          <WebtoonView
            issueId={issueId}
            totalPages={totalPages}
            pages={pages}
            pageUrlVersion={pageUrlVersion}
            fitClass={fitClass}
            onChromeZone={toggleChrome}
            nextUpData={nextUp.data}
            nextUpLoading={nextUp.isLoading}
            nextUpError={nextUp.isError}
            onRetryNextUp={retryNextUp}
            onReadNext={continueFromEndCard}
            exitUrl={exitUrl}
            onExit={handleQuitReader}
            wrapUp={wrapUp}
            viaViewId={cblSavedViewId ?? collectionId}
          />
        ) : viewMode === "double" ? (
          <DoublePageView
            issueId={issueId}
            visiblePages={visiblePages}
            pages={pages}
            pageUrlVersion={pageUrlVersion}
            direction={direction}
            fitClass={fitClass}
            paneClass={doublePaneClass}
            soloCapped={soloPaneCapped}
            onLeftZone={onLeftZone}
            onRightZone={onRightZone}
            onChromeZone={toggleChrome}
            onNaturalSize={handleNaturalSize}
            transition={pageTransition}
            zoom={zoom}
            panMetricsRef={panMetricsRef}
            onZoomToggle={zoomToggleAt}
            dragTrackRef={dragTrackRef}
            dragPeek={dragPeekNode}
          />
        ) : (
          <SinglePageView
            issueId={issueId}
            currentPage={currentPage}
            pageInfo={pages[currentPage]}
            pageUrlVersion={pageUrlVersion}
            fitClass={fitClass}
            onLeftZone={onLeftZone}
            onRightZone={onRightZone}
            onChromeZone={toggleChrome}
            onNaturalSize={handleNaturalSize}
            transition={pageTransition}
            zoom={zoom}
            overflowing={overflowing}
            onOverflowChange={setOverflowing}
            panMetricsRef={panMetricsRef}
            onZoomToggle={zoomToggleAt}
            dragTrackRef={dragTrackRef}
            dragPeek={dragPeekNode}
          />
        )}
      </div>

      <PageStrip
        issueId={issueId}
        totalPages={totalPages}
        currentPage={currentPage}
        direction={direction}
        pages={pages}
        urlVersion={pageUrlVersion}
      />
      {markerEditorMounted ? (
        <MarkerEditor
          issueId={issueId}
          pageSizeSources={(page) => ({
            server: pageDimensions(pages[page]) ?? null,
            measured: pageNaturalSize.current.get(page) ?? null,
          })}
        />
      ) : null}
      {pageTextMounted ? (
        <PageTextPanel
          issueId={issueId}
          pages={viewMode === "double" ? visiblePages : [currentPage]}
          direction={direction}
        />
      ) : null}
      {pageWallMounted ? (
        <PageWall
          issueId={issueId}
          totalPages={totalPages}
          visiblePages={viewMode === "double" ? visiblePages : [currentPage]}
          direction={direction}
          pages={pages}
          urlVersion={pageUrlVersion}
        />
      ) : null}
      {markerDrawerMounted ? (
        <MarkerDrawer
          issueId={issueId}
          currentPage={currentPage}
          onJump={setPage}
        />
      ) : null}
      {markerModeForKeybinds !== "idle" ? (
        <MarkerModePill
          mode={markerModeForKeybinds}
          onCancel={() => setMarkerMode("idle")}
        />
      ) : null}
      {showFirstRun ? (
        <ReaderFirstRunOverlay
          direction={direction}
          onDismiss={dismissFirstRun}
        />
      ) : null}
      {endCardArmed ? (
        <EndOfIssueCard
          open={showEndCard}
          data={nextUp.data}
          isLoading={nextUp.isLoading}
          isError={nextUp.isError}
          onRetry={retryNextUp}
          direction={direction}
          exitUrl={exitUrl}
          onExit={handleQuitReader}
          onContinue={continueFromEndCard}
          onDismiss={dismissEndCard}
          wrapUp={wrapUp}
          finished={finishedMoment}
          viaViewId={cblSavedViewId ?? collectionId}
        />
      ) : null}
    </div>
  );
}

/** Page indices in visual (left-to-right) order for the ambient glow:
 *  RTL spreads render right to left. */
function glowPages(
  pages: readonly number[],
  direction: Direction,
): readonly number[] {
  return direction === "rtl" ? [...pages].reverse() : pages;
}

/** The strip-variant page thumbnail — the same URL `PageImage` uses for
 *  its blur-up placeholder, so the glow samples an already-cached image. */
function pageStripThumb(
  issueId: string,
  page: number,
  version: string | null,
): string {
  return withContentVersion(
    `/issues/${issueId}/pages/${page}/thumb?variant=strip`,
    version,
  );
}

/** Server-known intrinsic dimensions for a page, or `undefined` when the
 *  scanner didn't record them — passed to `<PageImage>` so it reserves
 *  aspect-ratio height before the bytes arrive, preventing the page-turn
 *  layout shift in single/double view (FEP-2). Webtoon already did this. */
function pageDimensions(
  info: PageInfo | undefined,
): { width: number; height: number } | undefined {
  return info?.image_width && info?.image_height
    ? { width: info.image_width, height: info.image_height }
    : undefined;
}

function SinglePageView({
  issueId,
  currentPage,
  pageInfo,
  pageUrlVersion,
  fitClass,
  onLeftZone,
  onRightZone,
  onChromeZone,
  onNaturalSize,
  transition,
  zoom,
  overflowing,
  onOverflowChange,
  panMetricsRef,
  onZoomToggle,
  dragTrackRef,
  dragPeek,
}: {
  issueId: string;
  currentPage: number;
  /** Server-known page metadata for the current page (intrinsic dims). */
  pageInfo?: PageInfo;
  /** Archive-content `?v=` stamp for page/thumb URLs (see Reader). */
  pageUrlVersion: string | null;
  fitClass: string;
  onLeftZone: () => void;
  onRightZone: () => void;
  onChromeZone: () => void;
  onNaturalSize: (
    page: number,
  ) => (w: number, h: number, original: boolean) => void;
  transition: PageTransitionResult;
  /** Transform zoom + pan (audit C4/C9). Pan offset is screen-px. */
  zoom: ZoomState;
  /** Whether the rendered page overflows the viewport (drives pan). */
  overflowing: boolean;
  onOverflowChange: (overflowing: boolean) => void;
  /** Reader-owned clamp metrics; populated here from the live refs. */
  panMetricsRef: React.RefObject<{
    content: { w: number; h: number };
    container: { w: number; h: number };
  }>;
  /** Double-tap / double-click toggle, with the tap point + page rect. */
  onZoomToggle: (
    rectX: number,
    rectY: number,
    rect: { w: number; h: number },
  ) => void;
  /** Drag-to-turn track (moved by `useDragTurn`) and the neighbouring
   *  page slots it reveals while a drag is in progress. */
  dragTrackRef: React.RefObject<HTMLDivElement | null>;
  dragPeek: React.ReactNode;
}) {
  // FEP-1: fit mode gates the variant srcSet (original-fit -> full-res).
  const singleFitMode = useReaderStore((s) => s.fitMode);
  const markerMode = useReaderStore((s) => s.markerMode);
  // "Page N", or "Page N: <first OCR line>" once the page-text panel has
  // read the page (audit N-R4 / AC-3).
  const pageAlt = usePageAltText(issueId, currentPage);
  const panActive = (zoom.scale > 1 || overflowing) && markerMode === "idle";
  // The wrapper is a block-level <div> rather than the previous
  // `inline-block` <span> so it has no inline-baseline descender that
  // could leave the overlay's `absolute inset-0` covering a slightly
  // taller area than the rendered img.
  const pageWrapRef = useRef<HTMLDivElement>(null);
  // Track the rendered image separately so the overlay aligns to the
  // actual image bounds (at fit=height the wrapper is full-width but the
  // image is centered and narrower).
  const imgRef = useRef<HTMLImageElement>(null);

  // Measure rendered image vs wrapper: (a) report horizontal/vertical
  // overflow up so the gesture layer pans (C4), and (b) keep the
  // pan-clamp metrics fresh (content = scaled wrapper when zoomed, else
  // the rendered image; container = the visible wrapper box).
  useEffect(() => {
    const wrap = pageWrapRef.current;
    if (!wrap) return;
    const measure = () => {
      const img = imgRef.current;
      const cw = wrap.clientWidth;
      const ch = wrap.clientHeight;
      const iw = img?.offsetWidth ?? cw;
      const ih = img?.offsetHeight ?? ch;
      panMetricsRef.current = {
        content:
          zoom.scale > 1
            ? { w: cw * zoom.scale, h: ch * zoom.scale }
            : { w: iw, h: ih },
        container: { w: cw, h: ch },
      };
      onOverflowChange(iw > cw + 1 || ih > ch + 1);
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(wrap);
    if (imgRef.current) ro.observe(imgRef.current);
    // Re-measure when the app returns to the foreground. An iOS
    // standalone PWA can report bogus geometry while suspending, and a
    // measurement latched from that state never self-corrects — the
    // ResizeObserver won't refire when the restored sizes match what it
    // last saw. A stale `overflowing=true` flips the gesture layer into
    // pan mode, silently turning every swipe into a clamped no-op.
    const onResume = () => {
      if (document.visibilityState === "visible") measure();
    };
    window.addEventListener("pageshow", onResume);
    document.addEventListener("visibilitychange", onResume);
    return () => {
      ro.disconnect();
      window.removeEventListener("pageshow", onResume);
      document.removeEventListener("visibilitychange", onResume);
    };
  }, [currentPage, fitClass, zoom.scale, onOverflowChange, panMetricsRef]);
  return (
    <main className="relative grid min-h-screen place-items-center pt-(--reader-top) pb-(--safe-bottom)">
      <div
        className="relative w-full overflow-hidden"
        data-testid="reader-page-wrapper"
      >
        {/* Drag-to-turn track: `useDragTurn` translates it with the
         * pointer; the neighbour slots sit one width either side. */}
        <div ref={dragTrackRef} data-drag-track="" className="relative">
          {dragPeek}
          {transition.prevPage !== null && (
            // v0.3.44 (extended v0.3.45 for fade + curl): outgoing
            // page overlay. Absolute-positioned image of the previous
            // page that animates off-screen via the CSS class the
            // hook selected for the current mode. Keyed on prevPage
            // so the animation restarts cleanly on rapid navigation.
            // No MarkerOverlay on the outgoing layer — a sliding /
            // curling marker would look broken; the overlay snaps to
            // the new page below.
            <div
              key={`prev-${transition.prevPage}`}
              aria-hidden="true"
              className={`pointer-events-none absolute inset-0 flex w-full justify-center ${transition.exitAnimClass ?? ""}`}
            >
              {/* Raw <img>: reader page bytes are served by the Rust origin
                with their own cache headers; next/image's optimizer + URL
                rewriting buys nothing here and pays a per-request CPU
                cost. eslint-disable applies only to this element. */}
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img
                src={withContentVersion(
                  `/issues/${issueId}/pages/${transition.prevPage}`,
                  pageUrlVersion,
                )}
                alt=""
                className={`block ${fitClass}`}
                style={{ filter: READER_FILTER_VAR }}
                decoding="async"
              />
            </div>
          )}
          <div
            ref={pageWrapRef}
            className={transition.enterAnimClass ?? undefined}
            key={`enter-${currentPage}`}
            data-zoom-surface=""
            // Transform zoom + pan (C4/C9). `translate` first (screen px)
            // then `scale`, so the offset is in screen space and matches
            // the clamp bounds. PageImage + MarkerOverlay transform together
            // (visually locked). The pan/double-tap themselves are handled
            // by the gesture hook + TapZones (which sit above this wrapper
            // and so actually receive the pointers); this element only
            // *renders* the resulting transform. `transition: none` so a
            // pan tracks the pointer 1:1 (the page-turn anim class only
            // matters at 1×).
            style={
              panActive
                ? {
                    transform: `translate(${zoom.offset.x}px, ${zoom.offset.y}px) scale(${zoom.scale})`,
                    transformOrigin: `${zoom.origin.x}% ${zoom.origin.y}%`,
                    transition: "none",
                    willChange: "transform",
                    cursor: zoom.scale > 1 ? "grab" : undefined,
                  }
                : undefined
            }
          >
            <PageImage
              key={`${issueId}-${currentPage}`}
              src={withContentVersion(
                `/issues/${issueId}/pages/${currentPage}`,
                pageUrlVersion,
              )}
              // FEP-1: sized variants — except original-fit and while
              // zoomed, which always get full-res pixels.
              srcSet={
                singleFitMode !== "original" && zoom.scale === 1
                  ? pageBytesSrcSet(
                      withContentVersion(
                        `/issues/${issueId}/pages/${currentPage}`,
                        pageUrlVersion,
                      ),
                      pageInfo?.image_width,
                    )
                  : undefined
              }
              sizes="100vw"
              thumbSrc={withContentVersion(
                `/issues/${issueId}/pages/${currentPage}/thumb?variant=strip`,
                pageUrlVersion,
              )}
              alt={pageAlt.alt}
              lang={pageAlt.lang}
              fitClass={fitClass}
              fetchPriority="high"
              onNaturalSize={onNaturalSize(currentPage)}
              imgRef={imgRef}
              dimensions={pageDimensions(pageInfo)}
            />
            <MarkerOverlay
              issueId={issueId}
              pageIndex={currentPage}
              imgRef={imgRef}
              serverPageSize={pageDimensions(pageInfo) ?? null}
            />
          </div>
        </div>
      </div>
      {markerMode === "idle" ? (
        <TapZones
          onLeft={onLeftZone}
          onRight={onRightZone}
          onChrome={onChromeZone}
          // Double-tap / double-click the center zone toggles zoom at the
          // tapped point (single-page only). The zones receive the taps;
          // the page wrapper beneath them never would.
          onCenterDoubleTap={(cx, cy) => {
            const r = pageWrapRef.current?.getBoundingClientRect();
            if (!r) return;
            onZoomToggle(cx - r.left, cy - r.top, { w: r.width, h: r.height });
          }}
        />
      ) : null}
    </main>
  );
}

function DoublePageView({
  issueId,
  visiblePages,
  pages,
  pageUrlVersion,
  direction,
  fitClass,
  paneClass,
  soloCapped,
  onLeftZone,
  onRightZone,
  onChromeZone,
  onNaturalSize,
  transition,
  zoom,
  panMetricsRef,
  onZoomToggle,
  dragTrackRef,
  dragPeek,
}: {
  issueId: string;
  visiblePages: readonly number[];
  /** Full page list so each pane can reserve its aspect-ratio height. */
  pages: readonly PageInfo[];
  /** Archive-content `?v=` stamp for page/thumb URLs (see Reader). */
  pageUrlVersion: string | null;
  direction: Direction;
  fitClass: string;
  paneClass: string;
  /** Solo, non-spread page in width-fit: cap the pane to one-page width
   *  instead of letting flex-1 stretch it across the full spread (C8). */
  soloCapped: boolean;
  onLeftZone: () => void;
  onRightZone: () => void;
  onChromeZone: () => void;
  onNaturalSize: (
    page: number,
  ) => (w: number, h: number, original: boolean) => void;
  transition: PageTransitionResult;
  /** Transform zoom + pan over the whole spread (WP-4.2). */
  zoom: ZoomState;
  /** Reader-owned clamp metrics; populated here from the spread row. */
  panMetricsRef: React.RefObject<{
    content: { w: number; h: number };
    container: { w: number; h: number };
  }>;
  /** Double-tap / double-click toggle, with the tap point + spread rect. */
  onZoomToggle: (
    rectX: number,
    rectY: number,
    rect: { w: number; h: number },
  ) => void;
  /** Drag-to-turn track + neighbour slots (see SinglePageView). */
  dragTrackRef: React.RefObject<HTMLDivElement | null>;
  dragPeek: React.ReactNode;
}) {
  // RTL pairs render right-to-left; reuse `flex-row-reverse` to flip ordering.
  const flexClass =
    direction === "rtl" ? "flex flex-row-reverse" : "flex flex-row";
  const markerMode = useReaderStore((s) => s.markerMode);
  // In width-fit mode each pane is forced to share viewport width 50/50,
  // so the flex container itself needs to span the viewport. In other
  // modes it sizes to the natural image widths.
  const containerWidthClass = paneClass.includes("flex-1") ? "w-screen" : "";
  // Zoom (WP-4.2): the whole spread row is the zoom surface, so both
  // pages (and their marker overlays) scale and pan together. Keep the
  // pan clamp metrics fresh from the row's box.
  const zoomed = zoom.scale > 1 && markerMode === "idle";
  const rowRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const row = rowRef.current;
    if (!row) return;
    const measure = () => {
      const w = row.clientWidth;
      const h = row.clientHeight;
      panMetricsRef.current = {
        content: { w: w * zoom.scale, h: h * zoom.scale },
        container: { w, h },
      };
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(row);
    return () => ro.disconnect();
  }, [visiblePages, zoom.scale, panMetricsRef]);

  // v0.3.44: double-page slide is enter-only. Rendering the
  // outgoing spread as a pair of absolutely-positioned panes adds
  // a lot of layout complexity (panes can be flex-1 OR
  // inline-block depending on fit-mode) for marginal UX win — the
  // overflow-hidden wrapper + new spread sliding in from the
  // correct edge reads as a page-turn already. Single mode does
  // the retain-old-page version for the more nuanced single-image
  // case.
  return (
    <main className="relative grid min-h-screen place-items-center pt-(--reader-top) pb-(--safe-bottom)">
      <div className="relative w-full overflow-hidden">
        <div ref={dragTrackRef} data-drag-track="" className="relative">
          {dragPeek}
          <div
            ref={rowRef}
            key={`enter-${visiblePages.join("-")}`}
            data-zoom-surface=""
            className={`${transition.enterAnimClass ?? ""} ${flexClass} ${containerWidthClass} items-center justify-center gap-1`}
            style={
              zoomed
                ? {
                    transform: `translate(${zoom.offset.x}px, ${zoom.offset.y}px) scale(${zoom.scale})`,
                    transformOrigin: `${zoom.origin.x}% ${zoom.origin.y}%`,
                    transition: "none",
                    willChange: "transform",
                    cursor: "grab",
                  }
                : undefined
            }
          >
            {visiblePages.map((p) => (
              <DoublePagePane
                key={`${issueId}-${p}`}
                issueId={issueId}
                page={p}
                pageInfo={pages[p]}
                fitClass={fitClass}
                // Capped solo page: half the spread width (one page), centered
                // by the container's `justify-center`, so the cover/last page
                // sits at the same scale as the paired pages (C8).
                paneClass={soloCapped ? "w-1/2 min-w-0" : paneClass}
                pageUrlVersion={pageUrlVersion}
                onNaturalSize={onNaturalSize(p)}
                zoomed={zoomed}
              />
            ))}
          </div>
        </div>
      </div>
      {markerMode === "idle" ? (
        <TapZones
          onLeft={onLeftZone}
          onRight={onRightZone}
          onChrome={onChromeZone}
          onCenterDoubleTap={(cx, cy) => {
            const r = rowRef.current?.getBoundingClientRect();
            if (!r) return;
            onZoomToggle(cx - r.left, cy - r.top, { w: r.width, h: r.height });
          }}
        />
      ) : null}
    </main>
  );
}

function DoublePagePane({
  issueId,
  page,
  pageInfo,
  pageUrlVersion,
  fitClass,
  paneClass,
  onNaturalSize,
  zoomed,
}: {
  issueId: string;
  page: number;
  /** Archive-content `?v=` stamp for page/thumb URLs (see Reader). */
  pageUrlVersion: string | null;
  pageInfo?: PageInfo;
  fitClass: string;
  paneClass: string;
  onNaturalSize: (w: number, h: number, original: boolean) => void;
  /** Spread is transform-zoomed: read full-res pixels, like single view. */
  zoomed: boolean;
}) {
  // Pane sizing depends on fitMode (passed in as `paneClass`):
  //  - "flex-1 min-w-0"  → width-fit: each pane shares the viewport row
  //                       50/50; `min-w-0` lets the inner img shrink.
  //  - "inline-block"    → height/original-fit: pane sizes to image
  //                       content so two panes fit side-by-side.
  // `align-top` (kept for the inline-block path) kills the inline-baseline
  // descender so the SVG overlay's `absolute inset-0` covers the img box
  // exactly.
  const imgRef = useRef<HTMLImageElement>(null);
  // FEP-1: original-fit and a transform-zoomed spread opt out of
  // variants (full-res is the point). Each pane occupies ~half the row.
  const paneFitMode = useReaderStore((s) => s.fitMode);
  const pageAlt = usePageAltText(issueId, page);
  return (
    <div className={`relative align-top ${paneClass}`}>
      <PageImage
        src={withContentVersion(
          `/issues/${issueId}/pages/${page}`,
          pageUrlVersion,
        )}
        srcSet={
          paneFitMode !== "original" && !zoomed
            ? pageBytesSrcSet(
                withContentVersion(
                  `/issues/${issueId}/pages/${page}`,
                  pageUrlVersion,
                ),
                pageInfo?.image_width,
              )
            : undefined
        }
        sizes="50vw"
        thumbSrc={withContentVersion(
          `/issues/${issueId}/pages/${page}/thumb?variant=strip`,
          pageUrlVersion,
        )}
        alt={pageAlt.alt}
        lang={pageAlt.lang}
        fitClass={fitClass}
        fetchPriority="high"
        onNaturalSize={onNaturalSize}
        imgRef={imgRef}
        dimensions={pageDimensions(pageInfo)}
      />
      <MarkerOverlay
        issueId={issueId}
        pageIndex={page}
        imgRef={imgRef}
        serverPageSize={pageDimensions(pageInfo) ?? null}
      />
    </div>
  );
}

function WebtoonView({
  issueId,
  totalPages,
  pages,
  pageUrlVersion,
  fitClass,
  onChromeZone,
  nextUpData,
  nextUpLoading,
  nextUpError,
  onRetryNextUp,
  onReadNext,
  exitUrl,
  onExit,
  wrapUp,
  viaViewId,
}: {
  issueId: string;
  totalPages: number;
  /** Server-known page dims — used to reserve each page's layout
   *  height (`aspect-ratio`) before the bytes arrive. */
  pages: PageInfo[];
  /** Archive-content `?v=` stamp for page/thumb URLs (see Reader). */
  pageUrlVersion: string | null;
  fitClass: string;
  /** Called when the user taps to toggle the reader chrome. Mirrors
   *  the middle-tap behavior of `<TapZones>` in single / double
   *  view; webtoon mode handles its own left/right (vertical scroll
   *  is the navigation), so we only need the chrome path. Without
   *  this, touch users in webtoon had no way to bring back the
   *  auto-hidden chrome short of pressing the `c` keybind. */
  onChromeZone: () => void;
  /** Next-up resolver data for the inline end-of-chapter footer (C2). */
  nextUpData: NextUpView | undefined;
  nextUpLoading: boolean;
  nextUpError: boolean;
  onRetryNextUp: () => void;
  onReadNext: () => void;
  exitUrl: string;
  onExit: () => void;
  wrapUp: WrapUpProps | undefined;
  viaViewId: string | null;
}) {
  const markerMode = useReaderStore((s) => s.markerMode);
  const currentPage = useReaderStore((s) => s.currentPage);
  const setPage = useReaderStore((s) => s.setPage);
  const containerRef = useRef<HTMLElement>(null);
  // Rendered size of each page slot while its image was mounted (keyed
  // `${issueId}:${index}`), and the column width, so the placeholder that
  // replaces a page when the window slides past keeps its exact height
  // (see `placeholderStyle`). State, not a ref: the placeholders read it
  // during render. It only changes when a page's size does.
  const [measuredSlots, setMeasuredSlots] = useState<
    ReadonlyMap<string, MeasuredSlot>
  >(() => new Map());
  const [columnWidth, setColumnWidth] = useState<number | undefined>();
  // Tracks the most recent page index that came from the scroll observer
  // (vs. an external setPage call e.g. from PageStrip). When `currentPage`
  // diverges from this we treat it as an external jump and scroll the
  // matching page into view.
  const lastObservedPage = useRef<number>(-1);
  // While a programmatic `scrollIntoView` jump animates, the observer
  // sweeps through every page between origin and target and would
  // otherwise drag `currentPage` along for the ride — flickering the
  // progress write + chrome counter and, if the smooth scroll is
  // interrupted, stranding the reader on an intermediate page. This
  // timestamp suppresses observer-driven updates until the jump settles.
  const suppressObserverUntil = useRef<number>(0);

  // IntersectionObserver tracks which page is most visible as the user
  // scrolls. The store's `currentPage` then drives ReadingProgress + the
  // PageStrip highlight + the chrome counter, all of which were frozen at
  // the issue's initial page before this.
  useEffect(() => {
    if (totalPages === 0) return;
    const container = containerRef.current;
    if (!container) return;
    const items = Array.from(
      container.querySelectorAll<HTMLElement>("[data-page-idx]"),
    );
    if (items.length === 0) return;
    const ratios = new Map<number, number>();
    const observer = new IntersectionObserver(
      (entries) => {
        for (const e of entries) {
          const raw = e.target.getAttribute("data-page-idx");
          if (raw === null) continue;
          ratios.set(Number(raw), e.intersectionRatio);
        }
        let bestIdx = -1;
        let bestRatio = 0;
        for (const [idx, r] of ratios) {
          if (r > bestRatio) {
            bestRatio = r;
            bestIdx = idx;
          }
        }
        // Ignore the interim pages a programmatic jump scrolls past.
        if (performance.now() < suppressObserverUntil.current) return;
        if (bestIdx >= 0) {
          lastObservedPage.current = bestIdx;
          setPage(bestIdx);
        }
      },
      { threshold: [0, 0.25, 0.5, 0.75, 1] },
    );
    for (const el of items) observer.observe(el);
    return () => observer.disconnect();
  }, [issueId, totalPages, setPage]);

  // Record each mounted page's rendered slot size (placeholders are
  // skipped: their size is what we are trying to get right), plus the
  // column width the measurements are valid for.
  useEffect(() => {
    const container = containerRef.current;
    if (!container || totalPages === 0) return;
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver((entries) => {
      const updates: [string, MeasuredSlot][] = [];
      for (const e of entries) {
        const el = e.target as HTMLElement;
        const rect = el.getBoundingClientRect();
        if (el === container) {
          setColumnWidth(container.clientWidth);
          continue;
        }
        if (el.dataset.mounted !== "true" || rect.height <= 0) continue;
        updates.push([
          `${issueId}:${el.dataset.pageIdx}`,
          { width: rect.width, height: rect.height },
        ]);
      }
      if (updates.length === 0) return;
      setMeasuredSlots((prev) => {
        let next: Map<string, MeasuredSlot> | null = null;
        for (const [key, m] of updates) {
          const old = prev.get(key);
          if (
            old &&
            Math.abs(old.width - m.width) < 0.5 &&
            Math.abs(old.height - m.height) < 0.5
          ) {
            continue;
          }
          next ??= new Map(prev);
          next.set(key, m);
        }
        return next ?? prev;
      });
    });
    observer.observe(container);
    for (const el of container.querySelectorAll<HTMLElement>(
      "[data-page-idx]",
    )) {
      observer.observe(el);
    }
    return () => observer.disconnect();
  }, [issueId, totalPages]);

  // External `setPage` calls (PageStrip click, keyboard jump, resumed
  // progress on first paint) should scroll the matching page into view.
  // The `lastObservedPage` ref discriminates these from observer-driven
  // updates so we don't fight our own scroll-tracking.
  useEffect(() => {
    if (currentPage === lastObservedPage.current) return;
    const el = containerRef.current?.querySelector<HTMLElement>(
      `[data-page-idx="${currentPage}"]`,
    );
    if (!el) return;
    const reduced =
      typeof window !== "undefined" &&
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    // Claim the target as the observed page up front and mute the
    // observer for the duration of the (smooth) scroll so the pages it
    // sweeps past don't reset `currentPage` to an intermediate value.
    // The window self-heals: once it lapses the observer re-syncs to
    // whatever is actually on screen. Reduced-motion jumps are instant,
    // so no muting is needed.
    lastObservedPage.current = currentPage;
    suppressObserverUntil.current = reduced ? 0 : performance.now() + 700;
    el.scrollIntoView({
      behavior: reduced ? "auto" : "smooth",
      block: "start",
    });
  }, [currentPage]);

  // Window rendering to ±N pages around the current one (audit C1b).
  // Every page keeps a stable `data-page-idx` wrapper mounted (so the
  // IntersectionObserver above never loses an element and the observed
  // set never churns); only the heavy body — `<PageImage>` +
  // `<MarkerOverlay>` — mounts inside the window. Off-window slots are
  // sized placeholders (same `fitClass` + the page's aspect-ratio) so the
  // scroll height is exact: resume lands right and the placeholder→image
  // swap doesn't shift layout.
  const mountWindow = computeWebtoonWindow(currentPage, totalPages);

  return (
    <main
      ref={containerRef}
      className="flex min-h-screen flex-col items-center pt-(--reader-top) pb-(--safe-bottom)"
    >
      {Array.from({ length: totalPages }, (_, i) => {
        const within = i >= mountWindow.start && i <= mountWindow.end;
        return (
          // `w-full` is load-bearing: in this `items-center` column a slot
          // without it shrinks to its content, and a placeholder has no
          // content — it collapsed to 0×0, so every page the window slid
          // past vanished from above the viewport and the reading
          // position jumped a page or more (from the 6th page onward).
          <div
            key={`${issueId}-${i}`}
            data-page-idx={i}
            data-mounted={within ? "true" : "false"}
            className="relative w-full"
          >
            {within ? (
              <WebtoonPage
                issueId={issueId}
                pageIndex={i}
                pageInfo={pages[i]}
                pageUrlVersion={pageUrlVersion}
                fitClass={fitClass}
                eager={i < 3 || Math.abs(i - currentPage) <= 1}
              />
            ) : (
              <span className="flex w-full justify-center">
                <span
                  aria-hidden="true"
                  className={`block ${fitClass}`}
                  style={placeholderStyle(
                    pages[i],
                    measuredSlots.get(`${issueId}:${i}`),
                    columnWidth,
                  )}
                />
              </span>
            )}
          </div>
        );
      })}
      <WebtoonEndFooter
        data={nextUpData}
        isLoading={nextUpLoading}
        isError={nextUpError}
        onRetry={onRetryNextUp}
        viaViewId={viaViewId}
        onReadNext={onReadNext}
        exitUrl={exitUrl}
        onExit={onExit}
        wrapUp={wrapUp}
      />
      {markerMode === "idle" ? (
        // Chrome-toggle tap region for webtoon. `<TapZones>` in
        // single/double covers the page with three columns
        // (prev / chrome / next) — webtoon doesn't need
        // left/right because native vertical scroll handles
        // navigation, but it still needs a touch path to the
        // chrome since auto-hide leaves no other way back on
        // mobile. `fixed inset-0` covers the viewport regardless
        // of how far the user has scrolled. `touch-action: pan-y`
        // tells the browser to keep handling vertical pans (so
        // native scroll continues to work) while still firing
        // click on a tap. `z-10` keeps it behind the marker
        // SVGs (z-20) and behind the chrome itself (z-30).
        // Hidden in marker mode so highlight-drag has unimpeded
        // access to the SVG overlays.
        <button
          type="button"
          // Pointer-only like <TapZones> — a full-viewport invisible
          // button as the page's first tab stop (with no focus ring)
          // was a keyboard trap; `t` toggles chrome for keyboards.
          tabIndex={-1}
          aria-hidden="true"
          aria-label="Toggle controls"
          onClick={onChromeZone}
          {...{ [EDGE_GUARD_ATTR]: "" }}
          className="pointer-events-auto fixed inset-0 z-10 cursor-pointer touch-pan-y bg-transparent"
        />
      ) : null}
    </main>
  );
}

/** One page in `WebtoonView`. Wraps `<PageImage>` with a relative
 *  positioning context and mounts `<MarkerOverlay>` per page so saved
 *  highlights / notes render at their stored coordinates and the
 *  highlight-mode drag affordance works on whichever page the user
 *  starts dragging on. Without this, the webtoon view rendered bare
 *  `<PageImage>`s and had no marker surface at all — saved highlights
 *  didn't show and the highlight keybind / chrome menu silently did
 *  nothing because there was no overlay to drag on.
 */
const WebtoonPage = memo(function WebtoonPage({
  issueId,
  pageIndex,
  pageInfo,
  pageUrlVersion,
  fitClass,
  eager,
}: {
  issueId: string;
  pageIndex: number;
  pageInfo?: PageInfo;
  /** Archive-content `?v=` stamp for page/thumb URLs (see Reader). */
  pageUrlVersion: string | null;
  fitClass: string;
  eager: boolean;
}) {
  const imgRef = useRef<HTMLImageElement>(null);
  // Reserve height before load via the img width/height attributes
  // (exact — the intrinsic ratio takes over on decode, so no shift
  // and no distortion risk). Pages without server-known dims keep
  // today's behavior; the scanner records dims for the common case.
  const dimensions = pageDimensions(pageInfo);
  const pageAlt = usePageAltText(issueId, pageIndex);
  // No own wrapper: the parent `WebtoonView` renders the stable
  // `data-page-idx` `relative` slot (so the observer never loses it
  // across the windowing swap), which also serves as `<MarkerOverlay>`'s
  // positioned ancestor.
  return (
    <>
      <PageImage
        src={withContentVersion(
          `/issues/${issueId}/pages/${pageIndex}`,
          pageUrlVersion,
        )}
        // FEP-1: webtoon is width-fit by construction; no zoom surface.
        srcSet={pageBytesSrcSet(
          withContentVersion(
            `/issues/${issueId}/pages/${pageIndex}`,
            pageUrlVersion,
          ),
          pageInfo?.image_width,
        )}
        sizes="100vw"
        thumbSrc={withContentVersion(
          `/issues/${issueId}/pages/${pageIndex}/thumb?variant=strip`,
          pageUrlVersion,
        )}
        alt={pageAlt.alt}
        lang={pageAlt.lang}
        fitClass={fitClass}
        loading={eager ? "eager" : "lazy"}
        imgRef={imgRef}
        dimensions={dimensions}
      />
      <MarkerOverlay
        issueId={issueId}
        pageIndex={pageIndex}
        imgRef={imgRef}
        serverPageSize={dimensions ?? null}
      />
    </>
  );
});

/** Pointer-only navigation zones. The whole surface is `aria-hidden`
 *  AND its buttons are `tabIndex={-1}`: focusable descendants inside
 *  an aria-hidden subtree are an outright ARIA violation, and
 *  keyboard users already page via the arrow-key keymap — three
 *  invisible full-height tab stops helped nobody. */
function TapZones({
  onLeft,
  onRight,
  onChrome,
  onCenterDoubleTap,
}: {
  onLeft: () => void;
  onRight: () => void;
  onChrome: () => void;
  /** When set (single / double view), the center zone distinguishes a
   *  single tap (chrome toggle, debounced) from a double tap (zoom at
   *  point). */
  onCenterDoubleTap?: (clientX: number, clientY: number) => void;
}) {
  // Single/double-click arbitration for the center zone (audit UX-7):
  // the chrome toggle fires IMMEDIATELY on the first tap — waiting out
  // the double-tap window made the single most common reader gesture
  // feel ~300ms sluggish (and inconsistent with double/webtoon, which
  // toggle instantly). A second tap inside the window means the user
  // wanted double-tap-zoom instead: re-toggle the chrome back (the
  // toggle is symmetric, so this undoes the optimistic flip — at worst
  // a brief chrome flicker) and zoom at the tap point.
  const centerTapTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const onCenterClick = (e: React.MouseEvent) => {
    if (!onCenterDoubleTap) {
      onChrome();
      return;
    }
    if (centerTapTimer.current) {
      // Second click → double tap: undo the optimistic chrome toggle, zoom.
      clearTimeout(centerTapTimer.current);
      centerTapTimer.current = null;
      onChrome();
      onCenterDoubleTap(e.clientX, e.clientY);
      return;
    }
    onChrome();
    centerTapTimer.current = setTimeout(() => {
      centerTapTimer.current = null;
    }, DOUBLE_TAP_MS);
  };
  return (
    <div
      className="absolute inset-0 z-10 grid grid-cols-3"
      aria-hidden="true"
      {...{ [EDGE_GUARD_ATTR]: "" }}
    >
      <button
        type="button"
        tabIndex={-1}
        className="cursor-w-resize"
        onClick={onLeft}
        aria-label="Left zone"
      />
      <button
        type="button"
        tabIndex={-1}
        onClick={onCenterClick}
        aria-label="Toggle controls"
      />
      <button
        type="button"
        tabIndex={-1}
        className="cursor-e-resize"
        onClick={onRight}
        aria-label="Right zone"
      />
    </div>
  );
}
