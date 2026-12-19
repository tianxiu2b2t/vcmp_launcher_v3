<template>
    <div class="overlay" @click.self="emit('close')">
        <div class="dialog">
            <header class="dialog-head">
                <h3>{{ server.servername || server.server.ip }}</h3>
                <span class="mono">{{ server.server.ip }}:{{ server.server.port }}</span>
            </header>
            <p class="meta">
                {{ server.version }} · {{ server.gamemode }} ·
                {{ server.players }}/{{ server.maxplayers }}
            </p>

            <p v-if="versionsLoading" class="muted">{{ $t('join.checking') }}</p>

            <template v-else-if="!supported">
                <p class="error">
                    {{ $t('join.unsupported', { version: targetVersion || '?' }) }}
                </p>
            </template>

            <template v-else-if="!installed">
                <p class="notice">
                    {{ $t('join.needClient', { version: targetVersion }) }}
                </p>
                <button class="download" :disabled="downloading" @click="downloadClient">
                    {{ $t('join.download', { version: targetVersion }) }}
                </button>
                <div v-if="downloading" class="progress">
                    <span>{{ statusText }}</span>
                    <span class="mono">{{ Math.round(percent) }}%</span>
                    <button class="ghost small" @click="cancelClientDownload">
                        {{ $t('versions.cancel') }}
                    </button>
                </div>
            </template>

            <label class="field">
                <span>{{ $t('join.profile') }}</span>
                <select v-model="profile" :disabled="!profileOptions.length">
                    <option v-if="!profileOptions.length" value="">
                        {{ $t('join.noProfile') }}
                    </option>
                    <option v-for="item in profileOptions" :key="item" :value="item">
                        {{ item }}
                    </option>
                </select>
            </label>

            <label v-if="server.password" class="field">
                <span>{{ $t('join.password') }}</span>
                <input v-model="password" type="password" autocomplete="off" />
            </label>

            <section class="resource-box">
                <div class="resource-head">
                    <span class="resource-title">{{ $t('join.storeTitle') }}</span>
                    <span class="spacer"></span>
                    <button
                        class="resource-download"
                        :disabled="!resourceSupported || storeDownloading"
                        @click="startStoreDownload"
                    >
                        {{
                            storeDownloading
                                ? $t('join.storeDownloading')
                                : $t('join.downloadStore')
                        }}
                    </button>
                    <button
                        v-if="storeDownloading"
                        class="ghost small"
                        :disabled="storeCancelling"
                        @click="cancelStoreDownload"
                    >
                        {{ $t('join.cancel') }}
                    </button>
                </div>
                <p class="hint">{{ $t('join.storeHint') }}</p>
                <p v-if="!resourceSupported" class="muted">
                    {{ $t('join.storeUnsupported', { version: targetVersion || '?' }) }}
                </p>
                <div
                    v-if="storeDownloading || storePercent > 0 || storeDone"
                    class="progress"
                >
                    <span>{{ storeStatus || $t('join.storePreparing') }}</span>
                    <span class="mono">{{ Math.round(storePercent) }}%</span>
                </div>
                <p v-if="storeDownloading && storeFile" class="resource-file mono">
                    {{ storeFile }}
                </p>
                <p v-if="storeError" class="error">{{ storeError }}</p>
            </section>

            <p v-if="error" class="error">{{ error }}</p>
            <p v-if="message" class="ok">{{ message }}</p>

            <footer class="dialog-foot">
                <button class="ghost" @click="emit('close')">
                    {{ $t('join.cancel') }}
                </button>
                <button
                    v-if="!launched"
                    class="primary"
                    :disabled="launching || !supported || !installed || !profile || storeDownloading"
                    @click="launchGame"
                >
                    {{ $t('join.launch') }}
                </button>
                <button v-else class="primary" @click="emit('close')">
                    {{ $t('join.ok') }}
                </button>
            </footer>
        </div>
    </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { listen } from '../events';
import {
    cancelDownload,
    downloadStoreResources,
    downloadVersion,
    errorMessage,
    getRandomObjectId,
    launch,
} from '../bridge';
import {
    config,
    downloadLabel,
    progressbar,
    refreshVersions,
    versions,
    versionsLoading,
} from '../constants';
import type { ServerInfo } from '../types';

const props = defineProps<{ server: ServerInfo }>();
const emit = defineEmits<{ (event: 'close'): void }>();
const { t } = useI18n();

