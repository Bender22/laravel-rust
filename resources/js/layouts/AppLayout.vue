<script setup lang="ts">
import { computed } from 'vue';
import { usePage } from '@inertiajs/vue3';
import AppNavigation from '../components/AppNavigation.vue';

interface UserSummary { username: string; is_admin: boolean; }
const page = usePage<{ user: UserSummary }>();
const current = computed(() => {
    if (page.component === 'Home') return 'home';
    if (page.component === 'Tasks/Index') return 'tasks';
    if (page.component === 'Loto/Index') return 'loto';
    if (page.component === 'Admin/Users') return 'users';
    return 'settings';
});
</script>

<template>
    <div class="min-h-screen px-5 pt-8 sm:px-8 sm:pt-12">
        <div class="mx-auto max-w-5xl">
            <AppNavigation class="mb-10" :current="current" :user="page.props.user" />
            <slot />
        </div>
    </div>
</template>
