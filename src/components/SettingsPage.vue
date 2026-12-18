<template>
    <div class="settings-page" ref="scroller" @scroll="onScroll">
        <header class="page-head">
            <h2>{{ $t('settings.title') }}</h2>
            <button class="ghost" @click="emit('close')">
                {{ $t('settings.back') }}
            </button>
        </header>

        <nav class="settings-switchbar">
            <button
                v-for="item in sections"
                :key="item.id"
                :class="{ active: activeSection === item.id }"
                @click="scrollToSection(item.id)"
            >
                {{ $t(item.label) }}
            </button>
        </nav>

        <div class="cards">
            <section id="settings-game" class="card">
                <h3>{{ $t('settings.game') }}</h3>

                <label class="row">
                    <span>{{ $t('settings.username') }}</span>
                    <input v-model="config.game.username" type="text" />
                </label>

                <div class="profiles">
                    <span class="profiles-label">{{ $t('settings.profiles') }}</span>
                    <button
                        v-for="profile in profiles"
                        :key="profile"
                        class="chip"
                        :class="{ active: config.game.username === profile }"
                        @click="config.game.username = profile"
                    >
                        {{ profile }}
                        <span class="chip-x" @click.stop="removeProfile(profile)">&#10005;</span>
                    </button>
                    <input
                        v-model="newProfile"
                        class="profile-input"
                        type="text"
                        :placeholder="$t('settings.addProfile')"
                        @keyup.enter="addProfile"
                    />
                    <button class="small" @click="addProfile">
                        {{ $t('settings.add') }}
                    </button>
                </div>

                <label class="row">
                    <span>{{ $t('settings.gameExe') }}</span>
                    <span class="with-button">
                        <input v-model="config.game.game_exe" type="text" />
                        <button class="small" @click="browse">
                            {{ $t('settings.browse') }}
                        </button>
                    </span>
                </label>
            </section>

            <section id="settings-data-root" class="card">
                <h3>{{ $t('settings.dataRootTitle') }}</h3>
                <p class="vcmp-path mono">
                    {{ dataRoot?.current_root || '...' }}
                </p>
                <div class="vcmp-pathrow">
                    <input
                        v-model="rootInput"
                        class="mono"
                        type="text"
                        :placeholder="dataRoot?.default_root || ''"
                        :disabled="rootLocked"
                    />
                    <button class="small" :disabled="rootLocked" @click="browseRoot">
                        {{ $t('settings.browse') }}
                    </button>
                    <button
                        class="small"
                        :disabled="rootLocked || rootSaving"
                        @click="applyRoot(rootInput)"
                    >
                        {{ $t('settings.dataRootApply') }}
                    </button>
                    <button
                        class="small"
                        :disabled="rootLocked || rootSaving"
                        @click="applyRoot('')"
                    >
                        {{ $t('settings.dataRootReset') }}
                    </button>
                </div>
                <p class="vcmp-hint">{{ $t('settings.dataRootHint') }}</p>
                <p v-if="rootLocked" class="vcmp-hint warn">
                    {{ $t('settings.dataRootLocked') }}
                </p>
                <p v-if="dataRoot?.restart_required" class="vcmp-hint warn">
                    {{ $t('settings.dataRootRestart') }}
                </p>
                <p v-if="rootStatus" class="ok">{{ rootStatus }}</p>
                <p v-if="rootError" class="error">{{ rootError }}</p>
                <p class="vcmp-hint mono">
                    {{ $t('settings.dataRootPointer', { path: dataRoot?.pointer_file || '' }) }}
                </p>
                <div class="vcmp-pathrow migration-row">
                    <input
                        v-model="migrateSource"
                        class="mono"
                        type="text"
                        :placeholder="dataRoot?.legacy_appdata_dir || ''"
                    />
                    <button class="small" @click="browseMigrationSource">
                        {{ $t('settings.browse') }}
                    </button>
                    <button
                        class="small"
                        :disabled="migrating"
                        @click="migrateLegacy(migrateSource)"
                    >
                        {{ $t('settings.dataRootMigrate') }}
                    </button>
                </div>
                <p class="vcmp-hint">{{ $t('settings.dataRootMigrateHint') }}</p>
                <p v-if="migrateStatus" class="ok">{{ migrateStatus }}</p>
                <p v-if="migrateError" class="error">{{ migrateError }}</p>
            </section>

            <section id="settings-appearance" class="card">
                <h3>{{ $t('settings.appearance') }}</h3>

                <label class="row">
                    <span>{{ $t('settings.theme') }}</span>
                    <select v-model="config.ui.theme">
                        <option value="system">{{ $t('settings.themeSystem') }}</option>
                        <option value="light">{{ $t('settings.themeLight') }}</option>
                        <option value="dark">{{ $t('settings.themeDark') }}</option>
                    </select>
                </label>

                <div class="row">
                    <span>{{ $t('settings.accent') }}</span>
                    <div class="accent-row">
                        <button
                            v-for="color in presets"
                            :key="color"
                            class="swatch"
                            :class="{ active: config.ui.accent === color }"
                            :style="{ background: color }"
                            :title="color"
                            @click="config.ui.accent = color"
                        ></button>
                        <input v-model="config.ui.accent" type="color" />
                        <button class="small" @click="config.ui.accent = ''">
                            {{ $t('settings.reset') }}
                        </button>
                    </div>
                </div>

                <label class="row">
                    <span>{{ $t('settings.fontSize') }}</span>
                    <input
                        v-model.number="config.ui.font_size"
                        type="range"
                        min="11"
                        max="18"
                        step="1"
                    />
                </label>

                <label class="row">
                    <span>{{ $t('settings.customCss') }}</span>
                    <textarea
                        v-model="config.ui.custom_css"
                        rows="4"
                        :placeholder="$t('settings.customCssHint')"
                    ></textarea>
                </label>
            </section>

            <section id="settings-vcmp" class="card">
                <h3>{{ $t('settings.vcmpTitle') }}</h3>
                <p class="vcmp-path mono">
                    {{ vcmpPath || $t('settings.vcmpNoPath') }}
                </p>
                <textarea
                    v-model="vcmpText"
                    class="vcmp-editor mono"
                    rows="10"
                    spellcheck="false"
                    :placeholder="$t('settings.vcmpMissing')"
                ></textarea>
                <div class="vcmp-actions">
                    <button class="small" :disabled="vcmpSaving" @click="loadVcmp">
                        {{ $t('settings.vcmpReload') }}
                    </button>
                    <button
                        class="primary"
                        :disabled="vcmpSaving"
                        @click="saveVcmp"
                    >
                        {{ $t('settings.vcmpSave') }}
                    </button>
                    <span v-if="vcmpStatus" class="ok">{{ vcmpStatus }}</span>
                    <span v-if="vcmpError" class="error">{{ vcmpError }}</span>
                </div>
                <p v-if="!vcmpExists" class="vcmp-hint warn">
                    {{ $t('settings.vcmpMissing') }}
                </p>
                <p v-else class="vcmp-hint">{{ $t('settings.vcmpHint') }}</p>
            </section>

            <section id="settings-network" class="card">
                <h3>{{ $t('settings.network') }}</h3>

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
            </section>
        </div>

        <div id="settings-versions" class="settings-versions">
            <VersionList />
        </div>
    </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import VersionList from './VersionList.vue';
