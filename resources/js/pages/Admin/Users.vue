<script setup lang="ts">
import { Head, router, useForm } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import Button from 'primevue/button';
import InputText from 'primevue/inputtext';
import PasswordInput from 'primevue/password';
import Select from 'primevue/select';
import ConfirmDeleteModal from '../../components/ConfirmDeleteModal.vue';

interface User {
    id: number;
    username: string;
    name: string;
    email: string;
    is_admin: boolean;
    role: string;
}
interface Role {
    id: number;
    name: string;
    slug: string;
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
    users: User[];
    roles: Role[];
    user: Pick<User, 'id' | 'username' | 'is_admin' | 'role'>;
}>();
const isAdministrator = computed(() => props.user.is_admin || props.user.role === 'admin');
const defaultRole = props.roles.find((role) => role.slug === 'user')?.slug ?? props.roles[0]?.slug ?? '';
const createForm = useForm({
    username: '',
    name: '',
    email: '',
    role: defaultRole,
    password: '',
    password_confirmation: '',
});
const passwordForm = useForm({ password: '', password_confirmation: '' });
const roleForm = useForm({ role: defaultRole });
const createRoleForm = useForm({
    name: '',
    can_home: true,
    can_tasks: false,
    can_loto: false,
    can_add_loto: false,
    can_delete_loto: false,
    can_salary: false,
    can_money: false,
    can_manage_accounts: false,
    can_manage_settings: false,
});
const permissionsForm = useForm({
    name: '',
    can_home: true,
    can_tasks: false,
    can_loto: false,
    can_add_loto: false,
    can_delete_loto: false,
    can_salary: false,
    can_money: false,
    can_manage_accounts: false,
    can_manage_settings: false,
});
const createRolePermissionError = ref('');
const editRolePermissionError = ref('');
const resettingUser = ref<number | null>(null);
const editingRoleUser = ref<number | null>(null);
const editingPermissionsRole = ref<number | null>(null);
const pendingDeleteRole = ref<Role | null>(null);
const deleteRoleError = ref('');
const deleteRoleProcessing = ref(false);
const pendingDeleteUser = ref<User | null>(null);
const deleteUserError = ref('');
const deleteUserProcessing = ref(false);
const openUserMenu = ref<number | null>(null);
const openRoleMenu = ref<number | null>(null);

function closeAdminMenus(event: MouseEvent) {
    if (!(event.target instanceof Element) || !event.target.closest('.admin-actions-menu')) {
        openUserMenu.value = null;
        openRoleMenu.value = null;
    }
}

onMounted(() => document.addEventListener('click', closeAdminMenus));
onBeforeUnmount(() => document.removeEventListener('click', closeAdminMenus));
function measureStrength(value: string) {
    if (!value) return 0;
    let score = 0;
    if (value.length >= 8) score++;
    if (value.length >= 12) score++;
    if (/[a-z]/.test(value) && /[A-Z]/.test(value)) score++;
    if (/\d/.test(value) && /[^A-Za-z0-9]/.test(value)) score++;
    return score;
}
const createStrength = computed(() => measureStrength(createForm.password));
const createConfirmationStrength = computed(() => measureStrength(createForm.password_confirmation));
const createMatches = computed(
    () => createForm.password.length > 0 && createForm.password === createForm.password_confirmation,
);
const createMismatch = computed(() => createForm.password_confirmation.length > 0 && !createMatches.value);
const canCreate = computed(() => createForm.password.length >= 8 && createMatches.value);
const resetStrength = computed(() => measureStrength(passwordForm.password));
const resetConfirmationStrength = computed(() => measureStrength(passwordForm.password_confirmation));
const resetMatches = computed(
    () => passwordForm.password.length > 0 && passwordForm.password === passwordForm.password_confirmation,
);
const resetMismatch = computed(() => passwordForm.password_confirmation.length > 0 && !resetMatches.value);
const canReset = computed(() => passwordForm.password.length >= 8 && resetMatches.value);
function openResetForm(user: User) {
    openUserMenu.value = null;
    editingRoleUser.value = null;
    resettingUser.value = user.id;
    passwordForm.reset();
    passwordForm.clearErrors();
}

