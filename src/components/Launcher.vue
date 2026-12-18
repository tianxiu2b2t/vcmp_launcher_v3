<template>
    <div class="launcher" @click="contextMenu = null">
        <header class="titlebar" data-tauri-drag-region @mousedown="startDrag">
            <span class="brand" data-tauri-drag-region>{{ $t('common.application_name') }}</span>
            <span v-if="settingsOpen || aboutOpen" class="page-label">
                {{ settingsOpen ? $t('settings.title') : $t('about.title') }}
            </span>
            <nav v-if="!settingsOpen && !aboutOpen" class="tabs">
                <button
                    v-for="item in tabs"
                    :key="item.id"
                    class="tab"
                    :class="{ active: tab === item.id }"
                    @click="onTabClick(item.id)"
                >
                    {{ $t(item.label) }}
                </button>
                <button class="tab" @click="aboutOpen = true">
                    {{ $t('tabs.about') }}
                </button>
            </nav>
            <span class="spacer"></span>
            <template v-if="!settingsOpen && !aboutOpen">
                <button class="tool" @click="refresh">{{ $t('browser.refresh') }}</button>
                <button class="tool" @click="addOpen = true">{{ $t('browser.add') }}</button>
                <button
                    v-if="tab === 'favourites' && multiKeys.size"
                    class="tool danger"
                    @click="deleteSelected"
                >
                    {{ $t('browser.deleteSelected', { n: multiKeys.size }) }}
                </button>
                <button class="tool" @click="settingsOpen = true">
                    {{ $t('browser.settings') }}
                </button>
            </template>
            <span v-if="downloadLabel" class="download-pill">
                {{ downloadLabel }} · {{ Math.round(progressbar) }}%
            </span>
            <div class="window-controls">
                <button class="win-btn" :title="$t('window.minimize')" @click="minimize">
                    &#8212;
                </button>
                <button
                    class="win-btn close"
                    :title="$t('window.close')"
                    @click="closeApp"
                >
                    &#10005;
                </button>
            </div>
        </header>

        <div v-if="currentLoading" class="statusbar">
            {{ $t('internet.loading') }} — {{ rows.length }}
            <span v-if="currentTotal"> / {{ currentTotal }}</span>
        </div>

        <div v-if="!settingsOpen && !aboutOpen" class="body">
            <div ref="tableWrap" class="table-wrap">
                <table
                    class="servers"
                    :style="{ width: tableWidth + 'px' }"
                >
                    <colgroup>
                        <col
                            v-for="(width, index) in columnWidths"
                            :key="index"
                            :style="{ width: width + 'px' }"
                        />
                    </colgroup>
                    <thead>
                        <tr>
                            <th class="col-name" @click="sortBy('name')">
                                {{ $t('list.servername') }}{{ sortMark('name') }}
                                <span
                                    class="col-resizer"
                                    @pointerdown.stop.prevent="startResize(0, $event)"
                                    @click.stop
                                    @dblclick.stop
                                ></span>
                            </th>
                            <th class="col-ping" @click="sortBy('ping')">
                                {{ $t('list.ping') }}{{ sortMark('ping') }}
                                <span
                                    class="col-resizer"
                                    @pointerdown.stop.prevent="startResize(1, $event)"
                                    @click.stop
                                    @dblclick.stop
                                ></span>
                            </th>
                            <th class="col-players" @click="sortBy('players')">
                                {{ $t('list.players') }}{{ sortMark('players') }}
                                <span
                                    class="col-resizer"
                                    @pointerdown.stop.prevent="startResize(2, $event)"
                                    @click.stop
                                    @dblclick.stop
                                ></span>
                            </th>
                            <th class="col-version" @click="sortBy('version')">
                                {{ $t('list.version') }}{{ sortMark('version') }}
                                <span
                                    class="col-resizer"
                                    @pointerdown.stop.prevent="startResize(3, $event)"
                                    @click.stop
                                    @dblclick.stop
                                ></span>
                            </th>
                            <th class="col-mode" @click="sortBy('mode')">
                                {{ $t('list.gamemode') }}{{ sortMark('mode') }}
                                <span
                                    class="col-resizer"
                                    @pointerdown.stop.prevent="startResize(4, $event)"
                                    @click.stop
                                    @dblclick.stop
                                ></span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr
                            v-for="server in rows"
                            :key="keyOf(server)"
                            :class="{
                                selected: selected && keyOf(server) === keyOf(selected),
                                multi: multiKeys.has(keyOf(server)),
                                offline: server.offline,
                            }"
                            @click="onRowClick(server, $event)"
                            @dblclick="join"
                            @contextmenu.prevent="openContext(server, $event)"
                        >
                            <td class="col-name">
                                <span v-if="server.password" class="lock">🔒</span>
                                {{ server.servername || '—' }}
                                <span v-if="server.offline" class="offline-tag">
                                    {{ $t('browser.offline') }}
                                </span>
                            </td>
                            <td class="col-ping mono">
                                {{ server.offline ? '—' : Math.round(toMillis(server.elapsed)) }}
                            </td>
                            <td class="col-players mono">
                                {{ server.players }}/{{ server.maxplayers }}
                            </td>
                            <td class="col-version mono">
                                {{ server.offline ? '—' : server.version }}
                            </td>
                            <td class="col-mode">
                                {{ server.offline ? '—' : server.gamemode }}
                            </td>
                        </tr>
                    </tbody>
                </table>

                <p v-if="loading && !rows.length" class="state">
                    {{ $t('internet.loading') }}
                </p>
                <p v-else-if="currentError && !rows.length" class="state error">
                    {{ currentError }} — {{ $t('internet.hint') }}
                </p>
                <p v-else-if="!rows.length" class="state">{{ $t('list.empty') }}</p>
            </div>

            <aside class="players">
                <header class="players-head">
                    {{ $t('browser.players') }}
                    <span v-if="selected" class="mono">
                        {{ selected.players }}/{{ selected.maxplayers }}
                    </span>
                </header>
                <ul v-if="selected && selected.players_list.length" class="player-list">
                    <li v-for="(player, index) in selected.players_list" :key="index">
                        {{ player }}
                    </li>
                </ul>
                <p v-else class="state small">{{ $t('browser.noPlayers') }}</p>
            </aside>
        </div>

        <footer v-if="!settingsOpen && !aboutOpen" class="info-bar">
            <div class="info">
                <strong>{{ selected ? selected.servername || '—' : $t('browser.noServer') }}</strong>
                <span v-if="selected" class="mono">
                    {{ selected.server.ip }}:{{ selected.server.port }}
                </span>
                <span v-if="selected">{{ selected.version }}</span>
                <span v-if="selected">{{ selected.gamemode }}</span>
                <span v-if="selected">{{ selected.map }}</span>
            </div>
            <div class="actions">
                <button
                    class="tool star"
                    :disabled="!selected"
                    :title="$t(isFavourite ? 'browser.removeFavourite' : 'browser.addFavourite')"
                    @click="toggleFavourite"
                >
                    {{ isFavourite ? '★' : '☆' }}
                </button>
                <button class="join" :disabled="!selected || selected.offline" @click="join">
                    {{ $t('browser.join') }}
                </button>
            </div>
        </footer>

        <JoinDialog
            v-if="joinTarget"
            :server="joinTarget"
            @close="joinTarget = null"
        />
        <div
            v-if="contextMenu"
            class="context-menu"
            :style="{ left: contextMenu.x + 'px', top: contextMenu.y + 'px' }"
            @click.stop
        >
            <button
                v-if="isContextFavourite"
                class="context-item"
                @click.stop="startEdit"
            >
                {{ $t('browser.edit') }}
            </button>
            <button class="context-item" @click.stop="toggleContextFavourite">
                {{
                    isContextFavourite
                        ? $t('browser.removeFavourite')
                        : $t('browser.addFavourite')
                }}
            </button>
        </div>

        <EditFavouriteModal
            v-if="editTarget"
            :server="editTarget"
            @close="editTarget = null"
            @saved="onFavouriteEdited"
        />
        <SettingsPage v-if="settingsOpen" @close="settingsOpen = false" />
        <AboutPage v-if="aboutOpen" @close="aboutOpen = false" />
        <AddServerModal
            v-if="addOpen"
            @close="addOpen = false"
            @added="onAdded"
        />
    </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import {
    addFavourite,
    errorMessage,
    getLaunchState,
    listFavourites,
    listHistory,
    pingServer,
    removeFavourite,
} from '../bridge';
import {
    internetServers,
    internetServersError,
    internetServersLoading,
    internetServersTotal,
    refreshInternetServers,
    progressbar,
    downloadLabel,
} from '../constants';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { isMock } from '../env';
import type { ServerInfo } from '../types';
import { toMillis } from '../utils';
import AddServerModal from './AddServerModal.vue';
import JoinDialog from './JoinDialog.vue';
import SettingsPage from './SettingsPage.vue';
import AboutPage from './AboutPage.vue';
import EditFavouriteModal from './EditFavouriteModal.vue';

