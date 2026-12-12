import { createApp } from 'vue';
import App from './App.vue';
import { i18n } from './i18n';

createApp(App)
    .use(i18n)
    .component('SvgIcon', () => import('./components/SvgIcon.vue'))
    .mount('#app');
