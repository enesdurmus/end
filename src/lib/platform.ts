export const isWindows = typeof navigator !== "undefined" && /Windows/.test(navigator.userAgent);

export const MOD_LABEL = isWindows ? "Ctrl+" : "⌘";

export const SUPER_LABEL = isWindows ? "Win" : "Super";

export const hasMod = (e: { metaKey: boolean; ctrlKey: boolean }) => (isWindows ? e.ctrlKey : e.metaKey);
