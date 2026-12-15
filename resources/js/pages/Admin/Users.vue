<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import Button from 'primevue/button';
import InputText from 'primevue/inputtext';
import PasswordInput from 'primevue/password';

interface User { id: number; username: string; name: string; email: string; is_admin: boolean; }
const props = defineProps<{ users: User[]; user: Pick<User, 'username' | 'is_admin'> }>();
const createForm = useForm({ username: '', name: '', email: '', password: '', password_confirmation: '' });
const passwordForm = useForm({ password: '', password_confirmation: '' });
const resettingUser = ref<number | null>(null);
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
const createMatches = computed(() => createForm.password.length > 0 && createForm.password === createForm.password_confirmation);
const createMismatch = computed(() => createForm.password_confirmation.length > 0 && !createMatches.value);
const canCreate = computed(() => createForm.password.length >= 8 && createMatches.value);
const resetStrength = computed(() => measureStrength(passwordForm.password));
const resetConfirmationStrength = computed(() => measureStrength(passwordForm.password_confirmation));
const resetMatches = computed(() => passwordForm.password.length > 0 && passwordForm.password === passwordForm.password_confirmation);
const resetMismatch = computed(() => passwordForm.password_confirmation.length > 0 && !resetMatches.value);
const canReset = computed(() => passwordForm.password.length >= 8 && resetMatches.value);
function openResetForm(user: User) {
    resettingUser.value = user.id;
    passwordForm.reset();
    passwordForm.clearErrors();
}

function cancelResetForm() {
    resettingUser.value = null;
    passwordForm.reset();
    passwordForm.clearErrors();
}

