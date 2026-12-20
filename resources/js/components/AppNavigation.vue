<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import Button from 'primevue/button';

type Section = 'home' | 'tasks' | 'loto' | 'salary' | 'money' | 'users' | 'settings' | 'account';
type ColorTheme = 'midnight' | 'ocean' | 'forest' | 'amethyst' | 'amber' | 'burgundy';
interface Permissions {
    can_home: boolean;
    can_tasks: boolean;
    can_loto: boolean;
    can_add_loto: boolean;
    can_delete_loto: boolean;
    can_salary: boolean;
    can_money: boolean;
    can_manage_accounts: boolean;
    can_manage_settings: boolean;
}
const props = defineProps<{
    current: Section;
    permissions: Permissions;
    user: { username: string; name: string; is_admin: boolean; role: string; must_change_password: boolean };
}>();

const colorThemes: { id: ColorTheme; name: string; description: string; accent: string }[] = [
    { id: 'midnight', name: 'Medianoche', description: 'Azul profundo y discreto', accent: '#7896c1' },
    { id: 'ocean', name: 'Océano', description: 'Azul petróleo y turquesa', accent: '#21a5b8' },
    { id: 'forest', name: 'Bosque', description: 'Verde pino y salvia', accent: '#5eaa78' },
    { id: 'amethyst', name: 'Amatista', description: 'Violeta y lavanda', accent: '#a184d0' },
    { id: 'amber', name: 'Ámbar', description: 'Carbón y dorado cálido', accent: '#d09a49' },
    { id: 'burgundy', name: 'Borgoña', description: 'Vino oscuro y granate', accent: '#b04c63' },
];
const darkMode = ref(true);
const accountMenuOpen = ref(false);
const themeDialogOpen = ref(false);
const selectedTheme = ref<ColorTheme>('midnight');
const accountMenuRoot = ref<HTMLElement | null>(null);
onMounted(() => {
    darkMode.value = localStorage.getItem('focus-theme') !== 'light';
    const savedTheme = localStorage.getItem('focus-color-theme');
    if (colorThemes.some((theme) => theme.id === savedTheme)) {
        selectedTheme.value = savedTheme as ColorTheme;
    }
    document.documentElement.dataset.theme = selectedTheme.value;
    document.documentElement.classList.toggle('dark', darkMode.value);
    document.addEventListener('click', closeAccountMenu);
    document.addEventListener('keydown', closeThemeDialogOnEscape);
});
onBeforeUnmount(() => {
    document.removeEventListener('click', closeAccountMenu);
    document.removeEventListener('keydown', closeThemeDialogOnEscape);
});

function closeAccountMenu(event: MouseEvent) {
    if (!accountMenuRoot.value?.contains(event.target as Node)) accountMenuOpen.value = false;
}

function toggleTheme() {
    darkMode.value = !darkMode.value;
    document.documentElement.classList.toggle('dark', darkMode.value);
    localStorage.setItem('focus-theme', darkMode.value ? 'dark' : 'light');
}

function closeThemeDialogOnEscape(event: KeyboardEvent) {
    if (event.key === 'Escape') themeDialogOpen.value = false;
}

function openThemeDialog() {
    accountMenuOpen.value = false;
    themeDialogOpen.value = true;
}

function selectColorTheme(theme: ColorTheme) {
    selectedTheme.value = theme;
    document.documentElement.dataset.theme = theme;
    localStorage.setItem('focus-color-theme', theme);
    themeDialogOpen.value = false;
}
</script>

