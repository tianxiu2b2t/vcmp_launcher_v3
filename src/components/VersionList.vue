<template>
    <section class="version-list">
        <header class="head">
            <h3>{{ $t('versions.listTitle') }}</h3>
            <span class="spacer"></span>
            <button class="small" :disabled="busy || scanning" @click="scanLegacy">
                {{ scanning ? $t('versions.scanning') : $t('versions.scanLegacy') }}
            </button>
            <button class="small" :disabled="busy || !missing.length" @click="downloadAll">
                {{ $t('versions.downloadAll') }}
            </button>
            <button class="small" :disabled="busy || versionsLoading" @click="refreshVersions">
                {{ versionsLoading ? $t('versions.loading') : $t('versions.refresh') }}
            </button>
        </header>

        <p v-if="versionsError" class="error">
            {{ $t('versions.error') }}：{{ versionsError }}
        </p>

        <table>
            <thead>
                <tr>
                    <th>{{ $t('versions.version') }}</th>
                    <th>Build</th>
                    <th>{{ $t('versions.platform') }}</th>
                    <th>{{ $t('versions.status') }}</th>
                    <th></th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="item in versions" :key="item.version">
                    <td class="mono">{{ item.version }}</td>
                    <td class="mono">{{ item.build_id }}</td>
                    <td>
                        <span class="badge" :class="item.xp_compatible ? 'xp' : 'vista'">
                            {{ item.xp_compatible ? $t('versions.xp') : $t('versions.vista') }}
                        </span>
                    </td>
                    <td>
                        {{ item.installed ? $t('versions.installed') : $t('versions.notInstalled') }}
                    </td>
                    <td class="actions">
                        <button class="small" :disabled="busy" @click="downloadOne(item)">
                            {{ item.installed ? $t('versions.reinstall') : $t('versions.download') }}
                        </button>
                    </td>
                </tr>
            </tbody>
        </table>

        <div v-if="busy" class="progress">
            <span>{{ statusText }}</span>
            <span class="mono">{{ Math.round(percent) }}%</span>
            <button class="small danger" :disabled="cancelling" @click="cancelCurrent">
                {{ $t('versions.cancel') }}
            </button>
        </div>
        <p v-if="downloadError" class="error">{{ downloadError }}</p>
        <p v-if="scanMessage" class="scan-result">{{ scanMessage }}</p>
        <p class="hint">{{ $t('versions.hint') }}</p>
    </section>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { listen } from '../events';
import {
    cancelDownload,
    downloadVersion,
    errorMessage,
    getRandomObjectId,
    scanLegacyVersions,
} from '../bridge';
import {
    downloadLabel,
    progressbar,
    refreshVersions,
    versions,
    versionsError,
    versionsLoading,
} from '../constants';
import type { VersionStatus } from '../types';

const { t } = useI18n();

const busy = ref(false);
const scanning = ref(false);
const scanMessage = ref('');
const cancelling = ref(false);
const currentEcho = ref('');
const statusText = ref('');
const percent = ref(0);
const downloadError = ref('');

const missing = computed(() => versions.value.filter((item) => !item.installed));

onMounted(refreshVersions);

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

async function runDownload(version: string): Promise<void> {
    const echoId = await getRandomObjectId();
    currentEcho.value = echoId;
    progressbar.value = 0;
    downloadLabel.value = t('versions.downloading') + ' ' + version;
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
        await downloadVersion(version, echoId);
    } finally {
        unlisten();
        currentEcho.value = '';
        progressbar.value = 0;
        downloadLabel.value = '';
    }
}

async function cancelCurrent() {
    if (!currentEcho.value) return;
    cancelling.value = true;
    try {
        await cancelDownload(currentEcho.value);
    } finally {
        cancelling.value = false;
    }
}

async function scanLegacy() {
    if (scanning.value) return;
    scanning.value = true;
    downloadError.value = '';
    scanMessage.value = '';
    try {
        const imported = await scanLegacyVersions();
        await refreshVersions();
        scanMessage.value = imported.length
            ? t('versions.imported', { n: imported.length })
            : t('versions.noneFound');
    } catch (error) {
        downloadError.value = errorMessage(error);
    } finally {
        scanning.value = false;
    }
}

async function downloadOne(item: VersionStatus) {
    if (busy.value) return;
    busy.value = true;
    downloadError.value = '';
    percent.value = 0;
    statusText.value = t('versions.downloading') + ' ' + item.version;
    try {
        await runDownload(item.version);
        await refreshVersions();
    } catch (error) {
        downloadError.value = errorMessage(error);
    } finally {
        busy.value = false;
        percent.value = 0;
    }
}

async function downloadAll() {
    if (busy.value || !missing.value.length) return;
    busy.value = true;
    downloadError.value = '';
    const queue = [...missing.value];
    try {
        for (let index = 0; index < queue.length; index += 1) {
            const item = queue[index];
            statusText.value = t('versions.downloadingAll', {
                current: index + 1,
                total: queue.length,
                version: item.version,
            });
            percent.value = 0;
            await runDownload(item.version);
        }
        await refreshVersions();
    } catch (error) {
        downloadError.value = errorMessage(error);
    } finally {
        busy.value = false;
        percent.value = 0;
    }
}
</script>

<style scoped>
.version-list {
    border: none;
    border-radius: 12px;
    background: color-mix(in srgb, var(--main-color) 4%, var(--bg-color));
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--color) 8%, transparent);
    padding: 8px;
}
.head {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 6px;
}
.head h3 {
    margin: 0;
    font-size: 12px;
    opacity: 0.8;
}
.spacer {
    flex: 1 1 auto;
}
table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
}
th {
    text-align: left;
    padding: 5px 4px;
    background: transparent;
    color: var(--color);
    opacity: 0.55;
    font-size: 11px;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    border-bottom: 1px solid color-mix(in srgb, var(--color) 10%, transparent);
}
td {
    text-align: left;
    padding: 6px 4px;
    border-bottom: 1px solid color-mix(in srgb, var(--color) 7%, transparent);
}
.actions {
    text-align: right;
}
.badge {
    font-size: 11px;
    padding: 0 4px;
    border: 1px solid currentColor;
    border-radius: 999px;
}
.badge.xp {
    color: #1a7f37;
}
.badge.vista {
    color: #666;
}
.small {
    border: 1px solid var(--alpha-main-color);
    border-radius: 7px;
    background: transparent;
    color: var(--color);
    padding: 3px 10px;
    font-size: 12px;
    cursor: pointer;
}
.small:disabled {
    opacity: 0.45;
    cursor: default;
}
.mono {
    font-family: Consolas, monospace;
}
.hint {
    margin: 6px 0 0;
    opacity: 0.55;
    font-size: 11px;
}
.error {
    color: #b00020;
    font-size: 12px;
}
.progress {
    display: flex;
    justify-content: space-between;
    padding-top: 6px;
    font-size: 12px;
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

<style scoped>
.scan-result {
    margin: 6px 0 0;
    font-size: 11px;
    color: var(--main-color);
}
</style>