function savePassword(user: User) {
    passwordForm.put(`/admin/users/${user.id}/password`, { preserveScroll: true, onSuccess: () => { passwordForm.reset(); resettingUser.value = null; } });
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
                    <form class="mt-5 space-y-4" @submit.prevent="createForm.post('/admin/users', { onSuccess: () => createForm.reset() })">
                        <div><label class="field-label" for="new-username">Usuario</label><InputText id="new-username" v-model="createForm.username" class="w-full" autocomplete="off" /><small v-if="createForm.errors.username" class="field-error">{{ createForm.errors.username }}</small></div>
                        <div><label class="field-label" for="new-name">Nombre</label><InputText id="new-name" v-model="createForm.name" class="w-full" /><small v-if="createForm.errors.name" class="field-error">{{ createForm.errors.name }}</small></div>
                        <div><label class="field-label" for="new-email">Correo</label><InputText id="new-email" v-model="createForm.email" class="w-full" autocomplete="off" /><small v-if="createForm.errors.email" class="field-error">{{ createForm.errors.email }}</small></div>
                        <div class="password-field-group" :class="{ 'password-match': createMatches, 'password-mismatch': createMismatch }">
                            <div class="password-label-row"><label class="field-label" for="new-password">Contraseña temporal</label><span class="password-character-count" :class="{ 'password-count-met': createForm.password.length >= 8 }" title="Se necesitan al menos 8 caracteres">{{ createForm.password.length }} / 8 caracteres</span></div>
                            <PasswordInput input-id="new-password" v-model="createForm.password" class="password-control w-full" input-class="password-field w-full" :feedback="false" toggle-mask autocomplete="new-password" />
                            <div v-if="createForm.password" class="password-strength-space"><div class="password-strength" role="progressbar" aria-label="Fortaleza de la contraseña" :aria-valuenow="createStrength" aria-valuemin="0" aria-valuemax="4"><span :class="`strength-level-${createStrength}`" /></div></div>
                            <small v-if="createForm.errors.password" class="field-error">{{ createForm.errors.password }}</small>
                        </div>
                        <div class="password-field-group" :class="{ 'password-match': createMatches, 'password-mismatch': createMismatch }">
                            <div class="password-label-row"><label class="field-label" for="new-password-confirmation">Confirmar contraseña</label><span class="password-character-count" title="Se necesitan al menos 8 caracteres">{{ createForm.password_confirmation.length }} / 8 caracteres</span></div>
                            <PasswordInput input-id="new-password-confirmation" v-model="createForm.password_confirmation" class="password-control w-full" input-class="password-field w-full" :feedback="false" toggle-mask autocomplete="new-password" />
                            <div v-if="createForm.password_confirmation" class="password-strength-space"><div class="password-strength" role="progressbar" aria-label="Fortaleza de la confirmación" :aria-valuenow="createConfirmationStrength" aria-valuemin="0" aria-valuemax="4"><span :class="`strength-level-${createConfirmationStrength}`" /></div></div>
                            <small v-if="createMismatch" class="field-error">Las contraseñas no coinciden.</small>
                        </div>
                        <Button type="submit" label="Crear cuenta" class="w-full" :disabled="createForm.processing || !canCreate" />
                    </form>
                </section>
                <section class="surface overflow-hidden rounded-3xl">
                    <div class="border-b border-slate-100 px-6 py-5 dark:border-slate-700"><h2 class="font-semibold">Usuarios registrados</h2></div>
                    <div v-for="user in props.users" :key="user.id" class="border-b border-slate-100 px-6 py-5 last:border-0 dark:border-slate-700">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div><p class="font-medium">{{ user.name }} <span v-if="user.is_admin" class="admin-badge">Admin</span></p><p class="mt-1 text-sm text-slate-500">{{ user.username }} · {{ user.email }}</p></div>
                            <button class="reset-button" type="button" @click="resettingUser === user.id ? cancelResetForm() : openResetForm(user)">{{ resettingUser === user.id ? 'Cancelar' : 'Restablecer contraseña' }}</button>
                        </div>
                        <form v-if="resettingUser === user.id" class="mt-4 flex flex-wrap items-end gap-3" @submit.prevent="savePassword(user)">
                            <div class="password-field-group min-w-[220px] flex-1" :class="{ 'password-match': resetMatches, 'password-mismatch': resetMismatch }">
                                <div class="password-label-row"><label class="field-label" :for="`reset-password-${user.id}`">Nueva contraseña temporal</label><span class="password-character-count" :class="{ 'password-count-met': passwordForm.password.length >= 8 }" title="Se necesitan al menos 8 caracteres">{{ passwordForm.password.length }} / 8 caracteres</span></div>
                                <PasswordInput :input-id="`reset-password-${user.id}`" v-model="passwordForm.password" class="password-control w-full" input-class="password-field w-full" :feedback="false" toggle-mask autocomplete="new-password" />
                                <div v-if="passwordForm.password" class="password-strength-space"><div class="password-strength" role="progressbar" aria-label="Fortaleza de la nueva contraseña" :aria-valuenow="resetStrength" aria-valuemin="0" aria-valuemax="4"><span :class="`strength-level-${resetStrength}`" /></div></div>
                                <small v-if="passwordForm.errors.password" class="field-error">{{ passwordForm.errors.password }}</small>
                            </div>
                            <div class="password-field-group min-w-[220px] flex-1" :class="{ 'password-match': resetMatches, 'password-mismatch': resetMismatch }">
                                <div class="password-label-row"><label class="field-label" :for="`reset-confirm-${user.id}`">Confirmar contraseña</label><span class="password-character-count" title="Se necesitan al menos 8 caracteres">{{ passwordForm.password_confirmation.length }} / 8 caracteres</span></div>
                                <PasswordInput :input-id="`reset-confirm-${user.id}`" v-model="passwordForm.password_confirmation" class="password-control w-full" input-class="password-field w-full" :feedback="false" toggle-mask autocomplete="new-password" />
                                <div v-if="passwordForm.password_confirmation" class="password-strength-space"><div class="password-strength" role="progressbar" aria-label="Fortaleza de la confirmación" :aria-valuenow="resetConfirmationStrength" aria-valuemin="0" aria-valuemax="4"><span :class="`strength-level-${resetConfirmationStrength}`" /></div></div>
                                <small v-if="resetMismatch" class="field-error">Las contraseñas no coinciden.</small>
                            </div>
                            <Button type="submit" label="Guardar" :disabled="passwordForm.processing || !canReset" />
                        </form>
                    </div>
                </section>
            </div>
        </div>
    </main>
</template>
