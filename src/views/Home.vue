<template>
    <div class="home">
        <header class="hero">
            <h1>{{ $t('home.title') }}</h1>
            <p>{{ $t('home.subtitle') }}</p>
        </header>

        <ServerBrowser />
    </div>
</template>

<script setup lang="ts">
import ServerBrowser from '../components/ServerBrowser.vue';
</script>

<style scoped>
.home {
    display: flex;
    flex-direction: column;
    gap: 12px;
}
.hero h1 {
    margin: 0 0 4px;
    font-size: 1.4rem;
}
.hero p {
    margin: 0;
    opacity: 0.7;
    font-size: 0.9rem;
}
</style>
