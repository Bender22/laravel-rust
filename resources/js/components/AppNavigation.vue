<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';

type Section = 'home' | 'tasks' | 'loto' | 'users' | 'settings';
defineProps<{ current: Section; user: { username: string; is_admin: boolean } }>();

const darkMode = ref(true);
onMounted(() => {
    darkMode.value = localStorage.getItem('focus-theme') !== 'light';
    document.documentElement.classList.toggle('dark', darkMode.value);
});

function toggleTheme() {
    darkMode.value = !darkMode.value;
    document.documentElement.classList.toggle('dark', darkMode.value);
    localStorage.setItem('focus-theme', darkMode.value ? 'dark' : 'light');
}
</script>

<template>
    <header class="app-header">
        <Link class="brand flex shrink-0 items-center gap-3" href="/"><span class="brand-mark">F</span><span class="text-lg font-semibold tracking-tight">focus<span class="text-blue-500">.</span></span></Link>
        <nav class="app-nav" aria-label="Navegación principal">
            <Link href="/" class="app-nav-link" :class="{ active: current === 'home' }" :aria-current="current === 'home' ? 'page' : undefined"><i class="pi pi-home" aria-hidden="true" /><span>Inicio</span></Link>
            <Link href="/tasks" class="app-nav-link" :class="{ active: current === 'tasks' }" :aria-current="current === 'tasks' ? 'page' : undefined"><i class="pi pi-check-square" aria-hidden="true" /><span>Todo</span></Link>
            <Link href="/loto" class="app-nav-link" :class="{ active: current === 'loto' }" :aria-current="current === 'loto' ? 'page' : undefined"><i class="pi pi-ticket" aria-hidden="true" /><span>Loto</span></Link>
            <Link v-if="user.is_admin" href="/admin/users" class="app-nav-link" :class="{ active: current === 'users' }" :aria-current="current === 'users' ? 'page' : undefined"><i class="pi pi-users" aria-hidden="true" /><span>Cuentas</span></Link>
            <Link href="/settings/password" class="app-nav-link" :class="{ active: current === 'settings' }" :aria-current="current === 'settings' ? 'page' : undefined"><i class="pi pi-cog" aria-hidden="true" /><span>Ajustes</span></Link>
        </nav>
        <div class="app-actions">
            <span class="account-pill">{{ user.username }}</span>
            <button class="theme-toggle" type="button" :aria-label="darkMode ? 'Activar modo claro' : 'Activar modo oscuro'" @click="toggleTheme">
                <i :class="darkMode ? 'pi pi-sun' : 'pi pi-moon'" aria-hidden="true" />
                <span class="hidden sm:inline">{{ darkMode ? 'Claro' : 'Oscuro' }}</span>
            </button>
            <button class="logout-button" type="button" aria-label="Cerrar sesión" @click="router.post('/logout')"><i class="pi pi-sign-out" aria-hidden="true" /><span class="hidden sm:inline">Salir</span></button>
        </div>
    </header>
</template>
