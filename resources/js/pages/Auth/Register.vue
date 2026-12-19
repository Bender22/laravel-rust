<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';
import Button from 'primevue/button';
import InputText from 'primevue/inputtext';
import PasswordInput from 'primevue/password';

const form = useForm({ username: '', name: '', email: '', password: '', password_confirmation: '' });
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
const canSubmit = computed(() => form.password.length >= 8 && confirmationMatches.value);
</script>

<template>
    <Head title="Crear cuenta | Focus" />
    <main class="auth-page grid min-h-screen place-items-center px-5 py-12">
        <section class="auth-card surface w-full max-w-md rounded-3xl p-8 sm:p-10">
            <div class="mb-8 flex items-center gap-3">
                <span class="brand-mark">F</span
                ><span class="text-lg font-semibold">focus<span class="text-blue-500">.</span></span>
            </div>
            <p class="eyebrow mb-3">EMPIEZA CON FOCUS</p>
            <h1 class="text-3xl font-semibold tracking-tight">Crea tu cuenta.</h1>
            <p class="mt-2 text-sm text-slate-500">Regístrate para organizar tus tareas.</p>
            <form class="mt-8 space-y-5" @submit.prevent="form.post('/register')">
                <div>
                    <label class="field-label" for="username"
                        >Usuario <span class="required-mark" aria-hidden="true">*</span></label
                    ><InputText
                        id="username"
                        v-model="form.username"
                        class="w-full"
                        autocomplete="username"
                        autofocus
                        required
                        aria-required="true"
                    /><small v-if="form.errors.username" class="field-error">{{ form.errors.username }}</small>
                </div>
                <div>
                    <label class="field-label" for="name"
                        >Nombre <span class="required-mark" aria-hidden="true">*</span></label
                    ><InputText
                        id="name"
                        v-model="form.name"
                        class="w-full"
                        autocomplete="name"
                        required
                        aria-required="true"
                    /><small v-if="form.errors.name" class="field-error">{{ form.errors.name }}</small>
                </div>
                <div>
                    <label class="field-label" for="email"
                        >Correo electrónico <span class="required-mark" aria-hidden="true">*</span></label
                    ><InputText
                        id="email"
                        v-model="form.email"
                        class="w-full"
                        type="email"
                        autocomplete="email"
                        required
                        aria-required="true"
                    /><small v-if="form.errors.email" class="field-error">{{ form.errors.email }}</small>
                </div>
                <div
                    class="password-field-group"
                    :class="{ 'password-match': confirmationMatches, 'password-mismatch': confirmationMismatch }"
                >
                    <div class="password-label-row">
                        <label class="field-label" for="password">Contraseña</label
                        ><span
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
                    />
                    <div v-if="form.password" class="password-strength-space">
                        <div
                            class="password-strength"
                            role="progressbar"
                            aria-label="Fortaleza de la contraseña"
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
                    :class="{ 'password-match': confirmationMatches, 'password-mismatch': confirmationMismatch }"
                >
                    <div class="password-label-row">
                        <label class="field-label" for="password-confirmation">Confirmar contraseña</label
                        ><span class="password-character-count" title="Se necesitan al menos 8 caracteres"
                            >{{ form.password_confirmation.length }} / 8 caracteres</span
                        >
                    </div>
                    <PasswordInput
                        input-id="password-confirmation"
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
                <Button type="submit" label="Crear cuenta" class="w-full" :disabled="form.processing || !canSubmit" />
            </form>
            <p class="mt-6 text-center text-sm text-slate-500">
                ¿Ya tienes cuenta?
                <Link href="/login" class="font-semibold text-blue-700 dark:text-blue-300">Inicia sesión</Link>
            </p>
        </section>
    </main>
</template>
