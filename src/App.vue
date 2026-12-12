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
    --main-color: #0a64c8;
    --alpha-main-color: rgba(10, 100, 200, 0.35);
}
html,
body,
#app {
    height: 100%;
}
body {
    margin: 0;
    background: #f0f0f0;
    font-family: Tahoma, 'Segoe UI', sans-serif;
    font-size: 12px;
}
</style>
