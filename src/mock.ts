import type {
    Config,
    Duration,
    InstalledVersion,
    Server,
    ServerInfo,
    VersionStatus,
} from './types';

export function duration(ms: number): Duration {
    return { secs: Math.floor(ms / 1000), nanos: (ms % 1000) * 1_000_000 };
}

function info(
    ip: string,
    port: number,
    name: string,
    mode: string,
    map: string,
    players: number,
    maxplayers: number,
    version: string,
    ms: number,
    official = false,
    password = false,
): ServerInfo {
    const names = ['ViceCityFan', '玩家二号', 'Tommy', 'Lance', 'Sonny'];
    return {
        server: { ip, port, official },
        servername: name,
        gamemode: mode,
        map,
        players,
        maxplayers,
        password,
        players_list: names.slice(0, players),
        version,
        elapsed: duration(ms),
    };
}

export const infos: ServerInfo[] = [
    info('183.234.156.54', 8192, 'CN Input Test', 'ChatProbe', 'Vice City', 1, 32, '0.4.7.1', 6),
    info('183.234.156.54', 8189, 'Cops vs Criminal', '18 wanted levels', 'Vice City', 8, 26, '0.4.7.1', 6),
    info('5.196.78.3', 8192, 'Vice City Cops & Robbers', 'Cops & Robbers v4.14.5', 'Vice City', 12, 100, '0.4.7.1', 280),
    info('65.2.65.211', 8192, "Gboyz's Deathmatch", 'Deathmatch', 'Vice City', 3, 100, '0.4.7.1', 320),
    info('114.66.10.206', 8100, '极限竞速 Extreme Racing', 'QQ群：853582743', 'Vice City', 0, 100, '0.4.7.1', 59),
    info('103.236.96.43', 8815, '梦幻决斗_Duel!', '[0.4] 最后更新于 Sep.29, 2026', 'Vice City', 0, 100, '0.4.7.1', 58),
    info('141.94.180.145', 8199, 'King of the Hill', 'KotHlin v2.2', 'Vice City', 0, 100, '04rel006', 262),
    info('51.38.93.130', 8194, 'Miami-Dade: Racing', 'VCR (C++)', 'Vice City', 0, 20, '0.4.7.1', 285),
    info('37.187.148.230', 8192, 'Grand Theft Auto Asian Clash', "AC's 2.9.0 [Java]", 'Vice City', 5, 100, '0.4.7.1', 286),
    info('159.65.80.132', 8192, 'VKs official server', 'United CA Mode v5.9.4', 'Vice City', 4, 50, '0.4.7.1', 282, true),
];

export function getConfig(): Config {
    return {
        internet: {
            master_url: 'http://master.vc-mp.org',
            update_url: 'http://u04.thijn.ovh',
            password: '',
        },
        game: {
            game_exe: 'D:\\VC\\gta-vc.exe',
            username: 'preview',
        },
        ui: {},
    };
}

export function servers(): Server[] {
    return infos.map((item) => item.server);
}

export function ping(server: Server): ServerInfo {
    const hit = infos.find(
        (item) =>
            item.server.ip === server.ip && item.server.port === server.port,
    );
    if (hit) return hit;
    return info(server.ip, server.port, 'Unknown server', 'Unknown', 'Vice City', 0, 0, '0.4.7.1', 42);
}

const versionTable: VersionStatus[] = [
    { version: '0.4.7.1', build_id: '66B660F1', xp_compatible: false, installed: true, installed_build: '66B660F1' },
    { version: '0.4.7.0', build_id: '66883FEA', xp_compatible: false, installed: false, installed_build: null },
    { version: '04rel006', build_id: '62A35348', xp_compatible: true, installed: true, installed_build: '62A35348' },
    { version: '04rel005', build_id: '5B2FAF0E', xp_compatible: false, installed: false, installed_build: null },
    { version: '04rel004', build_id: '5B2D7C82', xp_compatible: true, installed: false, installed_build: null },
    { version: '04rel003', build_id: '571C093D', xp_compatible: false, installed: false, installed_build: null },
];

export function versions(): VersionStatus[] {
    return versionTable.map((item) => ({ ...item }));
}

export function installed(): InstalledVersion[] {
    return versionTable
        .filter((item) => item.installed)
        .map((item) => ({
            version: item.version,
            build_id: item.build_id,
            path: 'D:\\develop_workspaces\\vcmp_launcher_v3\\target\\release\\.vcmp\\versions\\' + item.version,
        }));
}

export function favourites() {
    return [
        { server: infos[0].server, password: null },
        { server: infos[2].server, password: null },
    ];
}

export function history() {
    return [
        { server: infos[1].server, version: '0.4.7.1', timestamp: '2026-12-13T00:41:00Z' },
        { server: infos[6].server, version: '04rel006', timestamp: '2026-12-12T23:10:00Z' },
    ];
}

export async function download(version: string): Promise<InstalledVersion> {
    await new Promise((resolve) => setTimeout(resolve, 2200));
    const item = versionTable.find((entry) => entry.version === version);
    if (item) {
        item.installed = true;
        item.installed_build = item.build_id;
    }
    return {
        version,
        build_id: item?.build_id ?? 'UNKNOWN',
        path: 'D:\\develop_workspaces\\vcmp_launcher_v3\\target\\release\\.vcmp\\versions\\' + version,
    };
}

export function dataRoot() {
    return {
        current_root: 'D:\\develop_workspaces\\vcmp_launcher_v3\\target\\release\\.vcmp',
        default_root: 'D:\\develop_workspaces\\vcmp_launcher_v3\\target\\release\\.vcmp',
        configured_root:
            'D:\\develop_workspaces\\vcmp_launcher_v3\\target\\release\\.vcmp',
        pointer_file:
            'D:\\develop_workspaces\\vcmp_launcher_v3\\target\\release\\vcmp_root.txt',
        source: 'default',
        restart_required: false,
        legacy_appdata_dir:
            'C:\\Users\\Administrator\\AppData\\Roaming\\VCMP\\04beta',
    };
}

export function launchState() {
    return { first_run: false };
}

export function buildInfo() {
    return {
        version: '0.1.0-preview',
        build_date: '2026-12-18 19:00 UTC',
        git_commit: 'preview',
    };
}

export function setDataRoot(path: string) {
    const info = dataRoot();
    const configured = path || info.default_root;
    return {
        ...info,
        configured_root: configured,
        source: path ? 'pointer' : 'default',
        restart_required: configured !== info.current_root,
    };
}

export function vcmpConfig() {
    return {
        path: 'D:\\develop_workspaces\\vcmp_launcher_v3\\target\\release\\.vcmp\\game_data\\vcmp_config.txt',
        content:
            'game_antialias 0\n' +
            'game_windowed 1\n' +
            'con_fontname Verdana\n' +
            'con_numoflines 30\n' +
            'scb_fillcolour 77000000\n' +
            'cfg_version 4\n',
        exists: true,
    };
}

export function saveVcmpConfig(content: string) {
    return {
        path: 'D:\\develop_workspaces\\vcmp_launcher_v3\\target\\release\\.vcmp\\game_data\\vcmp_config.txt',
        content,
        exists: true,
    };
}

export function migrateData(source: string) {
    return {
        source:
            source ||
            'C:\\Users\\Administrator\\AppData\\Roaming\\VCMP\\04beta',
        copied_files: 0,
        copied_dirs: 0,
        skipped: 0,
        errors: [],
    };
}