const password = ref('');
const profileOptions = computed(() => {
    const names = [...(config.value.game.profiles ?? [])];
    const current = (config.value.game.username ?? '').trim();
    if (current) names.unshift(current);
    return names.filter(
        (name, index) => name && names.indexOf(name) === index,
    );
});
const profile = ref(
    (config.value.game.username ?? '').trim() ||
        profileOptions.value[0] ||
        '',
);
const launching = ref(false);
const launched = ref(false);
const downloading = ref(false);
const currentEcho = ref('');
const percent = ref(0);
const statusText = ref('');
const error = ref('');
const message = ref('');

const storeDownloading = ref(false);
const storeCancelling = ref(false);
const storePercent = ref(0);
const storeStatus = ref('');
const storeFile = ref('');
const storeDone = ref(false);
const storeError = ref('');
const storeEcho = ref('');

interface StoreProgressPayload {
    scope?: string;
    percent?: number;
    progress?: number;
    files_done?: number;
    files_total?: number;
    bytes_done?: number;
    bytes_total?: number | null;
    file?: string;
    status?: string;
}

const targetVersion = computed(() => props.server.version.trim());
const info = computed(() =>
    versions.value.find(
        (item) => item.version.toLowerCase() === targetVersion.value.toLowerCase(),
    ),
);
const supported = computed(() => Boolean(info.value));
const installed = computed(() => info.value?.installed ?? false);

// 与 launcher_core::store_download::target_for_version 保持一致。
const RESOURCE_TARGETS: Record<string, string> = {
    '0.4.7.1': '0471',
    '0.4.7.0': '0470',
    '04rel004': 'rel004',
    '04rel006': 'rel006',
};
const resourceSupported = computed(() =>
    Object.prototype.hasOwnProperty.call(
        RESOURCE_TARGETS,
        targetVersion.value.toLowerCase(),
    ),
);

onMounted(() => {
    if (!versions.value.length) refreshVersions();
});

onBeforeUnmount(() => {
    if (storeEcho.value) {
        void cancelDownload(storeEcho.value);
    }
});

function statusLabel(status: string) {
    switch (status) {
        case 'Downloading':
            return t('versions.downloading');
        case 'Unpacking':
            return t('versions.unpacking');
        case 'Done':
            return t('versions.done');
        default:
            return status;
    }
}

async function downloadClient() {
    if (downloading.value || !supported.value) return;
    downloading.value = true;
    error.value = '';
    percent.value = 0;
    statusText.value = t('versions.downloading');

    const echoId = await getRandomObjectId();
    currentEcho.value = echoId;
    downloadLabel.value = t('versions.downloading') + ' ' + targetVersion.value;
    progressbar.value = 0;
    const unlisten = await listen<{ status: string; progress: number }>(
        echoId,
        (event) => {
            statusText.value = statusLabel(event.payload.status);
            percent.value = event.payload.progress ?? 0;
            progressbar.value = percent.value;
            downloadLabel.value = statusText.value;
        },
    );
    try {
        await downloadVersion(targetVersion.value, echoId);
        await refreshVersions();
    } catch (reason) {
        error.value = errorMessage(reason);
    } finally {
        unlisten();
        currentEcho.value = '';
        downloading.value = false;
        percent.value = 0;
        progressbar.value = 0;
        downloadLabel.value = '';
    }
}

async function cancelClientDownload() {
    if (!currentEcho.value) return;
    await cancelDownload(currentEcho.value);
}

async function startStoreDownload() {
    if (!resourceSupported.value || storeDownloading.value) return;
    storeDownloading.value = true;
    storeDone.value = false;
    storeError.value = '';
    storeStatus.value = t('join.storePreparing');
    storePercent.value = 0;
    storeFile.value = '';

    const echoId = await getRandomObjectId();
    storeEcho.value = echoId;
    const unlisten = await listen<StoreProgressPayload>(echoId, (event) => {
        const payload = event.payload;
        if (typeof payload.percent === 'number') {
            storePercent.value = Math.max(0, Math.min(100, payload.percent));
        } else if (typeof payload.progress === 'number') {
            storePercent.value = Math.max(0, Math.min(100, payload.progress));
        }
        if (payload.scope === 'overall') {
            storeStatus.value = t('join.storeFiles', {
                done: payload.files_done ?? 0,
                total: payload.files_total ?? 0,
            });
        } else if (payload.scope === 'file') {
            storeFile.value = payload.file ?? '';
        }
    });
    try {
        const result = await downloadStoreResources(
            props.server.server,
            targetVersion.value,
            password.value || undefined,
            echoId,
        );
        if (result.cancelled) {
            storeStatus.value = t('join.storeCancelled');
        } else {
            storeDone.value = true;
            storePercent.value = 100;
            storeStatus.value = t('join.storeDone');
        }
    } catch (reason) {
        storeError.value = errorMessage(reason);
        storeStatus.value = '';
        storePercent.value = 0;
        storeFile.value = '';
        storeDone.value = false;
    } finally {
        unlisten();
        storeEcho.value = '';
        storeDownloading.value = false;
        storeCancelling.value = false;
    }
}

