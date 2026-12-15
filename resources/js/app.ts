import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import { createApp, h } from 'vue';
import PrimeVue from 'primevue/config';
import Aura from '@primeuix/themes/aura';
import AppLayout from './layouts/AppLayout.vue';

void createInertiaApp({
    progress: { color: '#6484b2' },
    resolve: (name) => {
        const pages = import.meta.glob<{ default: import('vue').DefineComponent }>('./pages/**/*.vue', { eager: true });
        const page = pages[`./pages/${name}.vue`]?.default;
        if (page && ['Home', 'Tasks/Index', 'Loto/Index', 'Admin/Users', 'Auth/Password'].includes(name)) {
            page.layout = AppLayout;
        }
        return page;
    },
    setup({ el, App, props, plugin }) {
        createApp({ render: () => h(App, props) })
            .use(plugin)
            .use(PrimeVue, { theme: { preset: Aura, options: { darkModeSelector: '.dark' } } })
            .mount(el);
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
