<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import Button from 'primevue/button';
import Select from 'primevue/select';

const props = defineProps<{ activeDatabase: string; pendingDatabase: string }>();
const form = useForm({ driver: props.pendingDatabase });
const databaseDrivers = [
    { label: 'PostgreSQL', value: 'postgres' },
    { label: 'SQLite', value: 'sqlite' },
    { label: 'MongoDB · no compatible', value: 'mongodb', disabled: true },
];
</script>

<template>
    <Head title="Ajustes | Focus" />
    <main class="auth-page min-h-[calc(100vh-160px)] pb-12 pt-0">
        <div class="mx-auto w-full max-w-3xl">
            <header class="mb-7 flex items-center gap-4">
                <span class="form-icon"><i class="pi pi-cog" aria-hidden="true" /></span>
                <div>
                    <p class="eyebrow mb-2">ADMINISTRACIÓN</p>
                    <h1 class="text-3xl font-semibold tracking-tight">Ajustes</h1>
                    <p class="mt-2 text-sm text-slate-500">Configuración de la aplicación.</p>
                </div>
            </header>

            <section class="surface rounded-3xl p-6 sm:p-8">
                <div class="mb-6">
                    <h2 class="text-xl font-semibold">Base de datos</h2>
                    <p class="mt-1 text-sm leading-6 text-slate-500">
                        Elige el motor que se utilizará en el próximo inicio.
                    </p>
                </div>
                <div
                    class="database-engine-card mb-5 rounded-2xl px-4 py-3"
                >
                    <p class="text-xs font-medium text-slate-500">Motor en uso</p>
                    <p class="mt-1 font-semibold">{{ props.activeDatabase === 'sqlite' ? 'SQLite' : 'PostgreSQL' }}</p>
                </div>
                <form class="space-y-5" @submit.prevent="form.put('/settings/database')">
                    <div class="app-field">
                        <label class="app-label" for="database-driver">Motor para el próximo inicio</label>
                        <Select
                            input-id="database-driver"
                            v-model="form.driver"
                            :options="databaseDrivers"
                            option-label="label"
                            option-value="value"
                            option-disabled="disabled"
                            class="app-control app-select"
                            overlay-class="app-select-overlay"
                        />
                    </div>
                    <div
                        class="rounded-xl border border-amber-200 bg-amber-50 px-4 py-3 text-sm leading-6 text-amber-900 dark:border-amber-900/70 dark:bg-amber-950/40 dark:text-amber-200"
                    >
                        El cambio requiere reiniciar el servidor y preparar el esquema de la base elegida. Los datos no
                        se copian entre motores; conserva la base actual hasta migrarlos. MongoDB no está disponible en
                        Laravel for Rust 0.3: el ORM, las sesiones y las migraciones de esta app usan SQL.
                    </div>
                    <p v-if="form.errors.driver" class="field-error">{{ form.errors.driver }}</p>
                    <Button type="submit" label="Guardar motor" :disabled="form.processing" />
                </form>
            </section>
        </div>
    </main>
</template>