import { config } from '../constants';
import {
    errorMessage,
    getDataRoot,
    migrateData,
    pickDataRoot,
    pickGameExe,
    pickMigrationSource,
    readVcmpConfig,
    saveVcmpConfig,
    setDataRoot,
} from '../bridge';
import type { DataRootInfo } from '../bridge';

const emit = defineEmits<{ (event: 'close'): void }>();
const { t } = useI18n();
const newProfile = ref('');
const presets = ['#0fc6c2', '#4f7cff', '#b45cff', '#ff9f43', '#ff5c8a', '#37c978'];
const vcmpPath = ref('');
const vcmpText = ref('');
const vcmpExists = ref(true);
const vcmpSaving = ref(false);
const vcmpStatus = ref('');
const vcmpError = ref('');
const dataRoot = ref<DataRootInfo | null>(null);
const rootInput = ref('');
const rootSaving = ref(false);
const rootStatus = ref('');
const rootError = ref('');
const migrating = ref(false);
const migrateStatus = ref('');
const migrateError = ref('');
const migrateSource = ref('');
const scroller = ref<HTMLElement | null>(null);
const sections = [
    { id: 'settings-game', label: 'settings.game' },
    { id: 'settings-data-root', label: 'settings.dataRootTitle' },
    { id: 'settings-appearance', label: 'settings.appearance' },
    { id: 'settings-vcmp', label: 'settings.vcmpTitle' },
    { id: 'settings-network', label: 'settings.network' },
    { id: 'settings-versions', label: 'versions.listTitle' },
];
const activeSection = ref(sections[0].id);

