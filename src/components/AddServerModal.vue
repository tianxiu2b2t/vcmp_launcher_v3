<template>
    <div class="overlay" @click.self="emit('close')">
        <div class="dialog">
            <h2>{{ $t('add.title') }}</h2>
            <label class="row">
                <span>{{ $t('add.address') }}</span>
                <input v-model="address" type="text" placeholder="127.0.0.1:8192" @keyup.enter="submit" />
            </label>
            <p v-if="error" class="error">{{ error }}</p>
            <footer>
                <button class="ghost" @click="emit('close')">{{ $t('add.cancel') }}</button>
                <button class="primary" :disabled="saving" @click="submit">
                    {{ $t('add.add') }}
                </button>
            </footer>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { addFavourite, errorMessage } from '../bridge';
import { parseAddress } from '../utils';

const emit = defineEmits<{ (event: 'close'): void; (event: 'added'): void }>();
const { t } = useI18n();
const address = ref('');
const saving = ref(false);
const error = ref('');

async function submit() {
    const parsed = parseAddress(address.value);
    if (!parsed) {
        error.value = t('add.invalid');
        return;
    }
    saving.value = true;
    error.value = '';
    try {
        await addFavourite({ ip: parsed.ip, port: parsed.port });
        emit('added');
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
    background: rgba(0, 0, 0, 0.25);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 30;
}
.dialog {
    width: 380px;
    background: #f0f0f0;
    color: #000;
    border: 1px solid #707070;
    box-shadow: 2px 2px 8px rgba(0, 0, 0, 0.35);
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
}
h2 {
    margin: 0;
    font-size: 13px;
}
.row {
    display: grid;
    grid-template-columns: 70px 1fr;
    gap: 6px;
    align-items: center;
    font-size: 12px;
}
input {
    padding: 3px 5px;
    border: 1px solid #7a7a7a;
    background: #fff;
    font-size: 12px;
}
footer {
    display: flex;
    justify-content: flex-end;
    gap: 4px;
}
.primary {
    min-width: 70px;
}
.error {
    margin: 0;
    color: #b00020;
    font-size: 12px;
}
</style>

<style scoped>
.overlay {
    background: rgba(0, 0, 0, 0.45);
    backdrop-filter: blur(2px);
}
.dialog {
    background: color-mix(in srgb, var(--main-color) 4%, var(--bg-color));
    color: var(--color);
    border: none;
    border-radius: 16px;
    box-shadow: 0 24px 70px rgba(0, 0, 0, 0.4);
    padding: 18px;
}
.dialog-head h2,
h2 {
    font-size: 16px;
    font-weight: 600;
    margin-bottom: 6px;
}
.row input {
    border: 1px solid var(--alpha-main-color);
    border-radius: 8px;
    background: transparent;
    color: var(--color);
    padding: 7px 9px;
    font-size: 13px;
}
.row input:focus {
    outline: none;
    border-color: var(--main-color);
}
.small {
    border: 1px solid var(--alpha-main-color);
    border-radius: 7px;
    background: transparent;
    color: var(--color);
    padding: 5px 10px;
    font-size: 12px;
    cursor: pointer;
}
.primary {
    background: var(--main-color);
    color: #0b2b2a;
    border: none;
    border-radius: 8px;
    padding: 7px 18px;
    font-weight: 600;
    cursor: pointer;
}
.row span {
    opacity: 0.75;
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
footer {
    gap: 8px;
    align-items: center;
}
.ghost {
    min-height: 32px;
    padding: 0 16px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: color-mix(in srgb, var(--main-color) 6%, transparent);
    color: var(--color);
    font-size: 13px;
    cursor: pointer;
}
.ghost:hover {
    background: color-mix(in srgb, var(--main-color) 14%, transparent);
}
.primary {
    min-height: 32px;
    padding: 0 18px;
    border-radius: 8px;
    border: none;
    background: var(--main-color);
    color: #0b2b2a;
    font-weight: 600;
    font-size: 13px;
    cursor: pointer;
}
</style>