type Tab = 'favourites' | 'internet' | 'official' | 'history';
type SortKey = 'arrival' | 'name' | 'ping' | 'players' | 'version' | 'mode';

const tabs: { id: Tab; label: string }[] = [
    { id: 'favourites', label: 'tabs.favourites' },
    { id: 'internet', label: 'tabs.internet' },
    { id: 'official', label: 'tabs.official' },
    { id: 'history', label: 'tabs.history' },
];

const tab = ref<Tab>('favourites');
const favourites = ref<ServerInfo[]>([]);
const history = ref<ServerInfo[]>([]);
const favouriteKeys = ref<Set<string>>(new Set());
const loading = ref(false);
const error = ref('');
const selected = ref<ServerInfo | null>(null);
const joinTarget = ref<ServerInfo | null>(null);
const settingsOpen = ref(false);
const aboutOpen = ref(false);
const contextMenu = ref<{ x: number; y: number; server: ServerInfo } | null>(null);
const multiKeys = ref<Set<string>>(new Set());
const editTarget = ref<ServerInfo | null>(null);
const addOpen = ref(false);
const sortKey = ref<SortKey>('arrival');
const sortAsc = ref(true);

const COLUMN_WIDTHS_KEY = 'vcmp.serverColumnWidths';
const MIN_COLUMN_WIDTHS = [140, 44, 52, 60, 72];
const DEFAULT_COLUMN_WIDTHS = [440, 52, 64, 72, 200];

