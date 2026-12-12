import { invoke } from '@tauri-apps/api/core';
import { Config, InstalledVersion, Server, ServerInfo, VersionStatus } from './types';

// export async function greet(name: string) {
//     return await invoke("greet", { name: name })
// }

// export async function get_game_config(): Promise<GameConfig> {
//     return await invoke("get_game_config")
// }

// export async function set_game_config(data?: GameConfig): Promise<boolean> {
//     if (!data) return true;
//     return await invoke("set_game_config", { data: data })
// }

// export async function get_internet_config(): Promise<InternetConfig> {
//     return await invoke("get_internet")
// }

// export async function set_internet_config(data?: GameConfig): Promise<boolean> {
//     if (!data) return true;
//     return await invoke("set_internet", { data: data })
// }

export async function getConfig(): Promise<Config> {
    return await invoke('get_config');
}

export async function setConfig(config: Config) {
    return await invoke('set_config', { config });
}

export async function fetchInternetServers(): Promise<Server[]> {
    return await invoke('fetch_internet_servers');
}

/** 把 invoke/后端返回的错误统一成可展示的字符串 */
export function errorMessage(error: unknown): string {
    if (typeof error === 'string') return error;
    if (error instanceof Error) return error.message;
    if (error && typeof error === 'object') {
        const maybe = error as { message?: unknown };
        if (typeof maybe.message === 'string') return maybe.message;
    }
    return String(error);
}

export async function pingServer(
    server: Server,
    millis?: number,
): Promise<ServerInfo> {
    return await invoke('ping_server', { server, millis: millis || 10000 });
}

export interface FavouriteServer {
    server: Server;
    password?: string | null;
}

export async function listFavourites(): Promise<FavouriteServer[]> {
    return await invoke('list_favourites');
}

export async function addFavourite(server: Server, password?: string): Promise<void> {
    await invoke('add_favourite', { server, password: password || null });
}

export async function removeFavourite(server: Server): Promise<void> {
    await invoke('remove_favourite', { server });
}

export interface HistoryServer {
    server: Server;
    version: string;
    timestamp: string;
}

export async function listHistory(limit = 50): Promise<HistoryServer[]> {
    return await invoke('list_history', { limit });
}

export async function pickGameExe(): Promise<string | null> {
    return await invoke('pick_game_exe');
}

export async function listVersions(): Promise<VersionStatus[]> {
    return await invoke('list_versions');
}

export async function listInstalledVersions(): Promise<InstalledVersion[]> {
    return await invoke('list_installed_versions');
}

export async function downloadVersion(
    version: string,
    echoId: string,
): Promise<InstalledVersion> {
    return await invoke('download_version', { version, echoId });
}

export async function getRandomObjectId(): Promise<string> {
    return await invoke('random_object_id');
}

export async function launch(
    server: Server,
    version: string,
    password?: string,
): Promise<number> {
    return await invoke('launch', { server, version, password });
    
}