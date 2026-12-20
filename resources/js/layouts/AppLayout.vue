<script setup lang="ts">
import { computed } from 'vue';
import { usePage } from '@inertiajs/vue3';
import AppNavigation from '../components/AppNavigation.vue';

interface UserSummary {
    username: string;
    name: string;
    is_admin: boolean;
    role: string;
    must_change_password: boolean;
}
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
const page = usePage<{ user: UserSummary; permissions: Permissions }>();
const current = computed(() => {
    if (page.component === 'Home') return 'home';
    if (page.component === 'Tasks/Index') return 'tasks';
    if (page.component === 'Loto/Index') return 'loto';
    if (page.component === 'SalaryPlanner/Index') return 'salary';
    if (page.component === 'Money/Index') return 'money';
    if (page.component === 'Admin/Users') return 'users';
    if (page.component === 'Settings/Index') return 'settings';
    if (page.component === 'Auth/Password') return 'account';
    return 'home';
});
</script>

<template>
    <div class="min-h-screen px-5 pt-8 sm:px-8 sm:pt-12">
        <div class="mx-auto max-w-5xl">
            <AppNavigation
                class="mb-10"
                :current="current"
                :user="page.props.user"
                :permissions="page.props.permissions"
            />
            <slot />
        </div>
    </div>
</template>
