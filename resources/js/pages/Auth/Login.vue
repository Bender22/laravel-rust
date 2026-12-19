<script setup lang="ts">
import { useForm, Head, Link } from '@inertiajs/vue3';
import Button from 'primevue/button';
import Checkbox from 'primevue/checkbox';
import InputText from 'primevue/inputtext';
import PasswordInput from 'primevue/password';

const form = useForm({ username: '', password: '', remember: true });
</script>

<template>
    <Head title="Iniciar sesión | Focus" />
    <main class="auth-page grid min-h-screen place-items-center px-5 py-12">
        <section class="auth-card surface w-full max-w-md rounded-3xl p-8 sm:p-10">
            <div class="mb-8 flex items-center gap-3">
                <span class="brand-mark">F</span
                ><span class="text-lg font-semibold">focus<span class="text-blue-500">.</span></span>
            </div>
            <p class="eyebrow mb-3">TU ESPACIO DE TRABAJO</p>
            <h1 class="text-3xl font-semibold tracking-tight">Qué bueno verte.</h1>
            <p class="mt-2 text-sm text-slate-500">Inicia sesión para continuar con tus tareas.</p>
            <form class="mt-8 space-y-5" @submit.prevent="form.post('/login')">
                <div>
                    <label class="field-label" for="username">Usuario</label
                    ><InputText
                        id="username"
                        v-model="form.username"
                        class="w-full"
                        autocomplete="username"
                        autofocus
                    /><small v-if="form.errors.username" class="field-error">{{ form.errors.username }}</small>
                </div>
                <div>
                    <label class="field-label" for="password">Contraseña</label
                    ><PasswordInput
                        input-id="password"
                        v-model="form.password"
                        class="password-control w-full"
                        input-class="password-field w-full"
                        :feedback="false"
                        toggle-mask
                        autocomplete="current-password"
                    /><small v-if="form.errors.password" class="field-error">{{ form.errors.password }}</small>
                </div>
                <label class="remember-option" for="remember"
                    ><Checkbox input-id="remember" v-model="form.remember" binary /><span
                        >Mantener la sesi&#243;n iniciada</span
                    ></label
                >
                <Button type="submit" label="Iniciar sesión" class="w-full" :disabled="form.processing" />
            </form>
            <p class="mt-6 text-center text-sm text-slate-500">
                ¿Aún no tienes cuenta?
                <Link href="/register" class="font-semibold text-blue-700 dark:text-blue-300">Crear cuenta</Link>
            </p>
            <p class="mt-6 text-center text-xs text-slate-400">Tus tareas están protegidas con tu cuenta.</p>
        </section>
    </main>
</template>
