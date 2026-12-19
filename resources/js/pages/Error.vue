<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
defineProps<{ status?: number }>();
</script>

<template>
    <Head title="Página no encontrada" />
    <main class="grid min-h-screen place-content-center bg-[#f3f6f5] px-6 text-center text-slate-800">
        <span
            class="mx-auto grid h-14 w-14 place-items-center rounded-2xl bg-emerald-100 text-xl font-bold text-emerald-700"
            >{{ status ?? '!' }}</span
        >
        <h1 class="mt-6 text-3xl font-semibold">No encontramos esa página</h1>
        <p class="mt-2 text-slate-500">Vuelve a tu lista de tareas y sigue con tu día.</p>
        <a href="/" class="mx-auto mt-6 rounded-xl bg-[#173c31] px-5 py-3 text-sm font-medium text-white"
            >Ir a mis tareas</a
        >
    </main>
</template>