function loadColumnWidths(): number[] {
    try {
        const raw = localStorage.getItem(COLUMN_WIDTHS_KEY);
        if (raw) {
            const parsed: unknown = JSON.parse(raw);
            if (
                Array.isArray(parsed) &&
                parsed.length === DEFAULT_COLUMN_WIDTHS.length &&
                parsed.every(
                    (value) =>
                        typeof value === 'number' &&
                        Number.isFinite(value) &&
                        value > 0,
                )
            ) {
                const values = parsed as number[];
                return values.map((value, index) =>
                    Math.max(MIN_COLUMN_WIDTHS[index], value),
                );
            }
        }
    } catch {
        // 本地存储不可用或数据损坏时用默认值。
    }
    return [...DEFAULT_COLUMN_WIDTHS];
}

const columnWidths = ref(loadColumnWidths());
const tableWrap = ref<HTMLElement | null>(null);
const tableWidth = computed(() =>
    columnWidths.value.reduce((sum, width) => sum + width, 0),
);

function saveColumnWidths() {
    try {
        localStorage.setItem(
            COLUMN_WIDTHS_KEY,
            JSON.stringify(columnWidths.value),
        );
    } catch {
        // 忽略存储失败。
    }
}

/** 容器变宽/变窄时优先调整服务器名称列，其余列保持用户拖出来的宽度。 */
function fitColumnsToWrap() {
    const wrap = tableWrap.value;
    if (!wrap) return;
    const available = wrap.clientWidth;
    if (available <= 0) return;

    const widths = [...columnWidths.value];
    const total = widths.reduce((sum, width) => sum + width, 0);
    if (total < available) {
        widths[0] += available - total;
    } else if (total > available) {
        widths[0] = Math.max(
            MIN_COLUMN_WIDTHS[0],
            widths[0] - (total - available),
        );
    } else {
        return;
    }
    columnWidths.value = widths;
}

let columnObserver: ResizeObserver | null = null;

watch(
    tableWrap,
    (element) => {
        columnObserver?.disconnect();
        columnObserver = null;
        if (!element) return;
        fitColumnsToWrap();
        if (typeof ResizeObserver !== 'undefined') {
            columnObserver = new ResizeObserver(() => fitColumnsToWrap());
            columnObserver.observe(element);
        }
    },
    { flush: 'post' },
);

onBeforeUnmount(() => {
    columnObserver?.disconnect();
});