async function cancelStoreDownload() {
    if (!storeEcho.value) return;
    storeCancelling.value = true;
    await cancelDownload(storeEcho.value);
}

async function launchGame() {
    if (!installed.value) return;
    launching.value = true;
    error.value = '';
    message.value = '';
    try {
        const pid = await launch(
            props.server.server,
            targetVersion.value,
            password.value || undefined,
            profile.value || undefined,
        );
        launched.value = true;
        message.value = t('join.launched', { pid });
    } catch (reason) {
        error.value = errorMessage(reason);
    } finally {
        launching.value = false;
    }
}
</script>

<style scoped>
.overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.45);
    backdrop-filter: blur(2px);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 20;
    padding: 16px;
}
.dialog {
    width: min(440px, 100%);
    background: color-mix(in srgb, var(--main-color) 4%, var(--bg-color));
    color: var(--color);
    border-radius: 16px;
    padding: 20px;
    box-shadow: 0 24px 70px rgba(0, 0, 0, 0.4);
    display: flex;
    flex-direction: column;
    gap: 12px;
}
.dialog-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
}
.dialog-head h3 {
    margin: 0;
    font-size: 1.05rem;
}
.meta {
    margin: 0;
    opacity: 0.65;
    font-size: 0.85rem;
}
.muted {
    margin: 0;
    opacity: 0.6;
    font-size: 0.85rem;
}
.notice {
    margin: 0;
    font-size: 0.85rem;
    opacity: 0.85;
}
.download {
    align-self: flex-start;
    border: 1px solid var(--main-color);
    background: transparent;
    color: var(--main-color);
    border-radius: 8px;
    padding: 7px 14px;
    font-size: 0.85rem;
    cursor: pointer;
}
.download:disabled {
    opacity: 0.5;
    cursor: default;
}
.progress {
    display: flex;
    justify-content: space-between;
    font-size: 0.8rem;
    opacity: 0.8;
}
.resource-box {
    border: 1px solid var(--alpha-main-color);
    border-radius: 10px;
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 6px;
}
.resource-head {
    display: flex;
    align-items: center;
    gap: 8px;
}
.resource-title {
    font-size: 0.85rem;
    font-weight: 600;
}
.resource-head .spacer {
    flex: 1 1 auto;
}
.resource-box .hint {
    margin: 0;
    opacity: 0.6;
    font-size: 0.75rem;
    line-height: 1.4;
}
.resource-file {
    margin: 0;
    font-size: 0.75rem;
    opacity: 0.6;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}
.resource-download {
    padding: 5px 12px;
    border-radius: 8px;
    border: 1px solid var(--main-color);
    background: transparent;
    color: var(--main-color);
    font-size: 0.8rem;
    cursor: pointer;
}
.resource-download:disabled {
    opacity: 0.5;
    cursor: default;
}
.field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 0.85rem;
}
.field input {
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: inherit;
    outline: none;
}
.field input:focus {
    border-color: var(--main-color);
}
.field select {
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: var(--bg-color);
    color: var(--color);
    outline: none;
}
.field select:focus {
    border-color: var(--main-color);
}
.field select:disabled {
    opacity: 0.6;
}
.dialog-foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
}
.ghost {
    padding: 7px 14px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    cursor: pointer;
}
.primary {
    padding: 7px 18px;
    border-radius: 8px;
    border: none;
    background: var(--main-color);
    color: #0b2b2a;
    font-weight: 600;
    cursor: pointer;
}
.primary:disabled {
    opacity: 0.45;
    cursor: default;
}
.error {
    margin: 0;
    color: #e5484d;
    font-size: 0.85rem;
}
.ok {
    margin: 0;
    color: #2f9e44;
    font-size: 0.85rem;
}
.mono {
    font-family: ui-monospace, SFMono-Regular, Consolas, monospace;
}
</style>

<style scoped>
button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    white-space: nowrap;
}
.small,
.primary,
.download,
.ghost {
    min-height: 28px;
}
</style>

