<template>
    <div class="overlay">
        <div class="dialog">
            <header class="dialog-head">
                <h2>{{ $t('settings.title') }}</h2>
            </header>

            <div class="rows">
                <label class="row">
                    <span>{{ $t('settings.username') }}</span>
                    <input v-model="config.game.username" type="text" />
                </label>

                <label class="row">
                    <span>{{ $t('settings.gameExe') }}</span>
                    <span class="with-button">
                        <input v-model="config.game.game_exe" type="text" />
                        <button class="small" @click="browse">{{ $t('settings.browse') }}</button>
                    </span>
                </label>

                <label class="row">
                    <span>{{ $t('settings.masterUrl') }}</span>
                    <input v-model="config.internet.master_url" type="text" />
                </label>

                <label class="row">
                    <span>{{ $t('settings.updateUrl') }}</span>
                    <input v-model="config.internet.update_url" type="text" />
                </label>

                <label class="row">
                    <span>{{ $t('settings.updatePassword') }}</span>
                    <input v-model="config.internet.password" type="password" />
                </label>

                <label class="row">
                    <span>{{ $t('settings.proxy') }}</span>
                    <input
                        v-model="config.internet.proxy"
                        type="text"
                        placeholder="http://127.0.0.1:7890"
                    />
                </label>
            </div>

            <VersionList />

            <footer class="dialog-foot">
                <button class="primary" @click="emit('close')">
                    {{ $t('settings.ok') }}
                </button>
            </footer>
        </div>
    </div>
</template>

<script setup lang="ts">
import VersionList from './VersionList.vue';
import { config } from '../constants';
import { pickGameExe } from '../bridge';

const emit = defineEmits<{ (event: 'close'): void }>();

async function browse() {
    const selected = await pickGameExe();
    if (selected) {
        config.value.game.game_exe = selected;
    }
}
</script>

<style scoped>
.overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.25);
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding: 32px 16px;
    overflow: auto;
    z-index: 30;
}
.dialog {
    width: min(720px, 100%);
    background: #f0f0f0;
    color: #000;
    border: 1px solid #707070;
    box-shadow: 2px 2px 8px rgba(0, 0, 0, 0.35);
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
}
.dialog-head h2 {
    margin: 0 0 4px;
    font-size: 13px;
}
.rows {
    display: flex;
    flex-direction: column;
    gap: 6px;
}
.row {
    display: grid;
    grid-template-columns: 150px 1fr;
    align-items: center;
    gap: 8px;
    font-size: 12px;
}
.row input {
    width: 100%;
    padding: 3px 5px;
    border: 1px solid #7a7a7a;
    background: #fff;
    font-size: 12px;
}
.with-button {
    display: flex;
    gap: 4px;
}
.small {
    padding: 1px 8px;
    font-size: 12px;
}
.dialog-foot {
    display: flex;
    justify-content: flex-end;
}
.primary {
    min-width: 75px;
    padding: 3px 12px;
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

