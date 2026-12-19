<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

interface UserSummary {
    username: string;
    is_admin: boolean;
    role: string;
    must_change_password: boolean;
}
const props = defineProps<{ user: UserSummary }>();
</script>

<template>
    <Head title="Inicio | Focus" />
    <main class="pb-8 pt-0">
        <div class="mx-auto max-w-5xl">
            <section class="hero home-hero mb-8 overflow-hidden rounded-[2rem] p-8 sm:p-12">
                <div class="relative z-10 max-w-2xl">
                    <div class="eyebrow mb-4"><span class="eyebrow-line" /> TU ESPACIO PERSONAL</div>
                    <h1 class="mb-3 text-4xl font-semibold tracking-[-0.045em] sm:text-6xl">
                        Hola, {{ props.user.username }}.
                    </h1>
                    <p class="max-w-lg text-base leading-7 text-slate-300">
                        Un espacio tranquilo para enfocarte y explorar tus combinaciones.
                    </p>
                    <Link href="/loto" class="home-primary-link mt-7 inline-flex items-center gap-2"
                        >Abrir Loto <i class="pi pi-arrow-right" aria-hidden="true"
                    /></Link>
                </div>
                <div class="hero-orb orb-one" />
                <div class="hero-orb orb-two" />
            </section>
        </div>
    </main>
</template>
