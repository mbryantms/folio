/**
 * Loads an issue's small thumbnails ahead of the page line, nearest page
 * first, so its fan has pictures the moment it opens. A thumbnail the
 * server is still making is asked for again.
 */

/** The nearest page to `center` not in `skip`, within `reach` pages; the
 *  later page wins a tie. `null` when there is none. */
export function nearestPage(
  center: number,
  total: number,
  reach: number,
  skip: (page: number) => boolean,
): number | null {
  for (let step = 0; step <= Math.min(reach, total); step += 1) {
    for (const page of step === 0 ? [center] : [center + step, center - step]) {
      if (page >= 0 && page < total && !skip(page)) return page;
    }
  }
  return null;
}

const MAX_TRIES = 5;
const RETRY_MS = 700;

export class PageThumbs {
  private readonly images = new Map<number, HTMLImageElement>();
  private ready: ReadonlySet<number> = new Set();
  /** Failed for now, or for good after `MAX_TRIES`. */
  private readonly resting = new Set<number>();
  private readonly tries = new Map<number, number>();
  private readonly listeners = new Set<() => void>();
  private loading = 0;
  private center = 0;
  private reach = -1;
  private lanes = 0;

  constructor(
    private readonly urlFor: (page: number) => string,
    private readonly total: number,
  ) {}

  /** Load the pages within `reach` of `center`, `lanes` at a time. What is
   *  already loading carries on. */
  aim(center: number, reach: number, lanes: number): void {
    this.center = center;
    this.reach = reach;
    this.lanes = lanes;
    this.fill();
  }

  pause(): void {
    this.reach = -1;
  }

  /** The pages that have loaded; a new set each time one does. */
  readonly loaded = (): ReadonlySet<number> => this.ready;

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  private fill(): void {
    while (this.loading < this.lanes) {
      const page = nearestPage(
        this.center,
        this.total,
        this.reach,
        (p) => this.images.has(p) || this.resting.has(p),
      );
      if (page === null) return;
      this.load(page);
    }
  }

  private load(page: number): void {
    // Kept for as long as the reader is open, so the browser keeps the
    // picture and a card can show it at once.
    const img = new Image();
    this.images.set(page, img);
    this.loading += 1;
    img.decoding = "async";
    img.onload = () => {
      this.loading -= 1;
      this.ready = new Set(this.ready).add(page);
      this.listeners.forEach((listener) => listener());
      this.fill();
    };
    img.onerror = () => {
      this.loading -= 1;
      this.images.delete(page);
      this.resting.add(page);
      const tries = (this.tries.get(page) ?? 0) + 1;
      this.tries.set(page, tries);
      if (tries < MAX_TRIES) {
        setTimeout(() => {
          this.resting.delete(page);
          this.fill();
        }, RETRY_MS * tries);
      }
      this.fill();
    };
    img.src = this.urlFor(page);
  }
}
