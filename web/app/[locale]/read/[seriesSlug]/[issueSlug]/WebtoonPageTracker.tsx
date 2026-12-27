"use client";

import { useWebtoonPageTracking } from "@/lib/reader/use-webtoon-page-tracking";

/** Effect-only host for `useWebtoonPageTracking`, so the hook loads as its
 *  own chunk (see `./lazy`) and only for webtoon readers. */
export function WebtoonPageTracker(
  props: Parameters<typeof useWebtoonPageTracking>[0],
) {
  useWebtoonPageTracking(props);
  return null;
}
