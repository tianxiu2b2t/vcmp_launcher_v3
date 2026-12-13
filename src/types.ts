export interface GameConfig {
    username?: string;
    game_exe?: string;
    profiles?: string[];
    vcmp_config?: string;
}

export interface InternetConfig {
    master_url?: string;
    update_url?: string;
    password?: string;
    proxy?: string;
}

export interface UiConfig {
    accent?: string;
    theme?: string;
    font_size?: number;
    custom_css?: string;
}

export interface Config {
    game: GameConfig;
    internet: InternetConfig;
    ui: UiConfig;
}

export interface Server {
    ip: string;
    port: number;
    official?: boolean;
}

export interface ServerInfo {
    server: Server;
    servername: string;
    gamemode: string;
    map: string;
    players: number;
    maxplayers: number;
    password: boolean;
    players_list: string[];
    version: string;
    elapsed: Duration;
    /** 前端标记：收藏/历史里的服务器当前 ping 不通 */
    offline?: boolean;
}

export interface Duration {
    secs: number;
    nanos: number;
}

export interface VcmpConfigFile {
    path: string;
    content: string;
    exists: boolean;
}

export interface VersionStatus {
    version: string;
    build_id: string;
    xp_compatible: boolean;
    installed: boolean;
    installed_build: string | null;
}

export interface InstalledVersion {
    version: string;
    build_id: string;
    path: string;
}

export interface WindowSize {
    width: number;
    height: number;
}

export interface TabButton {
    text: string;
    path?: string;
}
