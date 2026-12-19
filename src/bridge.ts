import { invoke } from '@tauri-apps/api/core';
import { isMock } from './env';
import * as mock from './mock';
import { Config, InstalledVersion, Server, ServerInfo, VersionStatus } from './types';

export async function getConfig(): Promise<Config> {
    if (isMock) return mock.getConfig();
    return await invoke('get_config');
}

export async function setConfig(config: Config) {
    if (isMock) return;
    return await invoke('set_config', { config });
}

export async function fetchInternetServers(): Promise<Server[]> {
    if (isMock) return mock.servers();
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
    if (isMock) return mock.ping(server);
    return await invoke('ping_server', { server, millis: millis || 10000 });
}

export interface FavouriteServer {
    server: Server;
    password?: string | null;
}

export async function listFavourites(): Promise<FavouriteServer[]> {
    if (isMock) return mock.favourites();
    return await invoke('list_favourites');
}

export async function addFavourite(server: Server, password?: string): Promise<void> {
    if (isMock) return;
    await invoke('add_favourite', { server, password: password || null });
}

export async function removeFavourite(server: Server): Promise<void> {
    if (isMock) return;
    await invoke('remove_favourite', { server });
}

export interface HistoryServer {
    server: Server;
    version: string;
    timestamp: string;
}

export async function listHistory(limit = 50): Promise<HistoryServer[]> {
    if (isMock) return mock.history();
    return await invoke('list_history', { limit });
}

export async function pickGameExe(): Promise<string | null> {
    if (isMock) return 'D:\\VC\\gta-vc.exe';
    return await invoke('pick_game_exe');
}

export async function listVersions(): Promise<VersionStatus[]> {
    if (isMock) return mock.versions();
    return await invoke('list_versions');
}

export async function listInstalledVersions(): Promise<InstalledVersion[]> {
    if (isMock) return mock.installed();
    return await invoke('list_installed_versions');
}

export async function downloadVersion(
    version: string,
    echoId: string,
): Promise<InstalledVersion> {
    if (isMock) return await mock.download(version);
    return await invoke('download_version', { version, echoId });
}

export async function getRandomObjectId(): Promise<string> {
    if (isMock) return 'mock-' + Math.random().toString(16).slice(2);
    return await invoke('random_object_id');
}

export interface StoreDownloadResult {
    cancelled: boolean;
    exit_code: number | null;
}

export async function downloadStoreResources(
    server: Server,
    version: string,
    password: string | undefined,
    echoId: string,
): Promise<StoreDownloadResult> {
    if (isMock) return { cancelled: false, exit_code: 0 };
    return await invoke('download_store', {
        server,
        version,
        password: password || null,
        echoId,
    });
}

export async function launch(
    server: Server,
    version: string,
    password?: string,
    username?: string,
): Promise<number> {
    if (isMock) return 4242;
    return await invoke('launch', {
        server,
        version,
        password,
        username: username || null,
    });
}

export interface VcmpConfigFile {
    path: string;
    content: string;
    exists: boolean;
}

export async function readVcmpConfig(): Promise<VcmpConfigFile> {
    if (isMock) return mock.vcmpConfig();
    return await invoke('read_vcmp_config');
}

export async function saveVcmpConfig(content: string): Promise<VcmpConfigFile> {
    if (isMock) return mock.saveVcmpConfig(content);
    return await invoke('save_vcmp_config', { content });
}

export interface AppdataMigrationReport {
    source: string | null;
    copied_files: number;
    copied_dirs: number;
    skipped: number;
    errors: string[];
}

export async function migrateData(
    source?: string | null,
): Promise<AppdataMigrationReport> {
    if (isMock) return mock.migrateData(source ?? '');
    return await invoke('migrate_data', { source: source || null });
}

export async function pickMigrationSource(): Promise<string | null> {
    if (isMock) return 'D:\\VCMPData\\old_game_data';
    return await invoke('pick_migration_source');
}

export interface LaunchState {
    first_run: boolean;
}

export async function getLaunchState(): Promise<LaunchState> {
    if (isMock) return mock.launchState();
    return await invoke('get_launch_state');
}

export interface BuildInfo {
    version: string;
    build_date: string;
    git_commit: string;
}

export async function getBuildInfo(): Promise<BuildInfo> {
    if (isMock) return mock.buildInfo();
    return await invoke('get_build_info');
}

export interface DataRootInfo {
    current_root: string;
    default_root: string;
    configured_root: string;
    pointer_file: string;
    source: string;
    restart_required: boolean;
    legacy_appdata_dir: string;
}

export async function getDataRoot(): Promise<DataRootInfo> {
    if (isMock) return mock.dataRoot();
    return await invoke('get_data_root');
}

export async function setDataRoot(path?: string | null): Promise<DataRootInfo> {
    if (isMock) return mock.setDataRoot(path ?? '');
    return await invoke('set_data_root', { path: path || null });
}

export async function pickDataRoot(): Promise<string | null> {
    if (isMock) return 'D:\\VCMPData';
    return await invoke('pick_data_root');
}


export async function cancelDownload(echoId: string): Promise<void> {
    if (isMock) return;
    await invoke('cancel_download', { echoId });
}


export async function scanLegacyVersions(): Promise<string[]> {
    if (isMock) return [];
    return await invoke('scan_legacy_versions');
}

