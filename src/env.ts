// 浏览器 preview（没有 Tauri IPC）时用 mock 数据，方便直接看 UI。
export const isMock =
    typeof window === 'undefined' || !('__TAURI_INTERNALS__' in window);