function startResize(index: number, event: PointerEvent) {
    const target = event.currentTarget;
    if (!(target instanceof HTMLElement)) return;
    const handle: HTMLElement = target;

    const startX = event.clientX;
    const startWidths = [...columnWidths.value];
    const previousUserSelect = document.body.style.userSelect;
    const previousCursor = document.body.style.cursor;

    function onMove(moveEvent: PointerEvent) {
        const next = [...startWidths];
        next[index] = Math.max(
            MIN_COLUMN_WIDTHS[index],
            startWidths[index] + (moveEvent.clientX - startX),
        );
        columnWidths.value = next;
    }

    function finish(finishEvent: PointerEvent) {
        window.removeEventListener('pointermove', onMove);
        window.removeEventListener('pointerup', finish);
        window.removeEventListener('pointercancel', finish);
        try {
            handle.releasePointerCapture(finishEvent.pointerId);
        } catch {
            // 指针捕获可能已被浏览器释放。
        }
        document.body.style.userSelect = previousUserSelect;
        document.body.style.cursor = previousCursor;
        saveColumnWidths();
    }

    try {
        handle.setPointerCapture(event.pointerId);
    } catch {
        // 不支持时仍由 window 事件处理。
    }
    document.body.style.userSelect = 'none';
    document.body.style.cursor = 'col-resize';
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', finish);
    window.addEventListener('pointercancel', finish);
}


function keyOf(server: ServerInfo) {
    return server.server.ip + ':' + server.server.port;
}

function compareBy(key: SortKey, a: ServerInfo, b: ServerInfo) {
    switch (key) {
        case 'name':
            return a.servername.localeCompare(b.servername);
        case 'ping':
            return toMillis(a.elapsed) - toMillis(b.elapsed);
        case 'players':
            return a.players - b.players;
        case 'version':
            return a.version.localeCompare(b.version);
        case 'mode':
            return a.gamemode.localeCompare(b.gamemode);
        default:
            return 0;
    }
}

const rows = computed(() => {
    let list: ServerInfo[];
    if (tab.value === 'official') {
        list = internetServers.value.filter((server) => server.server.official);
    } else if (tab.value === 'favourites') {
        list = favourites.value;
    } else if (tab.value === 'history') {
        list = history.value;
    } else {
        list = internetServers.value;
    }

    const copy = [...list];
    // 默认按“出现顺序”显示；点表头才切换排序。
    if (sortKey.value !== 'arrival') {
        const direction = sortAsc.value ? 1 : -1;
        copy.sort((a, b) => direction * compareBy(sortKey.value, a, b));
    }
    return copy;
});

const currentLoading = computed(() => {
    if (tab.value === 'internet' || tab.value === 'official') {
        return internetServersLoading.value;
    }
    return loading.value;
});

const currentTotal = computed(() => {
    if (tab.value === 'internet' || tab.value === 'official') {
        return internetServersTotal.value;
    }
    return 0;
});

function sortBy(key: SortKey) {
    if (sortKey.value === key) {
        sortAsc.value = !sortAsc.value;
    } else {
        sortKey.value = key;
        sortAsc.value = true;
    }
}

function sortMark(key: SortKey) {
    if (sortKey.value !== key) return '';
    return sortAsc.value ? ' ▲' : ' ▼';
}

const currentError = computed(() => {
    if (tab.value === 'internet' || tab.value === 'official') {
        return internetServersError.value;
    }
    return error.value;
});

const isFavourite = computed(() => {
    if (!selected.value) return false;
    return favouriteKeys.value.has(keyOf(selected.value));
});

watch(rows, (list) => {
    if (!selected.value || !list.some((server) => keyOf(server) === keyOf(selected.value!))) {
        selected.value = list[0] ?? null;
    }
});

watch(tab, (value) => {
    multiKeys.value.clear();
    if (value === 'favourites' && !favourites.value.length) loadFavourites();
    if (value === 'history' && !history.value.length) loadHistory();
    if (value === 'internet' || value === 'official') refreshInternetServers();
});

function onTabClick(id: Tab) {
    if (id === tab.value) {
        // 再点一次当前“互联网/官方”标签也刷新；切换时由 watch(tab) 触发。
        if (id === 'internet' || id === 'official') refreshInternetServers();
        return;
    }
    tab.value = id;
}

onMounted(() => {
    refreshInternetServers();

    // 首次启动（创建 .vcmp_launcher.toml）先打开“关于”。
    getLaunchState()
        .then((state) => {
            if (state.first_run) aboutOpen.value = true;
        })
        .catch(() => {});

    // 默认落在收藏；收藏为空则落到官方服务器。
    listFavourites()
        .then((saved) => {
            tab.value = saved.length ? 'favourites' : 'official';
        })
        .catch(() => {
            tab.value = 'official';
        });

    loadFavourites();
});