function openRoleForm(user: User) {
    openUserMenu.value = null;
    resettingUser.value = null;
    passwordForm.reset();
    editingRoleUser.value = user.id;
    roleForm.role = user.role;
    roleForm.clearErrors();
}

function cancelRoleForm() {
    openUserMenu.value = null;
    editingRoleUser.value = null;
    roleForm.reset();
    roleForm.clearErrors();
}

function saveRole(user: User) {
    roleForm.put(`/admin/users/${user.id}/role`, {
        preserveScroll: true,
        onSuccess: () => {
            editingRoleUser.value = null;
        },
    });
}

function roleName(slug: string) {
    return props.roles.find((role) => role.slug === slug)?.name ?? slug;
}

function displayEmail(email: string) {
    return email.endsWith('@users.focus.invalid') ? 'Sin correo' : email;
}

function saveNewRole() {
    createRolePermissionError.value = '';
    createRoleForm.post('/admin/roles', {
        preserveScroll: true,
        onSuccess: () => createRoleForm.reset(),
        onError: (errors) => {
            createRolePermissionError.value = errors.permissions ?? '';
        },
    });
}

function openPermissionsForm(role: Role) {
    openRoleMenu.value = null;
    editingPermissionsRole.value = role.id;
    permissionsForm.name = role.name;
    permissionsForm.can_home = role.can_home;
    permissionsForm.can_tasks = role.can_tasks;
    permissionsForm.can_loto = role.can_loto;
    permissionsForm.can_add_loto = role.can_add_loto;
    permissionsForm.can_delete_loto = role.can_delete_loto;
    permissionsForm.can_salary = role.can_salary;
    permissionsForm.can_money = role.can_money;
    permissionsForm.can_manage_accounts = role.can_manage_accounts;
    permissionsForm.can_manage_settings = role.can_manage_settings;
    permissionsForm.clearErrors();
    editRolePermissionError.value = '';
}

function cancelPermissionsForm() {
    openRoleMenu.value = null;
    editingPermissionsRole.value = null;
    permissionsForm.reset();
    permissionsForm.clearErrors();
    editRolePermissionError.value = '';
}

function savePermissions(role: Role) {
    permissionsForm.put(`/admin/roles/${role.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            editingPermissionsRole.value = null;
        },
        onError: (errors) => {
            editRolePermissionError.value = errors.permissions ?? '';
        },
    });
}

function requestDeleteRole(role: Role) {
    openRoleMenu.value = null;
    pendingDeleteRole.value = role;
    deleteRoleError.value = '';
}

function confirmDeleteRole() {
    const role = pendingDeleteRole.value;
    if (!role || deleteRoleProcessing.value) return;

    deleteRoleProcessing.value = true;
    router.delete(`/admin/roles/${role.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            pendingDeleteRole.value = null;
        },
        onError: (errors) => {
            deleteRoleError.value =
                errors.role ?? 'No se pudo eliminar el rol. Reasigna primero las cuentas que lo usan.';
        },
        onFinish: () => {
            deleteRoleProcessing.value = false;
        },
    });
}

function requestDeleteUser(user: User) {
    openUserMenu.value = null;
    pendingDeleteUser.value = user;
    deleteUserError.value = '';
}