let suppressScrollSpy = false;
let scrollSpyTimer: number | undefined;

function scrollToSection(id: string) {
    activeSection.value = id;
    suppressScrollSpy = true;
    window.clearTimeout(scrollSpyTimer);
    document
        .getElementById(id)
        ?.scrollIntoView({ behavior: 'smooth', block: 'start' });
    // 如果目标本来就在可视区域、没有触发任何滚动事件，也要恢复 scroll spy。
    scrollSpyTimer = window.setTimeout(() => {
        suppressScrollSpy = false;
    }, 800);
}

function onScroll() {
    if (suppressScrollSpy) {
        // 平滑滚动过程中保持点击目标的高亮，避免高亮从“游戏”一路跳过去。
        window.clearTimeout(scrollSpyTimer);
        scrollSpyTimer = window.setTimeout(() => {
            suppressScrollSpy = false;
        }, 150);
        return;
    }
    const container = scroller.value;
    if (!container) return;
    if (
        container.scrollTop + container.clientHeight >=
        container.scrollHeight - 2
    ) {
        activeSection.value = sections[sections.length - 1].id;
        return;
    }
    const threshold = container.getBoundingClientRect().top + 90;
    let current = sections[0].id;
    for (const section of sections) {
        const element = document.getElementById(section.id);
        if (element && element.getBoundingClientRect().top <= threshold) {
            current = section.id;
        }
    }
    activeSection.value = current;
}
const rootLocked = computed(
    () => dataRoot.value?.source === 'arg' || dataRoot.value?.source === 'env',
);

function editableRoot(info: DataRootInfo): string {
    return info.configured_root === info.default_root ? '' : info.configured_root;
}

async function loadDataRoot() {
    rootError.value = '';
    try {
        dataRoot.value = await getDataRoot();
        rootInput.value = editableRoot(dataRoot.value);
    } catch (reason) {
        rootError.value = errorMessage(reason);
    }
}

async function browseRoot() {
    const selected = await pickDataRoot();
    if (selected) {
        rootInput.value = selected;
    }
}

async function applyRoot(value: string) {
    rootSaving.value = true;
    rootError.value = '';
    rootStatus.value = '';
    try {
        dataRoot.value = await setDataRoot(value);
        rootInput.value = editableRoot(dataRoot.value);
        rootStatus.value = dataRoot.value.restart_required
            ? t('settings.dataRootSaved')
            : t('settings.dataRootUnchanged');
    } catch (reason) {
        rootError.value = errorMessage(reason);
    } finally {
        rootSaving.value = false;
    }
}