async function loadFavourites() {
    loading.value = true;
    error.value = '';
    favourites.value = [];
    multiKeys.value.clear();
    try {
        const saved = await listFavourites();
        favouriteKeys.value = new Set(
            saved.map((item) => item.server.ip + ':' + item.server.port),
        );
        // 逐个 ping，先返回的先出现。
        await Promise.all(
            saved.map(async (item) => {
                try {
                    favourites.value.push(await pingServer(item.server, 4000));
                } catch {
                    // 离线也要保留在列表里，方便用户删除或稍后重试。
                    favourites.value.push({
                        server: item.server,
                        servername: item.server.ip + ':' + item.server.port,
                        gamemode: '—',
                        map: '—',
                        players: 0,
                        maxplayers: 0,
                        password: false,
                        players_list: [],
                        version: '—',
                        elapsed: { secs: 9999, nanos: 0 },
                        offline: true,
                    });
                }
            }),
        );
    } catch (reason) {
        error.value = errorMessage(reason);
    } finally {
        loading.value = false;
    }
}

async function loadHistory() {
    loading.value = true;
    error.value = '';
    history.value = [];
    try {
        const saved = await listHistory(50);
        const seen = new Set<string>();
        const servers = saved
            .map((item) => item.server)
            .filter((server) => {
                const key = server.ip + ':' + server.port;
                if (seen.has(key)) return false;
                seen.add(key);
                return true;
            });
        await Promise.all(
            servers.map(async (server) => {
                try {
                    history.value.push(await pingServer(server, 4000));
                } catch {
                    // 历史服务器可能已下线。
                }
            }),
        );
    } catch (reason) {
        error.value = errorMessage(reason);
    } finally {
        loading.value = false;
    }
}

async function refresh() {
    if (tab.value === 'favourites') {
        await loadFavourites();
    } else if (tab.value === 'history') {
        await loadHistory();
    } else {
        await refreshInternetServers();
    }
}

async function toggleFavourite() {
    if (!selected.value) return;
    const server = selected.value.server;
    try {
        if (isFavourite.value) {
            await removeFavourite(server);
        } else {
            await addFavourite(server);
        }
        await loadFavourites();
    } catch (reason) {
        error.value = errorMessage(reason);
    }
}

function join() {
    if (selected.value && !selected.value.offline) {
        joinTarget.value = selected.value;
    }
}

const refreshingServerKeys = new Set<string>();

function updateServerInfo(next: ServerInfo) {
    const key = keyOf(next);
    const update = (list: ServerInfo[]) => {
        const index = list.findIndex((item) => keyOf(item) === key);
        if (index !== -1) list[index] = next;
    };
    update(internetServers.value);
    update(favourites.value);
    update(history.value);
    if (selected.value && keyOf(selected.value) === key) {
        selected.value = next;
    }
}

async function refreshServer(server: ServerInfo) {
    const key = keyOf(server);
    if (refreshingServerKeys.has(key)) return;
    refreshingServerKeys.add(key);
    try {
        const fresh = await pingServer(server.server, 3000);
        updateServerInfo({ ...fresh, server: server.server });
    } catch {
        if (!server.offline) {
            updateServerInfo({
                ...server,
                offline: true,
                players: 0,
                maxplayers: 0,
                players_list: [],
                elapsed: { secs: 9999, nanos: 0 },
            });
        }
    } finally {
        refreshingServerKeys.delete(key);
    }
}

function onRowClick(server: ServerInfo, event: MouseEvent) {
    selected.value = server;
    if (!event.ctrlKey && !event.metaKey) {
        void refreshServer(server);
    }
    if (tab.value !== 'favourites') {
        multiKeys.value.clear();
        return;
    }
    const key = keyOf(server);
    if (event.ctrlKey || event.metaKey) {
        const next = new Set(multiKeys.value);
        if (next.has(key)) next.delete(key);
        else next.add(key);
        multiKeys.value = next;
    } else {
        multiKeys.value = new Set([key]);
    }
}

async function deleteSelected() {
    if (!multiKeys.value.size) return;
    const keys = new Set(multiKeys.value);
    const targets = favourites.value.filter((item) => keys.has(keyOf(item)));
    multiKeys.value = new Set();
    try {
        for (const target of targets) {
            await removeFavourite(target.server);
        }
        if (selected.value && keys.has(keyOf(selected.value))) {
            selected.value = null;
        }
        await loadFavourites();
    } catch (reason) {
        error.value = errorMessage(reason);
    }
}

function startEdit() {
    if (selected.value && favouriteKeys.value.has(keyOf(selected.value))) {
        editTarget.value = selected.value;
    }
    contextMenu.value = null;
}