function confirmDeleteUser() {
    const user = pendingDeleteUser.value;
    if (!user || deleteUserProcessing.value) return;

    deleteUserProcessing.value = true;
    router.delete(`/admin/users/${user.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            pendingDeleteUser.value = null;
        },
        onError: (errors) => {
            deleteUserError.value = errors.user ?? 'No se pudo eliminar la cuenta.';
        },
        onFinish: () => {
            deleteUserProcessing.value = false;
        },
    });
}

function cancelResetForm() {
    openUserMenu.value = null;
    resettingUser.value = null;
    passwordForm.reset();
    passwordForm.clearErrors();
}

function savePassword(user: User) {
    passwordForm.put(`/admin/users/${user.id}/password`, {
        preserveScroll: true,
        onSuccess: () => {
            passwordForm.reset();
            resettingUser.value = null;
        },
    });
}
</script>

<template>
    <Head title="Administrar cuentas | Focus" />
    <main class="pb-10 pt-0 sm:pb-14">
        <div class="mx-auto max-w-5xl">
            <h1 class="text-3xl font-semibold tracking-tight">Cuentas</h1>
            <p class="mt-2 text-sm text-slate-500">Crea usuarios y restablece contraseñas.</p>
            <div class="mt-8 grid gap-6 lg:grid-cols-[320px_1fr]">
                <section class="surface rounded-3xl p-6">
                    <h2 class="text-lg font-semibold">Nueva cuenta</h2>
                    <form
                        class="mt-5 space-y-4"
                        @submit.prevent="createForm.post('/admin/users', { onSuccess: () => createForm.reset() })"
                    >
                        <div>
                            <label class="field-label" for="new-username">Usuario</label
                            ><InputText
                                id="new-username"
                                v-model="createForm.username"
                                class="w-full"
                                autocomplete="off"
                            /><small v-if="createForm.errors.username" class="field-error">{{
                                createForm.errors.username
                            }}</small>
                        </div>
                        <div>
                            <label class="field-label" for="new-name">Nombre</label
                            ><InputText id="new-name" v-model="createForm.name" class="w-full" /><small
                                v-if="createForm.errors.name"
                                class="field-error"
                                >{{ createForm.errors.name }}</small
                            >
                        </div>
                        <div class="hidden">
                            <label class="field-label" for="new-email">Correo</label
                            ><InputText
                                id="new-email"
                                v-model="createForm.email"
                                class="w-full"
                                autocomplete="off"
                            /><small v-if="createForm.errors.email" class="field-error">{{
                                createForm.errors.email
                            }}</small>
                        </div>
                        <div>
                            <label class="field-label" for="new-role">Rol</label
                            ><Select
                                input-id="new-role"
                                v-model="createForm.role"
                                :options="props.roles"
                                option-label="name"
                                option-value="slug"
                                class="app-control app-select"
                                overlay-class="app-select-overlay"
                            /><small v-if="createForm.errors.role" class="field-error">{{
                                createForm.errors.role
                            }}</small>
                        </div>
                        <div
                            class="password-field-group"
                            :class="{ 'password-match': createMatches, 'password-mismatch': createMismatch }"
                        >
                            <div class="password-label-row">
                                <label class="field-label" for="new-password">Contraseña temporal</label
                                ><span
                                    class="password-character-count"
                                    :class="{ 'password-count-met': createForm.password.length >= 8 }"
                                    title="Se necesitan al menos 8 caracteres"
                                    >{{ createForm.password.length }} / 8 caracteres</span
                                >
                            </div>
                            <PasswordInput
                                input-id="new-password"
                                v-model="createForm.password"
                                class="password-control w-full"
                                input-class="password-field w-full"
                                :feedback="false"
                                toggle-mask
                                autocomplete="new-password"
                            />
                            <div v-if="createForm.password" class="password-strength-space">
                                <div
                                    class="password-strength"
                                    role="progressbar"
                                    aria-label="Fortaleza de la contraseña"
                                    :aria-valuenow="createStrength"
                                    aria-valuemin="0"
                                    aria-valuemax="4"
                                >
                                    <span :class="`strength-level-${createStrength}`" />
                                </div>
                            </div>
                            <small v-if="createForm.errors.password" class="field-error">{{
                                createForm.errors.password
                            }}</small>
                        </div>
                        <div
                            class="password-field-group"
                            :class="{ 'password-match': createMatches, 'password-mismatch': createMismatch }"
                        >
                            <div class="password-label-row">
                                <label class="field-label" for="new-password-confirmation">Confirmar contraseña</label
                                ><span class="password-character-count" title="Se necesitan al menos 8 caracteres"
                                    >{{ createForm.password_confirmation.length }} / 8 caracteres</span
                                >
                            </div>
                            <div class="password-strength-input">
                                <PasswordInput
                                    input-id="new-password-confirmation"
                                    v-model="createForm.password_confirmation"
                                    class="password-control w-full"
                                    input-class="password-field w-full"
                                    :feedback="false"
                                    toggle-mask
                                    autocomplete="new-password"
                                />
                                <div
                                    v-if="createForm.password_confirmation"
                                    class="password-strength-space password-strength-inline"
                                >
                                    <div
                                        class="password-strength"
                                        role="progressbar"
                                        aria-label="Fortaleza de la confirmación"
                                        :aria-valuenow="createConfirmationStrength"
                                        aria-valuemin="0"
                                        aria-valuemax="4"
                                    >
                                        <span :class="`strength-level-${createConfirmationStrength}`" />
                                    </div>
                                </div>
                            </div>
                            <small
                                class="field-error password-confirmation-error min-h-4"
                                :class="{ invisible: !createMismatch }"
                                aria-live="polite"
                                >{{ createMismatch ? 'Las contraseñas no coinciden.' : '' }}</small
                            >
                        </div>
                        <Button
                            type="submit"
                            label="Crear cuenta"
                            class="w-full"
                            :disabled="createForm.processing || !canCreate"
                        />
                    </form>
                </section>
                <section class="surface overflow-visible rounded-3xl">
                    <div class="border-b border-slate-100 px-6 py-5 dark:border-slate-700">
                        <h2 class="font-semibold">Usuarios registrados</h2>
                    </div>
                    <div
                        v-for="user in props.users"
                        :key="user.id"
                        class="border-b border-slate-100 px-6 py-5 last:border-0 dark:border-slate-700"
                    >
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div>
                                <p class="font-medium">
                                    {{ user.name }} <span v-if="user.is_admin" class="admin-badge">Admin</span
                                    ><span v-else class="admin-badge">{{ roleName(user.role) }}</span>
                                </p>
                                <p class="mt-1 text-sm text-slate-500">
                                    {{ user.username }} · {{ displayEmail(user.email) }}
                                </p>
                            </div>
                            <div class="admin-actions-menu relative" @keydown.esc="openUserMenu = null">
                                <Button
                                    type="button"
                                    icon="pi pi-ellipsis-v"
                                    severity="secondary"
                                    outlined
                                    size="small"
                                    aria-label="Opciones de usuario"
                                    aria-haspopup="menu"
                                    :aria-expanded="openUserMenu === user.id"
                                    :aria-controls="`user-actions-${user.id}`"
                                    @click.stop="openUserMenu = openUserMenu === user.id ? null : user.id"
                                />
                                <div
                                    v-if="openUserMenu === user.id"
                                    :id="`user-actions-${user.id}`"
                                    class="account-menu-panel"
                                    role="menu"
                                    @click.stop
                                >
                                    <button
                                        v-if="!user.is_admin && user.role !== 'admin'"
                                        class="account-menu-item w-full"
                                        type="button"
                                        role="menuitem"
                                        @click="editingRoleUser === user.id ? cancelRoleForm() : openRoleForm(user)"
                                    >
                                        <i class="pi pi-users" aria-hidden="true" />
                                        {{ editingRoleUser === user.id ? 'Cancelar cambio de rol' : 'Cambiar rol' }}
                                    </button>
                                    <button
                                        class="account-menu-item w-full"
                                        type="button"
                                        role="menuitem"
                                        @click="resettingUser === user.id ? cancelResetForm() : openResetForm(user)"
                                    >
                                        <i class="pi pi-key" aria-hidden="true" />
                                        {{ resettingUser === user.id ? 'Cancelar' : 'Restablecer contraseña' }}
                                    </button>
                                    <button
                                        v-if="user.id !== props.user.id && !user.is_admin && user.role !== 'admin'"
                                        class="account-menu-item w-full"
                                        type="button"
                                        role="menuitem"
                                        @click="requestDeleteUser(user)"
                                    >
                                        <i class="pi pi-trash" aria-hidden="true" />
                                        Eliminar cuenta
                                    </button>
                                </div>
                            </div>
                        </div>
                        <form
                            v-if="editingRoleUser === user.id"
                            class="mt-4 flex flex-wrap items-end gap-3"
                            @submit.prevent="saveRole(user)"
                        >
                            <div class="min-w-[220px]">
                                <label class="field-label" :for="`role-${user.id}`">Rol</label
                                ><Select
                                    :input-id="`role-${user.id}`"
                                    v-model="roleForm.role"
                                    :options="props.roles"
                                    option-label="name"
                                    option-value="slug"
                                    class="app-control app-select"
                                    overlay-class="app-select-overlay"
                                /><small v-if="roleForm.errors.role" class="field-error">{{
                                    roleForm.errors.role
                                }}</small>
                            </div>
                            <Button type="submit" label="Guardar rol" :disabled="roleForm.processing" />
                        </form>
                        <form
                            v-if="resettingUser === user.id"
                            class="mt-4 flex flex-wrap items-end gap-3"
                            @submit.prevent="savePassword(user)"
                        >
                            <div
                                class="password-field-group min-w-[220px] flex-1"
                                :class="{ 'password-match': resetMatches, 'password-mismatch': resetMismatch }"
                            >
                                <div class="password-label-row">
                                    <label class="field-label" :for="`reset-password-${user.id}`"
                                        >Nueva contraseña temporal</label
                                    ><span
                                        class="password-character-count"
                                        :class="{ 'password-count-met': passwordForm.password.length >= 8 }"
                                        title="Se necesitan al menos 8 caracteres"
                                        >{{ passwordForm.password.length }} / 8 caracteres</span
                                    >
                                </div>
                                <PasswordInput
                                    :input-id="`reset-password-${user.id}`"
                                    v-model="passwordForm.password"
                                    class="password-control w-full"
                                    input-class="password-field w-full"
                                    :feedback="false"
                                    toggle-mask
                                    autocomplete="new-password"
                                />
                                <div v-if="passwordForm.password" class="password-strength-space">
                                    <div
                                        class="password-strength"
                                        role="progressbar"
                                        aria-label="Fortaleza de la nueva contraseña"
                                        :aria-valuenow="resetStrength"
                                        aria-valuemin="0"
                                        aria-valuemax="4"
                                    >
                                        <span :class="`strength-level-${resetStrength}`" />
                                    </div>
                                </div>
                                <small v-if="passwordForm.errors.password" class="field-error">{{
                                    passwordForm.errors.password
                                }}</small>
                            </div>
                            <div
                                class="password-field-group min-w-[220px] flex-1"
                                :class="{ 'password-match': resetMatches, 'password-mismatch': resetMismatch }"
                            >
                                <div class="password-label-row">
                                    <label class="field-label" :for="`reset-confirm-${user.id}`"
                                        >Confirmar contraseña</label
                                    ><span class="password-character-count" title="Se necesitan al menos 8 caracteres"
                                        >{{ passwordForm.password_confirmation.length }} / 8 caracteres</span
                                    >
                                </div>
                                <div class="password-strength-input">
                                    <PasswordInput
                                        :input-id="`reset-confirm-${user.id}`"
                                        v-model="passwordForm.password_confirmation"
                                        class="password-control w-full"
                                        input-class="password-field w-full"
                                        :feedback="false"
                                        toggle-mask
                                        autocomplete="new-password"
                                    />
                                    <div
                                        v-if="passwordForm.password_confirmation"
                                        class="password-strength-space password-strength-inline"
                                    >
                                        <div
                                            class="password-strength"
                                            role="progressbar"
                                            aria-label="Fortaleza de la confirmación"
                                            :aria-valuenow="resetConfirmationStrength"
                                            aria-valuemin="0"
                                            aria-valuemax="4"
                                        >
                                            <span :class="`strength-level-${resetConfirmationStrength}`" />
                                        </div>
                                    </div>
                                </div>
                                <small
                                    class="field-error password-confirmation-error min-h-4"
                                    :class="{ invisible: !resetMismatch }"
                                    aria-live="polite"
                                    >{{ resetMismatch ? 'Las contraseñas no coinciden.' : '' }}</small
                                >
                            </div>
                            <Button type="submit" label="Guardar" :disabled="passwordForm.processing || !canReset" />
                        </form>
                    </div>
                </section>
            </div>
            <section v-if="isAdministrator" class="surface mt-6 rounded-3xl p-6 sm:p-8">
                <div class="mb-6">
                    <h2 class="text-xl font-semibold">Roles y permisos</h2>
                    <p class="mt-1 text-sm text-slate-500">
                        Crea roles y decide a qué secciones y áreas puede acceder cada uno.
                    </p>
                </div>
                <div class="grid gap-8 lg:grid-cols-[320px_1fr]">
                    <form class="space-y-4" @submit.prevent="saveNewRole">
                        <h3 class="font-semibold">Crear rol</h3>
                        <div>
                            <label class="field-label" for="new-role-name">Nombre del rol</label>
                            <InputText id="new-role-name" v-model="createRoleForm.name" class="w-full" maxlength="50" />
                            <small v-if="createRoleForm.errors.name" class="field-error">{{
                                createRoleForm.errors.name
                            }}</small>
                        </div>
                        <fieldset class="space-y-2">
                            <legend class="field-label">Secciones</legend>
                            <label class="flex items-center gap-2 text-sm"
                                ><input v-model="createRoleForm.can_home" type="checkbox" class="accent-blue-600" />
                                Inicio</label
                            >
                            <label class="flex items-center gap-2 text-sm"
                                ><input v-model="createRoleForm.can_tasks" type="checkbox" class="accent-blue-600" />
                                Todo</label
                            >
                            <label class="flex items-center gap-2 text-sm"
                                ><input v-model="createRoleForm.can_loto" type="checkbox" class="accent-blue-600" />
                                Loto</label
                            >
                            <label class="flex items-center gap-2 text-sm"
                                ><input v-model="createRoleForm.can_salary" type="checkbox" class="accent-blue-600" />
                                Planificador salarial</label
                            >
                            <label class="flex items-center gap-2 text-sm"
                                ><input v-model="createRoleForm.can_money" type="checkbox" class="accent-blue-600" />
                                Finanzas</label
                            >
                        </fieldset>
                        <fieldset class="space-y-2">
                            <legend class="field-label">Permisos de Loto</legend>
                            <label class="flex items-center gap-2 text-sm"
                                ><input
                                    v-model="createRoleForm.can_add_loto"
                                    type="checkbox"
                                    class="accent-blue-600"
                                    :disabled="!createRoleForm.can_loto"
                                />
                                Añadir combinaciones</label
                            >
                            <label class="flex items-center gap-2 text-sm"
                                ><input
                                    v-model="createRoleForm.can_delete_loto"
                                    type="checkbox"
                                    class="accent-blue-600"
                                    :disabled="!createRoleForm.can_loto"
                                />
                                Eliminar combinaciones</label
                            >
                        </fieldset>
                        <fieldset class="space-y-2">
                            <legend class="field-label">Administración</legend>
                            <label class="flex items-center gap-2 text-sm"
                                ><input v-model="createRoleForm.can_manage_accounts" type="checkbox" /> Cuentas</label
                            >
                            <label class="flex items-center gap-2 text-sm"
                                ><input v-model="createRoleForm.can_manage_settings" type="checkbox" /> Ajustes</label
                            >
                        </fieldset>
                        <small v-if="createRolePermissionError" class="field-error">{{
                            createRolePermissionError
                        }}</small>
                        <Button type="submit" label="Crear rol" :disabled="createRoleForm.processing" />
                    </form>
                    <div class="space-y-3">
                        <h3 class="font-semibold">Roles disponibles</h3>
                        <article
                            v-for="role in props.roles"
                            :key="role.id"
                            class="rounded-2xl border border-slate-200 p-4 dark:border-slate-700"
                        >
                            <div class="flex flex-wrap items-center justify-between gap-3">
                                <div>
                                    <p class="font-medium">{{ role.name }}</p>
                                    <p class="mt-1 text-xs text-slate-500">
                                        {{
                                            [
                                                role.can_home && 'Inicio',
                                                role.can_tasks && 'Todo',
                                                role.can_loto && 'Loto',
                                                role.can_salary && 'Planificador salarial',
                                                role.can_money && 'Finanzas',
                                                role.can_manage_accounts && 'Cuentas',
                                                role.can_manage_settings && 'Ajustes',
                                            ]
                                                .filter(Boolean)
                                                .join(' · ')
                                        }}
                                    </p>
                                </div>
                                <div
                                    v-if="role.slug !== 'admin'"
                                    class="admin-actions-menu relative"
                                    @keydown.esc="openRoleMenu = null"
                                >
                                    <Button
                                        type="button"
                                        icon="pi pi-ellipsis-v"
                                        severity="secondary"
                                        outlined
                                        size="small"
                                        aria-label="Opciones del rol"
                                        aria-haspopup="menu"
                                        :aria-expanded="openRoleMenu === role.id"
                                        :aria-controls="`role-actions-${role.id}`"
                                        @click.stop="openRoleMenu = openRoleMenu === role.id ? null : role.id"
                                    />
                                    <div
                                        v-if="openRoleMenu === role.id"
                                        :id="`role-actions-${role.id}`"
                                        class="account-menu-panel"
                                        role="menu"
                                        @click.stop
                                    >
                                        <button
                                            class="account-menu-item w-full"
                                            type="button"
                                            role="menuitem"
                                            @click="
                                                editingPermissionsRole === role.id
                                                    ? cancelPermissionsForm()
                                                    : openPermissionsForm(role)
                                            "
                                        >
                                            <i class="pi pi-sliders-h" aria-hidden="true" />
                                            {{
                                                editingPermissionsRole === role.id
                                                    ? 'Cancelar edición'
                                                    : 'Editar permisos'
                                            }}
                                        </button>
                                        <button
                                            v-if="role.slug !== 'user'"
                                            class="account-menu-item w-full"
                                            type="button"
                                            role="menuitem"
                                            @click="requestDeleteRole(role)"
                                        >
                                            <i class="pi pi-trash" aria-hidden="true" />
                                            Eliminar rol
                                        </button>
                                    </div>
                                </div>
                            </div>
                            <form
                                v-if="editingPermissionsRole === role.id"
                                class="mt-4 grid gap-4 sm:grid-cols-2"
                                @submit.prevent="savePermissions(role)"
                            >
                                <div class="sm:col-span-2">
                                    <label class="field-label" :for="`role-name-${role.id}`">Nombre del rol</label>
                                    <InputText
                                        :id="`role-name-${role.id}`"
                                        v-model="permissionsForm.name"
                                        class="w-full"
                                        maxlength="50"
                                    />
                                    <small v-if="permissionsForm.errors.name" class="field-error">{{
                                        permissionsForm.errors.name
                                    }}</small>
                                </div>
                                <fieldset class="space-y-2">
                                    <legend class="field-label">Secciones</legend>
                                    <label class="flex items-center gap-2 text-sm"
                                        ><input
                                            v-model="permissionsForm.can_home"
                                            type="checkbox"
                                            class="accent-blue-600"
                                        />
                                        Inicio</label
                                    >
                                    <label class="flex items-center gap-2 text-sm"
                                        ><input
                                            v-model="permissionsForm.can_tasks"
                                            type="checkbox"
                                            class="accent-blue-600"
                                        />
                                        Todo</label
                                    >
                                    <label class="flex items-center gap-2 text-sm"
                                        ><input
                                            v-model="permissionsForm.can_loto"
                                            type="checkbox"
                                            class="accent-blue-600"
                                        />
                                        Loto</label
                                    >
                                    <label class="flex items-center gap-2 text-sm"
                                        ><input
                                            v-model="permissionsForm.can_salary"
                                            type="checkbox"
                                            class="accent-blue-600"
                                        />
                                        Planificador salarial</label
                                    >
                                    <label class="flex items-center gap-2 text-sm"
                                        ><input
                                            v-model="permissionsForm.can_money"
                                            type="checkbox"
                                            class="accent-blue-600"
                                        />
                                        Finanzas</label
                                    >
                                </fieldset>
                                <fieldset class="space-y-2">
                                    <legend class="field-label">Permisos de Loto</legend>
                                    <label class="flex items-center gap-2 text-sm"
                                        ><input
                                            v-model="permissionsForm.can_add_loto"
                                            type="checkbox"
                                            class="accent-blue-600"
                                            :disabled="!permissionsForm.can_loto"
                                        />
                                        Añadir combinaciones</label
                                    >
                                    <label class="flex items-center gap-2 text-sm"
                                        ><input
                                            v-model="permissionsForm.can_delete_loto"
                                            type="checkbox"
                                            class="accent-blue-600"
                                            :disabled="!permissionsForm.can_loto"
                                        />
                                        Eliminar combinaciones</label
                                    >
                                </fieldset>
                                <fieldset class="space-y-2">
                                    <legend class="field-label">Administración</legend>
                                    <label class="flex items-center gap-2 text-sm"
                                        ><input v-model="permissionsForm.can_manage_accounts" type="checkbox" />
                                        Cuentas</label
                                    >
                                    <label class="flex items-center gap-2 text-sm"
                                        ><input v-model="permissionsForm.can_manage_settings" type="checkbox" />
                                        Ajustes</label
                                    >
                                </fieldset>
                                <small v-if="editRolePermissionError" class="field-error sm:col-span-2">{{
                                    editRolePermissionError
                                }}</small>
                                <div class="sm:col-span-2">
                                    <Button
                                        type="submit"
                                        label="Guardar cambios"
                                        :disabled="permissionsForm.processing"
                                    />
                                </div>
                            </form>
                        </article>
                    </div>
                </div>
            </section>
        </div>
    </main>
    <ConfirmDeleteModal
        :open="pendingDeleteRole !== null"
        title="¿Eliminar este rol?"
        :details="pendingDeleteRole?.name ?? ''"
        :error="deleteRoleError"
        :processing="deleteRoleProcessing"
        @close="pendingDeleteRole = null"
        @confirm="confirmDeleteRole"
    />
    <ConfirmDeleteModal
        :open="pendingDeleteUser !== null"
        title="¿Eliminar esta cuenta?"
        :details="
            pendingDeleteUser
                ? `${pendingDeleteUser.name} (${pendingDeleteUser.username}). Se eliminarán también sus tareas, jornadas, combinaciones, ingresos, gastos y tokens asociados.`
                : ''
        "
        :error="deleteUserError"
        :processing="deleteUserProcessing"
        @close="pendingDeleteUser = null"
        @confirm="confirmDeleteUser"
    />
</template>
