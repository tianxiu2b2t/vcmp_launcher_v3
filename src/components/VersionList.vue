<template>
    <section class="version-list">
        <header class="head">
            <h3>{{ $t('versions.listTitle') }}</h3>
            <button class="small" :disabled="versionsLoading" @click="refreshVersions">
                {{ versionsLoading ? $t('versions.loading') : $t('versions.refresh') }}
            </button>
        </header>

        <p v-if="versionsError" class="error">
            {{ $t('versions.error') }}：{{ versionsError }}
        </p>

        <table>
            <thead>
                <tr>
                    <th></th>
                    <th>{{ $t('versions.version') }}</th>
                    <th>Build</th>
                    <th>{{ $t('versions.platform') }}</th>
                    <th>{{ $t('versions.status') }}</th>
                    <th></th>
                </tr>
            </thead>
            <tbody>
                <tr
                    v-for="item in versions"
                    :key="item.version"
                    :class="{ selected: item.version === selectedVersion }"
                >
                    <td>
                        <input
                            v-model="selectedVersion"
                            type="radio"
                            :value="item.version"
                            :disabled="!item.installed"
                        />
                    </td>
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
                        <button class="small" :disabled="!!downloading" @click="install(item)">
                            {{ item.installed ? $t('versions.reinstall') : $t('versions.install') }}
                        </button>
                    </td>
                </tr>
            </tbody>
        </table>

        <div v-if="downloading" class="progress">
            <span>{{ statusText }}</span>
            <span class="mono">{{ Math.round(progressbar) }}%</span>
        </div>
        <p v-if="downloadError" class="error">{{ downloadError }}</p>
        <p class="hint">{{ $t('versions.hint') }}</p>
    </section>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { downloadVersion, errorMessage, getRandomObjectId } from '../bridge';
import {
    progressbar,
    refreshVersions,
    selectedVersion,
    versions,
    versionsError,
    versionsLoading,
} from '../constants';
import type { VersionStatus } from '../types';

const { t } = useI18n();
const downloading = ref('');
const downloadError = ref('');
const downloadStatus = ref('');
let unlisten: UnlistenFn | null = null;

const statusText = computed(() => {
    switch (downloadStatus.value) {
        case 'Downloading':
            return t('versions.downloading');
        case 'Unpacking':
            return t('versions.unpacking');
        case 'Done':
            return t('versions.done');
        default:
            return downloadStatus.value;
    }
});

onMounted(refreshVersions);

async function install(item: VersionStatus) {
    if (downloading.value) return;
    downloading.value = item.version;
    downloadError.value = '';
    downloadStatus.value = 'Downloading';
    progressbar.value = 0;

    const echoId = await getRandomObjectId();
    unlisten = await listen<{ status: string; progress: number }>(echoId, (event) => {
        downloadStatus.value = event.payload.status;
        progressbar.value = event.payload.progress ?? 0;
    });

    try {
        await downloadVersion(item.version, echoId);
        downloadStatus.value = 'Done';
        await refreshVersions();
        selectedVersion.value = item.version;
    } catch (error) {
        downloadStatus.value = '';
        downloadError.value = errorMessage(error);
    } finally {
        unlisten?.();
        unlisten = null;
        downloading.value = '';
        progressbar.value = 0;
    }
}
</script>

<style scoped>
.version-list {
    border: 1px solid #a0a0a0;
    background: #fff;
    padding: 6px;
}
.head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 4px;
}
.head h3 {
    margin: 0;
    font-size: 12px;
}
table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
}
th,
td {
    text-align: left;
    padding: 3px 4px;
    border-bottom: 1px solid #e0e0e0;
}
th {
    background: #ececec;
    font-weight: normal;
}
tr.selected {
    background: #cfe0ff;
}
.actions {
    text-align: right;
}
.badge {
    font-size: 11px;
    padding: 0 4px;
    border: 1px solid currentColor;
}
.badge.xp {
    color: #1a7f37;
}
.badge.vista {
    color: #666;
}
.small {
    padding: 1px 8px;
    font-size: 12px;
}
.mono {
    font-family: Consolas, monospace;
}
.hint {
    margin: 4px 0 0;
    color: #666;
    font-size: 11px;
}
.error {
    color: #b00020;
    font-size: 12px;
}
.progress {
    display: flex;
    justify-content: space-between;
    padding-top: 4px;
    font-size: 12px;
}
</style>

<style scoped>
.version-list {
    border: none;
    border-radius: 12px;
    background: color-mix(in srgb, var(--main-color) 4%, var(--bg-color));
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--color) 8%, transparent);
    padding: 8px;
}
.head h3 {
    font-size: 12px;
    opacity: 0.8;
}
table {
    font-size: 12px;
}
th {
    background: transparent;
    color: var(--color);
    opacity: 0.55;
    font-size: 11px;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    border-bottom: 1px solid color-mix(in srgb, var(--color) 10%, transparent);
}
td {
    border-bottom: 1px solid color-mix(in srgb, var(--color) 7%, transparent);
    padding: 6px 4px;
}
tr.selected {
    background: color-mix(in srgb, var(--main-color) 16%, transparent);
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
.hint {
    opacity: 0.55;
}
</style>