function onFavouriteEdited() {
    loadFavourites();
}

const isContextFavourite = computed(() =>
    contextMenu.value
        ? favouriteKeys.value.has(keyOf(contextMenu.value.server))
        : false,
);

function openContext(server: ServerInfo, event: MouseEvent) {
    selected.value = server;
    contextMenu.value = {
        x: Math.min(event.clientX, window.innerWidth - 190),
        y: Math.min(event.clientY, window.innerHeight - 60),
        server,
    };
}

async function toggleContextFavourite() {
    const target = contextMenu.value;
    if (!target) return;
    const server = target.server.server;
    const key = keyOf(target.server);
    contextMenu.value = null;
    try {
        if (favouriteKeys.value.has(key)) {
            await removeFavourite(server);
        } else {
            await addFavourite(server);
        }
        await loadFavourites();
    } catch (reason) {
        error.value = errorMessage(reason);
    }
}

function onAdded() {
    tab.value = 'favourites';
    loadFavourites();
}

async function startDrag(event: MouseEvent) {
    if (isMock) return;
    const target = event.target as HTMLElement | null;
    if (target && target.closest('button, input, a, .window-controls')) {
        return;
    }
    await getCurrentWindow().startDragging();
}

function minimize() {
    if (!isMock) getCurrentWindow().minimize();
}

function closeApp() {
    if (!isMock) getCurrentWindow().close();
}
</script>

