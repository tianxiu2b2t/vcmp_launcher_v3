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
                <button @click="emit('close')">{{ $t('add.cancel') }}</button>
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

const emit = defineEmits<{ (event: 'close'): void; (event: 'added'): void }>();
const { t } = useI18n();
const address = ref('');
const saving = ref(false);
const error = ref('');

async function submit() {
    const match = address.value.trim().match(/^([^:]+):(\d+)$/);
    if (!match) {
        error.value = t('add.invalid');
        return;
    }
    saving.value = true;
    error.value = '';
    try {
        await addFavourite({ ip: match[1], port: Number(match[2]) });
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
