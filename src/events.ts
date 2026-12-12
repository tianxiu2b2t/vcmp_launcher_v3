import { listen as tauriListen } from '@tauri-apps/api/event';
import { isMock } from './env';

export type UnlistenFn = () => void;

/** Tauri 事件在浏览器 preview 里用假进度代替。 */
export async function listen<T>(
    event: string,
    handler: (event: { payload: T }) => void,
): Promise<UnlistenFn> {
    if (!isMock) {
        return await tauriListen<T>(event, handler);
    }

    let progress = 0;
    const timer = setInterval(() => {
        progress = Math.min(100, progress + 8);
        const payload = {
            status: progress < 85 ? 'Downloading' : progress < 100 ? 'Unpacking' : 'Done',
            progress,
        };
        handler({ payload: payload as unknown as T });
    }, 180);
    return () => clearInterval(timer);
}