<style scoped>
.launcher {
    display: flex;
    flex-direction: column;
    height: 100vh;
    background: #f0f0f0;
    color: #000;
    font-family: Tahoma, 'Segoe UI', sans-serif;
    font-size: 12px;
}
.titlebar {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 6px 0;
    background: #f0f0f0;
    border-bottom: 1px solid #a0a0a0;
}
.brand {
    font-weight: bold;
    margin-right: 10px;
    padding-bottom: 4px;
}
.tabs {
    display: flex;
    gap: 2px;
}
.tab {
    padding: 3px 12px;
    border: 1px solid #a0a0a0;
    border-bottom: none;
    background: #e4e4e4;
    font-size: 12px;
    cursor: pointer;
}
.tab.active {
    background: #fff;
    position: relative;
    top: 1px;
}
.spacer {
    flex: 1 1 auto;
}
.client {
    margin-right: 8px;
    color: #444;
}
.tool {
    padding: 2px 8px;
    font-size: 12px;
    border: 1px solid #7a7a7a;
    background: #f5f5f5;
    cursor: pointer;
}
.tool:disabled {
    color: #999;
    cursor: default;
}
.body {
    flex: 1 1 auto;
    display: flex;
    gap: 4px;
    min-height: 0;
    padding: 4px;
}
.table-wrap {
    flex: 1 1 auto;
    min-width: 0;
    overflow: auto;
    border: 1px solid #a0a0a0;
    background: #fff;
}
table.servers {
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
}
.servers th {
    position: sticky;
    top: 0;
    background: #ececec;
    border-bottom: 1px solid #a0a0a0;
    border-right: 1px solid #d0d0d0;
    padding: 3px 4px;
    text-align: left;
    font-weight: normal;
    white-space: nowrap;
}
.servers td {
    padding: 2px 4px;
    border-bottom: 1px solid #eee;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.servers tbody tr {
    cursor: default;
}
.servers tbody tr.selected {
    background: #316ac5;
    color: #fff;
}
.col-name {
    width: auto;
}
.col-ping {
    width: 52px;
    text-align: right;
}
.col-players {
    width: 64px;
    text-align: right;
}
.col-version {
    width: 72px;
}
.col-mode {
    width: 180px;
}
.players {
    width: 210px;
    flex: 0 0 210px;
    border: 1px solid #a0a0a0;
    background: #fff;
    display: flex;
    flex-direction: column;
    overflow: hidden;
}
.players-head {
    background: #ececec;
    border-bottom: 1px solid #a0a0a0;
    padding: 3px 6px;
    display: flex;
    justify-content: space-between;
}
.player-list {
    margin: 0;
    padding: 4px 6px;
    list-style: none;
    overflow: auto;
}
.player-list li {
    padding: 1px 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.info-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 6px;
    border-top: 1px solid #a0a0a0;
    background: #f0f0f0;
}
.info {
    flex: 1 1 auto;
    display: flex;
    gap: 12px;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.info strong {
    font-weight: bold;
}
.actions {
    display: flex;
    gap: 4px;
}
.star {
    width: 30px;
}
.join {
    min-width: 90px;
    padding: 3px 12px;
    font-weight: bold;
    border: 1px solid #7a7a7a;
    background: #e1e1e1;
    cursor: pointer;
}
.join:disabled {
    color: #999;
    cursor: default;
}
.state {
    margin: 8px;
    color: #444;
}
.state.error {
    color: #b00020;
}
.state.small {
    font-size: 11px;
    padding: 4px 6px;
}
.statusbar {
    padding: 2px 6px;
    font-size: 11px;
    color: #444;
    background: #e8e8e8;
    border-bottom: 1px solid #c0c0c0;
}
.servers th {
    cursor: pointer;
    user-select: none;
}
.mono {
    font-family: Consolas, monospace;
}
.lock {
    margin-right: 2px;
}
</style>

<style scoped>
.launcher {
    background: var(--bg-color);
    color: var(--color);
    font-family: 'HarmonyOS Sans', system-ui, -apple-system, 'Segoe UI', sans-serif;
    font-size: 13px;
}
.titlebar {
    padding: 10px 16px;
    border-bottom: none;
    gap: 10px;
    background: transparent;
}
.brand {
    font-size: 15px;
    font-weight: 600;
    margin-right: 8px;
    padding: 0;
    letter-spacing: 0.01em;
}
.tabs {
    background: color-mix(in srgb, var(--main-color) 10%, transparent);
    padding: 3px;
    border-radius: 999px;
    gap: 2px;
}
.tab {
    border: none;
    border-radius: 999px;
    background: transparent;
    color: var(--color);
    padding: 6px 14px;
    font-size: 13px;
    cursor: pointer;
    transition: background 0.15s ease, color 0.15s ease;
}
.tab.active {
    background: var(--main-color);
    color: #0b2b2a;
    top: 0;
}
.client {
    opacity: 0.65;
    margin-right: 4px;
    font-size: 12px;
}
.tool {
    padding: 6px 12px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    font-size: 12px;
    cursor: pointer;
    transition: background 0.15s ease;
}
.tool:hover:not(:disabled) {
    background: color-mix(in srgb, var(--main-color) 10%, transparent);
}
.body {
    padding: 0 16px 8px;
    gap: 12px;
}
.table-wrap {
    border: none;
    border-radius: 14px;
    background: color-mix(in srgb, var(--main-color) 4%, var(--bg-color));
    box-shadow: 0 6px 24px rgba(0, 0, 0, 0.07);
}
.servers th {
    position: sticky;
    top: 0;
    background: color-mix(in srgb, var(--main-color) 7%, var(--bg-color));
    border: none;
    color: var(--color);
    opacity: 0.55;
    font-size: 11px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    padding: 10px 12px;
}
.servers td {
    border-bottom: 1px solid color-mix(in srgb, var(--color) 8%, transparent);
    padding: 9px 12px;
    font-size: 13px;
}
.servers tbody tr:hover {
    background: color-mix(in srgb, var(--main-color) 7%, transparent);
}
.servers tbody tr.selected {
    background: color-mix(in srgb, var(--main-color) 18%, transparent);
    color: var(--color);
}
.col-mode {
    width: 200px;
}
.players {
    width: 220px;
    flex: 0 0 220px;
    border: none;
    border-radius: 14px;
    background: color-mix(in srgb, var(--main-color) 4%, var(--bg-color));
    box-shadow: 0 6px 24px rgba(0, 0, 0, 0.07);
}
.players-head {
    border-bottom: 1px solid color-mix(in srgb, var(--color) 10%, transparent);
    background: transparent;
    padding: 10px 12px;
    font-size: 12px;
    opacity: 0.8;
}
.player-list {
    padding: 8px 12px;
    font-size: 13px;
}
.info-bar {
    margin: 0 16px 16px;
    border: none;
    border-radius: 14px;
    background: color-mix(in srgb, var(--main-color) 4%, var(--bg-color));
    box-shadow: 0 6px 24px rgba(0, 0, 0, 0.07);
    padding: 10px 14px;
}
.info {
    gap: 14px;
    font-size: 12px;
}
.info strong {
    font-size: 13px;
}
.star {
    width: 34px;
    border: 1px solid var(--alpha-main-color);
    border-radius: 8px;
    background: transparent;
    color: var(--main-color);
    font-size: 15px;
    cursor: pointer;
}
.join {
    min-width: 96px;
    padding: 8px 18px;
    border: none;
    border-radius: 9px;
    background: var(--main-color);
    color: #0b2b2a;
    font-weight: 600;
    font-size: 13px;
    cursor: pointer;
    box-shadow: 0 4px 14px color-mix(in srgb, var(--main-color) 35%, transparent);
}
.join:disabled {
    opacity: 0.4;
    box-shadow: none;
    cursor: default;
}
.statusbar {
    background: transparent;
    border: none;
    padding: 0 18px 4px;
    font-size: 11px;
    opacity: 0.55;
    letter-spacing: 0.02em;
}
.state {
    opacity: 0.7;
    font-size: 12px;
}
</style>


<style scoped>
.titlebar {
    flex-wrap: nowrap;
    overflow: hidden;
}
.brand {
    white-space: nowrap;
    flex: 0 0 auto;
}
.tabs {
    flex: 0 0 auto;
}
.tab {
    white-space: nowrap;
}
.client {
    white-space: nowrap;
}
.tool {
    white-space: nowrap;
    flex: 0 0 auto;
}
</style>


<style scoped>
.tab,
.tool,
.join,
.star,
.client {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    white-space: nowrap;
}
.tab {
    min-height: 28px;
}
.tool {
    min-height: 30px;
}
.join {
    min-height: 34px;
}
.star {
    min-height: 34px;
}
.servers th,
.servers td {
    white-space: nowrap;
}
.servers td {
    line-height: 1.35;
}
.info {
    align-items: baseline;
}
.info span,
.info strong {
    white-space: nowrap;
}
.info span {
    overflow: hidden;
    text-overflow: ellipsis;
}
</style>


<style scoped>
.titlebar {
    user-select: none;
}
.window-controls {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-left: 6px;
}
.win-btn {
    width: 30px;
    height: 28px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--color);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 12px;
}
.win-btn:hover {
    background: color-mix(in srgb, var(--main-color) 14%, transparent);
}
.win-btn.close:hover {
    background: #e5484d;
    color: #fff;
}
</style>


