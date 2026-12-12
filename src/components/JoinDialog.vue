<template>
    <div class="overlay" @click.self="emit('close')">
        <div class="dialog">
            <header class="dialog-head">
                <h3>{{ server.servername || server.server.ip }}</h3>
                <span class="mono">
                    {{ server.server.ip }}:{{ server.server.port }}
                </span>
            </header>
            <p class="meta">
                {{ server.version }} · {{ server.gamemode }} ·
                {{ server.players }}/{{ server.maxplayers }}
            </p>

            <label class="field">
                <span>{{ $t('join.password') }}</span>
                <input v-model="password" type="password" autocomplete="off" />
            </label>

            <p v-if="!version" class="error">{{ $t('join.noVersion') }}</p>
            <p v-if="error" class="error">{{ error }}</p>
            <p v-if="message" class="ok">{{ message }}</p>

            <footer class="dialog-foot">
                <button class="ghost" @click="emit('close')">
                    {{ $t('join.cancel') }}
                </button>
                <button
                    class="primary"
                    :disabled="launching || !version"
                    @click="launchGame"
                >
                    {{ $t('join.launch') }}
                </button>
            </footer>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { errorMessage, launch } from '../bridge';
import type { ServerInfo } from '../types';

const props = defineProps<{ server: ServerInfo; version: string }>();
const emit = defineEmits<{ (event: 'close'): void }>();
const { t } = useI18n();

const password = ref('');
const launching = ref(false);
const error = ref('');
const message = ref('');

async function launchGame() {
    launching.value = true;
    error.value = '';
    message.value = '';
    try {
        const pid = await launch(
            props.server.server,
            props.version,
            password.value || undefined,
        );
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
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 20;
    padding: 16px;
}
.dialog {
    width: min(420px, 100%);
    background: var(--bg-color);
    color: var(--color);
    border-radius: 10px;
    padding: 20px;
    box-shadow: 0 12px 40px rgba(0, 0, 0, 0.35);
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
    font-size: 1.1rem;
}
.meta {
    margin: 0;
    opacity: 0.7;
    font-size: 0.85rem;
}
.field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 0.85rem;
}
.field input {
    padding: 8px 10px;
    border-radius: 6px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: inherit;
    outline: none;
}
.field input:focus {
    border-color: var(--main-color);
}
.dialog-foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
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
