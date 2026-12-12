<template>
    <div class="settings">
        <section class="panel">
            <h2>{{ $t('settings.game') }}</h2>
            <div class="row">
                <InputEdit
                    :placeholder="$t('settings.gameExe')"
                    v-model:model-value="config.game.game_exe"
                />
                <button class="ghost browse" @click="browseGameExe">
                    {{ $t('settings.browse') }}
                </button>
            </div>
            <InputEdit
                :placeholder="$t('settings.username')"
                v-model:model-value="config.game.username"
            />
        </section>

        <section class="panel">
            <h2>{{ $t('settings.network') }}</h2>
            <InputEdit
                :placeholder="$t('settings.masterUrl')"
                v-model:model-value="config.internet.master_url"
            />
            <InputEdit
                :placeholder="$t('settings.updateUrl')"
                v-model:model-value="config.internet.update_url"
            />
            <InputEdit
                :placeholder="$t('settings.updatePassword')"
                v-model:model-value="config.internet.password"
            />
        </section>
    </div>
</template>

<script setup lang="ts">
import InputEdit from '../components/InputEdit.vue';
import { pickGameExe } from '../bridge';
import { config } from '../constants';

async function browseGameExe() {
    const selected = await pickGameExe();
    if (selected) {
        config.value.game.game_exe = selected;
    }
}
</script>

<style scoped>
.settings {
    display: flex;
    flex-direction: column;
    gap: 16px;
}
.panel {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px;
    border: 1px solid var(--alpha-main-color);
    border-radius: 10px;
}
.panel h2 {
    margin: 0;
    font-size: 1rem;
    opacity: 0.8;
}
.row {
    display: flex;
    align-items: center;
    gap: 8px;
}
.row :deep(.inputbox-wrapper) {
    flex: 1 1 auto;
}
.browse {
    white-space: nowrap;
    padding: 8px 12px;
    border-radius: 6px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: inherit;
    cursor: pointer;
}
</style>
