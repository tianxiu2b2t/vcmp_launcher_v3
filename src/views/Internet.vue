<template>
    <div class="internet">
        <p class="client">
            {{ $t('internet.client') }}:
            <span class="mono">
                {{ selectedVersion || $t('internet.noClient') }}
            </span>
        </p>

        <div class="toolbar">
            <span v-if="internetServers.length" class="count">
                {{ internetServers.length }}
            </span>
            <button
                class="refresh"
                :disabled="internetServersLoading"
                @click="refreshInternetServers"
            >
                {{ $t('internet.refresh') }}
            </button>
        </div>

        <p v-if="internetServersLoading && !internetServers.length" class="state">
            {{ $t('internet.loading') }}
        </p>

        <p v-else-if="internetServersError && !internetServers.length" class="state error">
            {{ $t('internet.error') }}：{{ internetServersError }}
            <br />
            <small>{{ $t('internet.hint') }}</small>
        </p>

        <p v-else-if="!internetServers.length" class="state">
            {{ $t('list.empty') }}
        </p>

        <ServerList v-else :data="internetServers" @join="onJoin" />

        <JoinDialog
            v-if="joinTarget"
            :server="joinTarget"
            :version="selectedVersion"
            @close="joinTarget = null"
        />
    </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import {
    internetServers,
    internetServersError,
    internetServersLoading,
    refreshInternetServers,
    selectedVersion,
} from '../constants';
import type { ServerInfo } from '../types';
import JoinDialog from '../components/JoinDialog.vue';
import ServerList from '../components/ServerList.vue';

const joinTarget = ref<ServerInfo | null>(null);

function onJoin(server: ServerInfo) {
    joinTarget.value = server;
}

onMounted(refreshInternetServers);
</script>

<style scoped>
.client {
    margin: 0 0 8px;
    font-size: 0.85rem;
    opacity: 0.75;
}
.toolbar {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    margin-bottom: 8px;
}
.count {
    opacity: 0.6;
}
.refresh {
    padding: 4px 12px;
    border-radius: 4px;
    border: 1px solid var(--main-color);
    background-color: transparent;
    color: var(--main-color);
    cursor: pointer;
}
.refresh:disabled {
    opacity: 0.5;
    cursor: default;
}
.state {
    color: var(--color);
}
.state.error {
    color: #e5484d;
}
.mono {
    font-family: ui-monospace, SFMono-Regular, Consolas, monospace;
}
</style>
