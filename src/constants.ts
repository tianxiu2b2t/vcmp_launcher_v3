import { computed, ref, toRef, watch } from 'vue';
import {
    errorMessage,
    fetchInternetServers,
    getConfig,
    listVersions,
    pingServer,
    setConfig,
} from './bridge';
import { ServerInfo, VersionStatus } from './types';
import { hashServer } from './utils';

export const systemDarkMode = computed(() => {
    return window.matchMedia('(prefers-color-scheme: dark)').matches;
});

export const progressbar = ref(0);
/** 头顶进度条旁边的说明文字（下载/解包） */
export const downloadLabel = ref('');

export const config = toRef(await getConfig());
watch(
    config,
    async (newConfig) => {
        console.log('config', newConfig);
        setConfig(newConfig);
    },
    { deep: true },
);

(() => {
    if (systemDarkMode.value) {
        document.documentElement.classList.add('dark');
    }
})();

export const internetServers = ref<ServerInfo[]>([]);
/** 本次要 ping 的服务器总数（用于进度显示） */
export const internetServersTotal = ref(0);
/** 服务器列表加载中（拉列表 + 逐个 ping） */
export const internetServersLoading = ref(false);
/** 拉取服务器列表失败时的错误信息（网络不可用、镜像站异常等），为空表示没出错 */
export const internetServersError = ref('');

export async function refreshInternetServers() {
    if (internetServersLoading.value) return;
    internetServersLoading.value = true;
    internetServersError.value = '';
    internetServers.value = [];
    internetServersTotal.value = 0;
    try {
        const servers = await fetchInternetServers();
        internetServersTotal.value = servers.length;
        // 逐个 ping，谁先回来谁先显示；顺序就是“出现顺序”（原版行为）。
        await Promise.all(
            servers.map(async (server) => {
                try {
                    const info = await pingServer(server);
                    internetServers.value.push(info);
                } catch (error) {
                    console.warn(
                        '[internet] ping ' + hashServer(server) + ' failed:',
                        errorMessage(error),
                    );
                }
            }),
        );
    } catch (error) {
        internetServersError.value = errorMessage(error);
        console.error('[internet] fetch servers failed:', error);
    } finally {
        internetServersLoading.value = false;
    }
}

/** 内置版本表 + 本机安装状态 */
export const versions = ref<VersionStatus[]>([]);
export const versionsLoading = ref(false);
export const versionsError = ref('');

export async function refreshVersions() {
    if (versionsLoading.value) return;
    versionsLoading.value = true;
    versionsError.value = '';
    try {
        versions.value = await listVersions();
    } catch (error) {
        versionsError.value = errorMessage(error);
    } finally {
        versionsLoading.value = false;
    }
}

