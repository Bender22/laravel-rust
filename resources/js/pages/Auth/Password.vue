<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';
import Button from 'primevue/button';
import PasswordInput from 'primevue/password';

defineProps<{ mustChange: boolean }>();
const form = useForm({ current_password: '', password: '', password_confirmation: '' });
function measureStrength(value: string) {
    if (!value) return 0;
    let score = 0;
    if (value.length >= 8) score++;
    if (value.length >= 12) score++;
    if (/[a-z]/.test(value) && /[A-Z]/.test(value)) score++;
    if (/\d/.test(value) && /[^A-Za-z0-9]/.test(value)) score++;
    return score;
}
const passwordStrength = computed(() => measureStrength(form.password));
const confirmationStrength = computed(() => measureStrength(form.password_confirmation));
const confirmationMatches = computed(() => form.password.length > 0 && form.password === form.password_confirmation);
const confirmationMismatch = computed(() => form.password_confirmation.length > 0 && !confirmationMatches.value);
const canSubmit = computed(() => form.current_password.length > 0 && form.password.length >= 8 && confirmationMatches.value);
</script>

<template>
    <Head title="Cambiar contraseña | Focus" />
    <main class="auth-page grid min-h-[calc(100vh-160px)] place-items-center pb-12 pt-0">
        <div class="mx-auto w-full max-w-5xl">
        <section class="auth-card surface mx-auto w-full max-w-md rounded-3xl p-8 sm:p-10">
            <span class="brand-mark">F</span>
            <p v-if="mustChange" class="mt-7 rounded-xl bg-amber-50 px-4 py-3 text-sm text-amber-800 dark:bg-amber-950/40 dark:text-amber-200">Cambia la contraseña temporal para proteger tu cuenta.</p>
            <h1 class="mt-6 text-2xl font-semibold tracking-tight">Cambiar contraseña</h1>
            <p class="mt-2 text-sm text-slate-500">Elige una contraseña nueva para tu cuenta.</p>
                        <form class="mt-7 space-y-4" @submit.prevent="form.put('/settings/password')">
                <div class="password-field-group">
                    <label class="field-label" for="current_password">Contraseña actual</label>
                    <PasswordInput input-id="current_password" v-model="form.current_password" class="password-control w-full" input-class="password-field w-full" :feedback="false" toggle-mask autocomplete="current-password" required aria-required="true" />
                    <small v-if="form.errors.current_password" class="field-error">{{ form.errors.current_password }}</small>
                </div>
                <div class="password-field-group" :class="{ 'password-match': confirmationMatches, 'password-mismatch': confirmationMismatch }">
                    <div class="password-label-row">
                        <label class="field-label" for="password">Contraseña nueva</label>
                        <span class="password-character-count" :class="{ 'password-count-met': form.password.length >= 8 }" title="Se necesitan al menos 8 caracteres">{{ form.password.length }} / 8 caracteres</span>
                    </div>
                    <PasswordInput input-id="password" v-model="form.password" class="password-control w-full" input-class="password-field w-full" :feedback="false" toggle-mask autocomplete="new-password" required aria-required="true" />
                    <div v-if="form.password" class="password-strength-space">
                        <div class="password-strength" role="progressbar" aria-label="Fortaleza de la contraseña nueva" :aria-valuenow="passwordStrength" aria-valuemin="0" aria-valuemax="4"><span :class="`strength-level-${passwordStrength}`" /></div>
                    </div>
                    <small v-if="form.errors.password" class="field-error">{{ form.errors.password }}</small>
                </div>
                <div class="password-field-group" :class="{ 'password-match': confirmationMatches, 'password-mismatch': confirmationMismatch }">
                    <div class="password-label-row">
                        <label class="field-label" for="password_confirmation">Confirmar contraseña nueva</label>
                        <span class="password-character-count" title="Se necesitan al menos 8 caracteres">{{ form.password_confirmation.length }} / 8 caracteres</span>
                    </div>
                    <PasswordInput input-id="password_confirmation" v-model="form.password_confirmation" class="password-control w-full" input-class="password-field w-full" :feedback="false" toggle-mask autocomplete="new-password" required aria-required="true" />
                    <div v-if="form.password_confirmation" class="password-strength-space">
                        <div class="password-strength" role="progressbar" aria-label="Fortaleza de la confirmación" :aria-valuenow="confirmationStrength" aria-valuemin="0" aria-valuemax="4"><span :class="`strength-level-${confirmationStrength}`" /></div>
                    </div>
                </div>
                <Button type="submit" label="Guardar contraseña" class="w-full" :disabled="form.processing || !canSubmit" />
            </form>
        </section>
        </div>
    </main>
</template>
