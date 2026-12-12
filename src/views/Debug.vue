<template>
    <InputEdit v-model:model-value="ip" placeholder="Server IP"></InputEdit>
    <InputEdit v-model:model-value="port" placeholder="Server Port"></InputEdit>
    <InputEdit v-model:model-value="version" placeholder="Version"></InputEdit>
    <InputEdit v-model:model-value="password" placeholder="Password (optional)"></InputEdit>
    <button @click="launchGame">Launch Game</button>
    <InputEdit v-model:model-value="download_version" placeholder="Version to download"></InputEdit>
    {{ result }}
    <div v-for="(item, index) in progressbars" :key="index">
        {{ JSON.stringify(item) }}
    </div>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue';
import InputEdit from '../components/InputEdit.vue';
import { debounce } from 'vue-debounce';
import { downloadVersion, getRandomObjectId } from '../bridge';
import { listen } from '@tauri-apps/api/event';
import { launch } from '../bridge';

const download_version = ref('');
const result = ref('');
const progressbars = ref<object[]>([]);

watch(
    download_version,
    debounce(async () => {
        if (!download_version.value) return;
        const id = await getRandomObjectId();
        const unlisten = await listen(id, (event) => {
            progressbars.value.push(event.payload as object);
            console.log(event.payload);
        });
        try {
            const installed = await downloadVersion(download_version.value, id);
            result.value = JSON.stringify(installed);
        } catch (error) {
            result.value = String(error);
        } finally {
            unlisten();
        }
    }, 1000),
);

const ip = ref('');
const port = ref('');
const version = ref('');
const password = ref('');

async function launchGame() {
    const pid = await launch(
        {
            ip: ip.value,
            port: +port.value,
            official: false,
        },
        version.value,
        password.value || undefined,
    );
    console.log('Launched game with PID:', pid);
}
</script>
