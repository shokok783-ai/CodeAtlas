/** True only inside the Tauri WebView. Browser preview remains usable as a UI preview. */
export function isDesktopRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}