<template>
    <header class="app-header">
        <Link class="brand flex shrink-0 items-center gap-3" href="/"
            ><span class="brand-mark">F</span
            ><span class="text-lg font-semibold tracking-tight">focus<span class="text-blue-500">.</span></span></Link
        >
        <nav class="app-nav" aria-label="Navegación principal">
            <Link
                v-if="permissions.can_home"
                href="/"
                class="app-nav-link"
                :class="{ active: current === 'home' }"
                :aria-current="current === 'home' ? 'page' : undefined"
                ><i class="pi pi-home" aria-hidden="true" /><span>Inicio</span></Link
            >
            <Link
                v-if="permissions.can_tasks"
                href="/tasks"
                class="app-nav-link"
                :class="{ active: current === 'tasks' }"
                :aria-current="current === 'tasks' ? 'page' : undefined"
                ><i class="pi pi-check-square" aria-hidden="true" /><span>Todo</span></Link
            >
            <Link
                v-if="permissions.can_loto"
                href="/loto"
                class="app-nav-link"
                :class="{ active: current === 'loto' }"
                :aria-current="current === 'loto' ? 'page' : undefined"
                ><i class="pi pi-ticket" aria-hidden="true" /><span>Loto</span></Link
            >
            <Link
                v-if="permissions.can_salary"
                href="/salary-planner"
                class="app-nav-link"
                :class="{ active: current === 'salary' }"
                :aria-current="current === 'salary' ? 'page' : undefined"
                ><i class="pi pi-wallet" aria-hidden="true" /><span>Salarios</span></Link
            >
            <Link
                v-if="permissions.can_money"
                href="/money"
                class="app-nav-link"
                :class="{ active: current === 'money' }"
                :aria-current="current === 'money' ? 'page' : undefined"
                ><i class="pi pi-chart-line" aria-hidden="true" /><span>Finanzas</span></Link
            >
            <Link
                v-if="permissions.can_manage_accounts"
                href="/admin/users"
                class="app-nav-link"
                :class="{ active: current === 'users' }"
                :aria-current="current === 'users' ? 'page' : undefined"
                ><i class="pi pi-users" aria-hidden="true" /><span>Cuentas</span></Link
            >
        </nav>
        <div class="app-actions">
            <div ref="accountMenuRoot" class="account-menu" @keydown.esc.stop="accountMenuOpen = false">
                <Button
                    class="account-menu-trigger"
                    type="button"
                    severity="secondary"
                    text
                    aria-haspopup="true"
                    aria-controls="account-menu-panel"
                    :aria-expanded="accountMenuOpen"
                    @click.stop="accountMenuOpen = !accountMenuOpen"
                >
                    <span class="account-pill">{{ user.name }}</span>
                    <i class="pi pi-chevron-down" aria-hidden="true" />
                </Button>
                <div
                    v-if="accountMenuOpen"
                    id="account-menu-panel"
                    class="account-menu-panel"
                    aria-label="Menú de usuario"
                >
                    <div class="account-menu-heading">
                        <span class="account-menu-avatar">{{ user.name.slice(0, 1).toUpperCase() || 'U' }}</span>
                        <span><strong>{{ user.name }}</strong><small>Cuenta de usuario</small></span>
                    </div>
                    <div class="account-menu-actions">
                        <button class="account-menu-item" type="button" @click="openThemeDialog">
                            <i class="pi pi-palette" aria-hidden="true" />
                            Temas
                        </button>
                        <button class="account-menu-item" type="button" @click="toggleTheme">
                            <i :class="darkMode ? 'pi pi-sun' : 'pi pi-moon'" aria-hidden="true" />
                            {{ darkMode ? 'Claro' : 'Oscuro' }}
                        </button>
                    </div>
                    <Link href="/settings/password" class="account-menu-item" @click="accountMenuOpen = false">
                        <i class="pi pi-key" aria-hidden="true" />
                        Cambiar contraseña
                    </Link>
                    <Link
                        v-if="permissions.can_manage_settings"
                        href="/settings"
                        class="account-menu-item"
                        @click="accountMenuOpen = false"
                    >
                        <i class="pi pi-cog" aria-hidden="true" />
                        Ajustes
                    </Link>
                </div>
            </div>
            <Button
                class="logout-button"
                type="button"
                severity="secondary"
                outlined
                size="small"
                aria-label="Cerrar sesión"
                @click="router.post('/logout')"
            >
                <i class="pi pi-sign-out" aria-hidden="true" /><span class="hidden sm:inline">Salir</span>
            </Button>
        </div>
    </header>
    <Teleport to="body">
        <div v-if="themeDialogOpen" class="theme-dialog-backdrop" @click.self="themeDialogOpen = false">
            <section class="theme-dialog" role="dialog" aria-modal="true" aria-labelledby="theme-dialog-title">
                <header class="theme-dialog-header">
                    <div>
                        <p class="eyebrow mb-2">PERSONALIZACIÓN</p>
                        <h2 id="theme-dialog-title">Elige un tema</h2>
                        <p>Acentos que se adaptan al modo claro u oscuro.</p>
                    </div>
                    <Button
                        type="button"
                        icon="pi pi-times"
                        aria-label="Cerrar temas"
                        severity="secondary"
                        text
                        @click="themeDialogOpen = false"
                    />
                </header>
                <div class="theme-choice-list">
                    <button
                        v-for="theme in colorThemes"
                        :key="theme.id"
                        class="theme-choice"
                        :class="{ selected: selectedTheme === theme.id }"
                        :style="{ '--theme-choice-accent': theme.accent }"
                        type="button"
                        :aria-pressed="selectedTheme === theme.id"
                        @click="selectColorTheme(theme.id)"
                    >
                        <span class="theme-choice-swatch" aria-hidden="true"><i /></span>
                        <span class="theme-choice-copy">
                            <strong>{{ theme.name }}</strong>
                            <small>{{ theme.description }}</small>
                        </span>
                        <i
                            v-if="selectedTheme === theme.id"
                            class="pi pi-check theme-choice-check"
                            aria-hidden="true"
                        />
                    </button>
                </div>
            </section>
        </div>
    </Teleport>
</template>
