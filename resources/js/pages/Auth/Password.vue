<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';
import Button from 'primevue/button';
import PasswordInput from 'primevue/password';

const props = defineProps<{ mustChange: boolean }>();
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
const canSubmit = computed(
    () => form.current_password.length > 0 && form.password.length >= 8 && confirmationMatches.value,
);
</script>

<template>
    <Head title="Cambiar contraseña | Focus" />
    <main class="auth-page min-h-[calc(100vh-160px)] pb-12 pt-0">
        <div class="mx-auto w-full max-w-2xl">
            <header class="mb-7 flex items-center gap-4">
                <span class="form-icon"><i class="pi pi-key" aria-hidden="true" /></span>
                <div>
                    <p class="eyebrow mb-2">SEGURIDAD DE CUENTA</p>
                    <h1 class="text-3xl font-semibold tracking-tight">Cambiar contraseña</h1>
                    <p class="mt-2 text-sm text-slate-500">Actualiza la clave de acceso de tu cuenta.</p>
                </div>
            </header>

            <section class="surface rounded-3xl p-6 sm:p-8">
                <div class="mb-6">
                    <h2 class="text-xl font-semibold">Contraseña</h2>
                    <p class="mt-1 text-sm leading-6 text-slate-500">Actualiza la clave de acceso de tu cuenta.</p>
                </div>
                <p
                    v-if="mustChange"
                    class="mb-5 rounded-xl bg-amber-50 px-4 py-3 text-sm leading-6 text-amber-800 dark:bg-amber-950/40 dark:text-amber-200"
                >
                    Cambia la contraseña temporal para proteger tu cuenta.
                </p>
                <form class="space-y-5" @submit.prevent="form.put('/settings/password')">
                    <div class="password-field-group">
                        <label class="field-label" for="current_password">Contraseña actual</label>
                        <PasswordInput
                            input-id="current_password"
                            v-model="form.current_password"
                            class="password-control w-full"
                            input-class="password-field w-full"
                            :feedback="false"
                            toggle-mask
                            autocomplete="current-password"
                            required
                            aria-required="true"
                        />
                        <small v-if="form.errors.current_password" class="field-error">{{
                            form.errors.current_password
                        }}</small>
                    </div>
                    <div
                        class="password-field-group"
                        :class="{
                            'password-match': confirmationMatches,
                            'password-mismatch': confirmationMismatch,
                        }"
                    >
                        <div class="password-label-row">
                            <label class="field-label" for="password">Contraseña nueva</label>
                            <span
                                class="password-character-count"
                                :class="{ 'password-count-met': form.password.length >= 8 }"
                                title="Se necesitan al menos 8 caracteres"
                                >{{ form.password.length }} / 8 caracteres</span
                            >
                        </div>
                        <PasswordInput
                            input-id="password"
                            v-model="form.password"
                            class="password-control w-full"
                            input-class="password-field w-full"
                            :feedback="false"
                            toggle-mask
                            autocomplete="new-password"
                            required
                            aria-required="true"
                        />
                        <div v-if="form.password" class="password-strength-space">
                            <div
                                class="password-strength"
                                role="progressbar"
                                aria-label="Fortaleza de la contraseña nueva"
                                :aria-valuenow="passwordStrength"
                                aria-valuemin="0"
                                aria-valuemax="4"
                            >
                                <span :class="`strength-level-${passwordStrength}`" />
                            </div>
                        </div>
                        <small v-if="form.errors.password" class="field-error">{{ form.errors.password }}</small>
                    </div>
                    <div
                        class="password-field-group"
                        :class="{
                            'password-match': confirmationMatches,
                            'password-mismatch': confirmationMismatch,
                        }"
                    >
                        <div class="password-label-row">
                            <label class="field-label" for="password_confirmation">Confirmar contraseña nueva</label>
                            <span class="password-character-count" title="Se necesitan al menos 8 caracteres"
                                >{{ form.password_confirmation.length }} / 8 caracteres</span
                            >
                        </div>
                        <PasswordInput
                            input-id="password_confirmation"
                            v-model="form.password_confirmation"
                            class="password-control w-full"
                            input-class="password-field w-full"
                            :feedback="false"
                            toggle-mask
                            autocomplete="new-password"
                            required
                            aria-required="true"
                        />
                        <div v-if="form.password_confirmation" class="password-strength-space">
                            <div
                                class="password-strength"
                                role="progressbar"
                                aria-label="Fortaleza de la confirmación"
                                :aria-valuenow="confirmationStrength"
                                aria-valuemin="0"
                                aria-valuemax="4"
                            >
                                <span :class="`strength-level-${confirmationStrength}`" />
                            </div>
                        </div>
                    </div>
                    <Button
                        type="submit"
                        label="Guardar contraseña"
                        class="w-full"
                        :disabled="form.processing || !canSubmit"
                    />
                </form>
            </section>
        </div>
    </main>
</template>