async function migrateLegacy(source: string) {
    migrating.value = true;
    migrateError.value = '';
    migrateStatus.value = '';
    try {
        const report = await migrateData(source.trim() || null);
        if (!report.source) {
            migrateStatus.value = t('settings.dataRootMigrateNone');
        } else {
            migrateStatus.value = t('settings.dataRootMigrateDone', {
                files: report.copied_files,
                dirs: report.copied_dirs,
                skipped: report.skipped,
            });
            if (report.errors.length) {
                migrateError.value = report.errors.join('\n');
            }
            await loadVcmp();
        }
    } catch (reason) {
        migrateError.value = errorMessage(reason);
    } finally {
        migrating.value = false;
    }
}

async function browseMigrationSource() {
    const selected = await pickMigrationSource();
    if (selected) {
        migrateSource.value = selected;
    }
}

async function loadVcmp() {
    vcmpError.value = '';
    vcmpStatus.value = '';
    try {
        const file = await readVcmpConfig();
        vcmpPath.value = file.path;
        vcmpText.value = file.content;
        vcmpExists.value = file.exists;
    } catch (reason) {
        vcmpError.value = errorMessage(reason);
    }
}

async function saveVcmp() {
    vcmpSaving.value = true;
    vcmpError.value = '';
    vcmpStatus.value = '';
    try {
        const file = await saveVcmpConfig(vcmpText.value);
        vcmpPath.value = file.path;
        vcmpExists.value = true;
        vcmpStatus.value = t('settings.vcmpSaved');
    } catch (reason) {
        vcmpError.value = errorMessage(reason);
    } finally {
        vcmpSaving.value = false;
    }
}

if (!config.value.ui) {
    config.value.ui = {};
}

const profiles = computed(() => config.value.game.profiles ?? []);

onMounted(() => {
    loadVcmp();
    loadDataRoot();
    if (!config.value.game.profiles) {
        config.value.game.profiles = config.value.game.username
            ? [config.value.game.username]
            : [];
    }
});

function addProfile() {
    const name = newProfile.value.trim();
    if (!name) return;
    if (!config.value.game.profiles) config.value.game.profiles = [];
    if (!config.value.game.profiles.includes(name)) {
        config.value.game.profiles.push(name);
    }
    config.value.game.username = name;
    newProfile.value = '';
}

function removeProfile(name: string) {
    if (!config.value.game.profiles) return;
    config.value.game.profiles = config.value.game.profiles.filter(
        (profile) => profile !== name,
    );
    if (config.value.game.username === name) {
        config.value.game.username = config.value.game.profiles[0] ?? '';
    }
}

async function browse() {
    const selected = await pickGameExe();
    if (selected) {
        config.value.game.game_exe = selected;
    }
}
</script>

<style scoped>
.settings-page {
    flex: 1 1 auto;
    min-height: 0;
    overflow: auto;
    padding: 0 16px 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
}
.page-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 2px 2px 0;
}
.page-head h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
}
.cards {
    display: flex;
    flex-direction: column;
    gap: 12px;
}
.card {
    border-radius: 14px;
    background: color-mix(in srgb, var(--main-color) 4%, var(--bg-color));
    box-shadow: 0 6px 24px rgba(0, 0, 0, 0.06);
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
}
.card h3 {
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    opacity: 0.8;
}
.row {
    display: grid;
    grid-template-columns: 150px 1fr;
    align-items: center;
    gap: 10px;
    font-size: 13px;
}
.row > span {
    opacity: 0.7;
}
.row input {
    width: 100%;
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
.with-button {
    display: flex;
    gap: 6px;
}
.profiles {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    padding-left: 160px;
}
.profiles-label {
    font-size: 12px;
    opacity: 0.6;
    margin-right: 2px;
}
.chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    border-radius: 999px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    font-size: 12px;
    cursor: pointer;
}
.chip.active {
    background: var(--main-color);
    border-color: var(--main-color);
    color: #0b2b2a;
    font-weight: 600;
}
.chip-x {
    opacity: 0.6;
    font-size: 10px;
}
.chip-x:hover {
    opacity: 1;
}
.profile-input {
    width: 130px;
    padding: 5px 9px;
    border-radius: 8px;
    border: 1px dashed var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    outline: none;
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
    padding: 5px 10px;
    border-radius: 7px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    font-size: 12px;
    cursor: pointer;
}
</style>

