<template>
    <div class="about-page">
        <header class="page-head">
            <h2>{{ $t('about.title') }}</h2>
            <button class="ghost" @click="emit('close')">
                {{ $t('settings.back') }}
            </button>
        </header>

        <section class="hero">
            <div class="logo">VC</div>
            <div class="hero-text">
                <h1>Vice City Multiplayer Launcher</h1>
                <p class="version">
                    v{{ version }}
                    <template v-if="buildDate"> · {{ buildDate }}</template>
                    <template v-if="gitCommit"> · {{ gitCommit }}</template>
                </p>
                <p class="version-sub">Rust + Tauri 2 + Vue 3</p>
            </div>
        </section>

        <p class="desc">{{ $t('about.description') }}</p>

        <div class="cards">
            <section class="card">
                <h3>{{ $t('about.featuresTitle') }}</h3>
                <ul>
                    <li v-for="n in 5" :key="n">{{ $t('about.f' + n) }}</li>
                </ul>
            </section>

            <section class="card">
                <h3>{{ $t('about.links') }}</h3>
                <div class="links">
                    <button class="small" @click="open('https://github.com/tianxiu2b2t/vcmp_launcher_v3')">
                        GitHub
                    </button>
                    <button class="small" @click="open('https://vc-mp.org')">
                        VC:MP
                    </button>
                    <button class="small" @click="open('https://github.com/tianxiu2b2t/vcmp_launcher_v3/issues')">
                        {{ $t('about.issues') }}
                    </button>
                </div>
            </section>
        </div>

        <p class="credits">{{ $t('about.credits') }}</p>
    </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { getVersion } from '@tauri-apps/api/app';
import { openUrl } from '@tauri-apps/plugin-opener';
import { getBuildInfo } from '../bridge';
import { isMock } from '../env';

const emit = defineEmits<{ (event: 'close'): void }>();
const version = ref('0.1.0');
const buildDate = ref('');
const gitCommit = ref('');

onMounted(async () => {
    try {
        const info = await getBuildInfo();
        version.value = info.version || version.value;
        buildDate.value = info.build_date;
        gitCommit.value = info.git_commit;
    } catch {
        try {
            version.value = await getVersion();
        } catch {
            // 保留兜底版本号
        }
    }
});

async function open(url: string) {
    if (isMock) {
        window.open(url, '_blank');
        return;
    }
    await openUrl(url);
}
</script>

<style scoped>
.about-page {
    flex: 1 1 auto;
    min-height: 0;
    overflow: auto;
    padding: 0 16px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
}
.page-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
}
.page-head h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
}
.hero {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 18px 20px;
    border-radius: 16px;
    background: linear-gradient(
        135deg,
        color-mix(in srgb, var(--main-color) 22%, var(--bg-color)),
        color-mix(in srgb, var(--main-color) 6%, var(--bg-color))
    );
    box-shadow: 0 8px 30px rgba(0, 0, 0, 0.07);
}
.logo {
    width: 56px;
    height: 56px;
    border-radius: 14px;
    background: var(--main-color);
    color: #0b2b2a;
    font-weight: 700;
    font-size: 20px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex: 0 0 auto;
}
.hero-text h1 {
    margin: 0;
    font-size: 19px;
    font-weight: 700;
}
.version {
    margin: 4px 0 0;
    font-size: 12px;
    opacity: 0.65;
}
.version-sub {
    margin: 2px 0 0;
    font-size: 11px;
    opacity: 0.45;
}
.desc {
    margin: 0;
    font-size: 13px;
    line-height: 1.6;
    opacity: 0.8;
}
.cards {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
}
.card {
    border-radius: 14px;
    background: color-mix(in srgb, var(--main-color) 4%, var(--bg-color));
    box-shadow: 0 6px 24px rgba(0, 0, 0, 0.06);
    padding: 14px 16px;
}
.card h3 {
    margin: 0 0 8px;
    font-size: 13px;
    font-weight: 600;
    opacity: 0.8;
}
.card ul {
    margin: 0;
    padding-left: 18px;
    font-size: 12px;
    line-height: 1.8;
    opacity: 0.85;
}
.links {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
}
.ghost {
    padding: 6px 14px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    cursor: pointer;
}
.small {
    padding: 6px 12px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    font-size: 12px;
    cursor: pointer;
}
.small:hover {
    background: color-mix(in srgb, var(--main-color) 12%, transparent);
}
.credits {
    margin: 0;
    font-size: 11px;
    opacity: 0.5;
}
</style>
