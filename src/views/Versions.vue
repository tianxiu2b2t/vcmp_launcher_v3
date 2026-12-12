<template>
    <div class="versions-page">
        <header class="hero">
            <h1>{{ $t('versions.title') }}</h1>
            <p>{{ $t('versions.pageHint') }}</p>
        </header>

        <section class="panel">
            <header class="panel-head">
                <h2>{{ $t('versions.listTitle') }}</h2>
                <button class="ghost" :disabled="versionsLoading" @click="refreshVersions">
                    {{ versionsLoading ? $t('versions.loading') : $t('versions.refresh') }}
                </button>
            </header>

            <p v-if="versionsError" class="error">
                {{ $t('versions.error') }}：{{ versionsError }}
            </p>

            <table class="versions">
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
                            <span
                                class="badge"
                                :class="item.xp_compatible ? 'xp' : 'vista'"
                            >
                                {{
                                    item.xp_compatible
                                        ? $t('versions.xp')
                                        : $t('versions.vista')
                                }}
                            </span>
                        </td>
                        <td>
                            {{
                                item.installed
                                    ? $t('versions.installed')
                                    : $t('versions.notInstalled')
                            }}
                        </td>
                        <td class="actions">
                            <button
                                class="primary"
                                :disabled="!!downloading"
                                @click="install(item)"
                            >
                                {{
                                    item.installed
                                        ? $t('versions.reinstall')
                                        : $t('versions.install')
                                }}
                            </button>
                        </td>
                    </tr>
                </tbody>
            </table>

            <p
                v-if="!versions.length && !versionsLoading && !versionsError"
                class="muted"
            >
                {{ $t('versions.empty') }}
            </p>

            <div v-if="downloading" class="progress">
                <span>{{ statusText }}</span>
                <span class="mono">{{ Math.round(progressbar) }}%</span>
            </div>
            <p v-if="downloadError" class="error">{{ downloadError }}</p>
            <p class="muted">{{ $t('versions.hint') }}</p>
        </section>
    </div>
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
    unlisten = await listen<{ status: string; progress: number }>(
        echoId,
        (event) => {
            downloadStatus.value = event.payload.status;
            progressbar.value = event.payload.progress ?? 0;
        },
    );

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
.versions-page {
    display: flex;
    flex-direction: column;
    gap: 16px;
}
.hero h1 {
    margin: 0 0 4px;
    font-size: 1.4rem;
}
.hero p {
    margin: 0;
    opacity: 0.7;
    font-size: 0.9rem;
}
.panel {
    border: 1px solid var(--alpha-main-color);
    border-radius: 10px;
    padding: 16px;
}
.panel-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 8px;
}
.panel-head h2 {
    margin: 0;
    font-size: 1rem;
    opacity: 0.8;
}
table.versions {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.9rem;
}
table.versions th,
table.versions td {
    text-align: left;
    padding: 8px 6px;
    border-bottom: 1px solid var(--alpha-main-color);
}
table.versions tr.selected {
    background: color-mix(in srgb, var(--main-color) 12%, transparent);
}
.actions {
    text-align: right;
}
.badge {
    display: inline-block;
    font-size: 0.72rem;
    padding: 2px 6px;
    border-radius: 999px;
    border: 1px solid currentColor;
    white-space: nowrap;
}
.badge.xp {
    color: #2f9e44;
}
.badge.vista {
    color: #868e96;
}
.primary {
    padding: 5px 12px;
    border-radius: 6px;
    border: 1px solid var(--main-color);
    background: transparent;
    color: var(--main-color);
    cursor: pointer;
}
.primary:disabled {
    opacity: 0.45;
    cursor: default;
}
.ghost {
    padding: 4px 10px;
    border-radius: 6px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: inherit;
    cursor: pointer;
}
.ghost:disabled {
    opacity: 0.5;
    cursor: default;
}
.mono {
    font-family: ui-monospace, SFMono-Regular, Consolas, monospace;
}
.muted {
    margin: 8px 0 0;
    font-size: 0.85rem;
    opacity: 0.7;
}
.error {
    margin: 8px 0 0;
    color: #e5484d;
    font-size: 0.85rem;
}
.progress {
    display: flex;
    justify-content: space-between;
    padding: 8px 0 0;
    font-size: 0.85rem;
}
</style>