<style scoped>
.row select,
.row textarea {
    width: 100%;
    padding: 7px 9px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    font-family: inherit;
    font-size: 13px;
    outline: none;
}
.row select:focus,
.row textarea:focus {
    border-color: var(--main-color);
}
.row textarea {
    resize: vertical;
}
.accent-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
}
.swatch {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: 2px solid transparent;
    cursor: pointer;
    padding: 0;
}
.swatch.active {
    border-color: var(--color);
    box-shadow: 0 0 0 2px var(--bg-color);
}
.accent-row input[type='color'] {
    width: 32px;
    height: 26px;
    padding: 0;
    border: 1px solid var(--alpha-main-color);
    border-radius: 6px;
    background: transparent;
    cursor: pointer;
}
.row input[type='range'] {
    accent-color: var(--main-color);
}
</style>


<style scoped>
.vcmp-path {
    margin: 0;
    font-size: 11px;
    opacity: 0.55;
    word-break: break-all;
}
.vcmp-editor {
    width: 100%;
    min-height: 160px;
    padding: 10px;
    border-radius: 10px;
    border: 1px solid var(--alpha-main-color);
    background: color-mix(in srgb, var(--main-color) 3%, var(--bg-color));
    color: var(--color);
    font-size: 12px;
    line-height: 1.5;
    resize: vertical;
    outline: none;
}
.vcmp-editor:focus {
    border-color: var(--main-color);
}
.vcmp-actions {
    display: flex;
    align-items: center;
    gap: 8px;
}
.vcmp-hint {
    margin: 0;
    font-size: 11px;
    opacity: 0.5;
}
.primary {
    min-height: 30px;
    padding: 0 16px;
    border-radius: 8px;
    border: none;
    background: var(--main-color);
    color: #0b2b2a;
    font-weight: 600;
    font-size: 12px;
    cursor: pointer;
}
.primary:disabled {
    opacity: 0.5;
    cursor: default;
}
.mono {
    font-family: Consolas, ui-monospace, monospace;
}
.ok {
    color: #2f9e44;
    font-size: 12px;
}
.error {
    color: #e5484d;
    font-size: 12px;
}
</style>

<style scoped>
.warn {
    color: #c47f00;
    opacity: 0.9;
}
</style>

<style scoped>
.vcmp-pathrow {
    display: flex;
    align-items: center;
    gap: 8px;
}
.vcmp-pathrow input {
    flex: 1 1 auto;
    padding: 7px 9px;
    border-radius: 8px;
    border: 1px solid var(--alpha-main-color);
    background: transparent;
    color: var(--color);
    font-size: 12px;
    outline: none;
}
.vcmp-pathrow input:focus {
    border-color: var(--main-color);
}
</style>

<style scoped>
.settings-switchbar {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
    width: fit-content;
    max-width: 100%;
    padding: 3px;
    margin-bottom: 12px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--main-color) 12%, var(--bg-color));
    position: sticky;
    top: 0;
    z-index: 5;
}
.settings-switchbar button {
    border: none;
    border-radius: 999px;
    background: transparent;
    color: var(--color);
    padding: 6px 14px;
    font-size: 13px;
    cursor: pointer;
    white-space: nowrap;
    transition: background 0.15s ease, color 0.15s ease;
}
.settings-switchbar button.active {
    background: var(--main-color);
    color: #0b2b2a;
}
.settings-page .card,
.settings-versions {
    scroll-margin-top: 64px;
}
.settings-versions {
    margin-top: 12px;
}
</style>