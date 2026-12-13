<template>
    <Progressbar />
    <Launcher />
</template>

<script setup lang="ts">
import Launcher from './components/Launcher.vue';
import Progressbar from './components/Progressbar.vue';
</script>

<style>
:root {
    --bg-color: #f5f5f5;
    --main-color: #0fc6c2;
    --alpha-main-color: rgba(15, 198, 194, 0.35);
    --color: rgba(0, 0, 0, 0.72);
}
:root.dark {
    --bg-color: #1f1f1f;
    --main-color: #f4d1b4;
    --alpha-main-color: rgba(244, 209, 180, 0.35);
    --color: rgba(255, 255, 255, 0.8);
}
html,
body,
#app {
    height: 100%;
}
body {
    margin: 0;
    background: var(--bg-color);
    color: var(--color);
    font-family: 'HarmonyOS Sans', system-ui, -apple-system, 'Segoe UI', sans-serif;
    font-size: var(--font-size, 13px);
    -webkit-font-smoothing: antialiased;
}
</style>

<style>
button {
    font-family: inherit;
    white-space: nowrap;
}
button:active:not(:disabled) {
    transform: translateY(1px);
}
input,
select {
    font-family: inherit;
}
</style>

