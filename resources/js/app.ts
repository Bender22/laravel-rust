import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import { createApp, createSSRApp, h } from 'vue';
import PrimeVue from 'primevue/config';
import { definePreset } from '@primeuix/themes';
import Aura from '@primeuix/themes/aura';
import AppLayout from './layouts/AppLayout.vue';

const AppTheme = definePreset(Aura, {
    components: {
        button: {
            root: { borderRadius: 'var(--app-button-radius)' },
        },
    },
});

void createInertiaApp({
    progress: { color: '#6484b2' },
    resolve: (name) => {
        const pages = import.meta.glob<{ default: import('vue').DefineComponent }>('./pages/**/*.vue', { eager: true });
        const page = pages[`./pages/${name}.vue`]?.default;
        if (
            page &&
            [
                'Home',
                'Tasks/Index',
                'Loto/Index',
                'SalaryPlanner/Index',
                'Money/Index',
                'Admin/Users',
                'Auth/Password',
                'Settings/Index',
            ].includes(name)
        ) {
            page.layout = AppLayout;
        }
        return page;
    },
    setup({ el, App, props, plugin }) {
        const createVueApp = !el || el.hasAttribute('data-server-rendered') ? createSSRApp : createApp;
        const app = createVueApp({ render: () => h(App, props) })
            .use(plugin)
            .use(PrimeVue, {
                theme: { preset: AppTheme, options: { darkModeSelector: '.dark' } },
                locale: {
                    firstDayOfWeek: 1,
                    dayNames: 'domingo lunes martes miércoles jueves viernes sábado'.split(' '),
                    dayNamesShort: 'dom lun mar mié jue vie sáb'.split(' '),
                    dayNamesMin: 'D L M X J V S'.split(' '),
                    monthNames:
                        'Enero Febrero Marzo Abril Mayo Junio Julio Agosto Septiembre Octubre Noviembre Diciembre'.split(
                            ' ',
                        ),
                    monthNamesShort: 'Ene Feb Mar Abr May Jun Jul Ago Sep Oct Nov Dic'.split(' '),
                    chooseDate: 'Elegir fecha',
                    chooseMonth: 'Elegir mes',
                    chooseYear: 'Elegir año',
                    prevMonth: 'Mes anterior',
                    nextMonth: 'Mes siguiente',
                    prevYear: 'Año anterior',
                    nextYear: 'Año siguiente',
                    prevDecade: 'Década anterior',
                    nextDecade: 'Década siguiente',
                },
            });

        if (el) {
            app.mount(el);
        }

        return app;
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
