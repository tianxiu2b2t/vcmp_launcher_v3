<template>
    <div class="overlay" @click.self="emit('close')">
        <div class="dialog">
            <h2>{{ $t('edit.title') }}</h2>
            <label class="row">
                <span>{{ $t('add.address') }}</span>
                <input
                    v-model="address"
                    type="text"
                    placeholder="127.0.0.1:8192"
                    @keyup.enter="submit"
                />
            </label>
            <p v-if="error" class="error">{{ error }}</p>
            <footer>
                <button class="ghost" @click="emit('close')">
                    {{ $t('add.cancel') }}
                </button>
                <button class="primary" :disabled="saving" @click="submit">
                    {{ $t('edit.save') }}
                </button>
            </footer>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { addFavourite, errorMessage, removeFavourite } from '../bridge';
import type { ServerInfo } from '../types';

const props = defineProps<{ server: ServerInfo }>();
const emit = defineEmits<{
    (event: 'close'): void;
    (event: 'saved'): void;
}>();
const { t } = useI18n();

const address = ref(props.server.server.ip + ':' + props.server.server.port);
const saving = ref(false);
const error = ref('');

async function submit() {
    const match = address.value.trim().match(/^([^:]+):(d+)$/);
    if (!match) {
        error.value = t('add.invalid');
        return;
    }
    const port = Number(match[2]);
    if (!port || port > 65535) {
        error.value = t('add.invalid');
        return;
    }
    saving.value = true;
    error.value = '';
    try {
        await removeFavourite(props.server.server);
        await addFavourite({ ip: match[1].trim(), port });
        emit('saved');
        emit('close');
    } catch (reason) {
        error.value = errorMessage(reason);
    } finally {
        saving.value = false;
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
    z-index: 30;
    padding: 16px;
}
.dialog {
    width: min(400px, 100%);
    background: color-mix(in srgb, var(--main-color) 4%, var(--bg-color));
    color: var(--color);
    border-radius: 16px;
    padding: 18px;
    box-shadow: 0 24px 70px rgba(0, 0, 0, 0.4);
    display: flex;
    flex-direction: column;
    gap: 12px;
}
h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
}
.row {
    display: grid;
    grid-template-columns: 70px 1fr;
    align-items: center;
    gap: 8px;
    font-size: 13px;
}
.row input {
    padding: 7px 9px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    outline: none;
}
.row input:focus {
    border-color: var(--main-color);
}
footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
}
.ghost {
    min-height: 32px;
    padding: 0 16px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    cursor: pointer;
}
.primary {
    min-height: 32px;
    padding: 0 18px;
    border-radius: 8px;
    border: none;
    background: var(--main-color);
    color: #0b2b2a;
    font-weight: 600;
    cursor: pointer;
}
.primary:disabled {
    opacity: 0.5;
    cursor: default;
}
.error {
    margin: 0;
    color: #e5484d;
    font-size: 12px;
}
</style>
