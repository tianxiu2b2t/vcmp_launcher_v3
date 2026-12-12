<template>
    <table class="server-table">
        <thead>
            <tr>
                <th></th>
                <th>{{ $t('list.servername') }}</th>
                <th>{{ $t('list.ping') }}</th>
                <th>{{ $t('list.players') }}</th>
                <th>{{ $t('list.version') }}</th>
                <th>{{ $t('list.gamemode') }}</th>
                <th></th>
            </tr>
        </thead>
        <tbody>
            <tr v-for="server in props.data" :key="hashServer(server.server)">
                <td class="lock" :title="$t('list.password')">
                    {{ server.password ? '🔒' : '' }}
                </td>
                <td>{{ server.servername || '—' }}</td>
                <td>{{ Math.round(toMillis(server.elapsed)) }} ms</td>
                <td>{{ server.players }}/{{ server.maxplayers }}</td>
                <td class="mono">{{ server.version }}</td>
                <td>{{ server.gamemode }}</td>
                <td class="actions">
                    <button class="primary" @click="emit('join', server)">
                        {{ $t('servers.join') }}
                    </button>
                </td>
            </tr>
        </tbody>
    </table>
</template>

<script setup lang="ts">
import type { ServerInfo } from '../types';
import { hashServer, toMillis } from '../utils';

const props = withDefaults(defineProps<{ data?: ServerInfo[] }>(), {
    data: () => [],
});
const emit = defineEmits<{ (event: 'join', server: ServerInfo): void }>();
</script>

<style scoped>
.server-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.9rem;
}
.server-table th,
.server-table td {
    text-align: left;
    padding: 8px 6px;
    border-bottom: 1px solid var(--alpha-main-color);
}
.server-table tbody tr:hover {
    background: color-mix(in srgb, var(--main-color) 8%, transparent);
}
.lock {
    width: 1.5em;
    text-align: center;
}
.mono {
    font-family: ui-monospace, SFMono-Regular, Consolas, monospace;
}
.actions {
    text-align: right;
}
.primary {
    padding: 4px 12px;
    border-radius: 6px;
    border: 1px solid var(--main-color);
    background: transparent;
    color: var(--main-color);
    cursor: pointer;
}
.primary:hover {
    background: color-mix(in srgb, var(--main-color) 15%, transparent);
}
</style>

