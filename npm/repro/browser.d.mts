export interface BrowserError {
  id: string;
  text: string;
  where?: string;
  route: string;
  browser?: string;
  steps: string[];
  count: number;
}

export interface WatchOptions {
  /** The browser key from Production errors. Without one, nothing is sent. */
  key?: string;
  /** Where Repro Cloud lives. */
  url?: string;
  /** Starts of addresses with something private after them, such as "/share/". */
  hidePaths?: string[];
  /** Sees each error before it is sent. Return false to drop it. */
  onError?: (error: BrowserError) => boolean | void;
}

/** Report the errors in this page. */
export function watch(options?: WatchOptions): void;

/** Report an error the site handles by itself. */
export function report(error: unknown): void;
