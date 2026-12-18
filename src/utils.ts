import { Duration, Server } from './types';

export function hashServer(server: Server): string {
    return `${server.ip}-${server.port}`;
}

export function toMillis(duration: Duration): number {
    return duration.secs * 1000.0 + duration.nanos / 1e6;
}

/** 解析 `host:port`（IPv4/主机名 + 1~65535 端口）；格式不对返回 null。 */
export function parseAddress(value: string): { ip: string; port: number } | null {
    const match = value.trim().match(/^([^:\s]+):(\d+)$/);
    if (!match) return null;
    const port = Number(match[2]);
    if (!Number.isInteger(port) || port < 1 || port > 65535) return null;
    return { ip: match[1].trim(), port };
}