<style scoped>
.titlebar {
    height: 56px;
    min-height: 56px;
    max-height: 56px;
    padding: 10px 16px;
    box-sizing: border-box;
}
.tab {
    height: 30px;
    min-height: 30px;
    line-height: 18px;
    box-sizing: border-box;
    font-weight: 400;
}
.tab.active {
    font-weight: 400;
}
.spacer {
    min-height: 30px;
}
</style>


<style scoped>
.download-pill {
    padding: 4px 10px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--main-color) 16%, transparent);
    color: var(--color);
    font-size: 11px;
    white-space: nowrap;
}
</style>


<style scoped>
.page-label {
    font-size: 15px;
    font-weight: 600;
    opacity: 0.85;
    white-space: nowrap;
}
</style>


<style scoped>
.offline {
    opacity: 0.55;
}
.offline-tag {
    margin-left: 6px;
    padding: 0 6px;
    border-radius: 999px;
    border: 1px solid currentColor;
    font-size: 10px;
    opacity: 0.8;
}
</style>


<style scoped>
.context-menu {
    position: fixed;
    z-index: 50;
    min-width: 170px;
    padding: 4px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--main-color) 6%, var(--bg-color));
    box-shadow: 0 12px 40px rgba(0, 0, 0, 0.35);
}
.context-item {
    width: 100%;
    text-align: left;
    padding: 7px 10px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--color);
    font-size: 13px;
    cursor: pointer;
}
.context-item:hover {
    background: color-mix(in srgb, var(--main-color) 16%, transparent);
}
</style>


<style scoped>
.servers tbody tr.multi {
    background: color-mix(in srgb, var(--main-color) 10%, transparent);
    box-shadow: inset 3px 0 0 var(--main-color);
}
.tool.danger {
    color: #e5484d;
    border-color: color-mix(in srgb, #e5484d 45%, transparent);
}
.tool.danger:hover:not(:disabled) {
    background: color-mix(in srgb, #e5484d 14%, transparent);
}
</style>

<style scoped>
.servers th {
    user-select: none;
}
.col-resizer {
    position: absolute;
    top: 0;
    right: 0;
    width: 8px;
    height: 100%;
    cursor: col-resize;
    touch-action: none;
    z-index: 2;
}
.col-resizer::after {
    content: '';
    position: absolute;
    top: 20%;
    bottom: 20%;
    right: 3px;
    width: 1px;
    background: transparent;
    transition: background 0.15s ease;
}
.col-resizer:hover::after,
.col-resizer:active::after {
    background: var(--main-color);
}
</style>
