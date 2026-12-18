// Site base URL (set by Rspress from rspress.config.ts `base`), with a
// trailing slash.
const rawBase: string =
    typeof import.meta !== 'undefined'
        ? // eslint-disable-next-line @typescript-eslint/no-explicit-any
          (import.meta as any).env?.BASE_URL || '/regxmllib-rs/'
        : '/regxmllib-rs/';

export const base = rawBase.endsWith('/') ? rawBase : rawBase + '/';
