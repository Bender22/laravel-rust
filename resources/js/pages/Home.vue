<script setup lang="ts">
import { computed } from 'vue';
import { Head, Link } from '@inertiajs/vue3';

interface Task { id: number; title: string; description: string | null; completed: boolean; }
interface UserSummary { username: string; is_admin: boolean; }
const props = defineProps<{ tasks: Task[]; user: UserSummary }>();
const pending = computed(() => props.tasks.filter((task) => !task.completed).length);
const completed = computed(() => props.tasks.length - pending.value);
const recentTasks = computed(() => props.tasks.slice(0, 4));
</script>

<template>
    <Head title="Inicio | Focus" />
    <main class="pb-8 pt-0">
        <div class="mx-auto max-w-5xl">
            <section class="hero home-hero mb-8 overflow-hidden rounded-[2rem] p-8 sm:p-12">
                <div class="relative z-10 max-w-2xl">
                    <div class="eyebrow mb-4"><span class="eyebrow-line" /> TU ESPACIO DE TRABAJO</div>
                    <h1 class="mb-3 text-4xl font-semibold tracking-[-0.045em] sm:text-6xl">Hola, {{ props.user.username }}.</h1>
                    <p class="max-w-lg text-base leading-7 text-slate-300">Un comienzo tranquilo para organizar lo que importa y avanzar a tu ritmo.</p>
                    <Link href="/tasks" class="home-primary-link mt-7 inline-flex items-center gap-2">Ir a mis tareas <i class="pi pi-arrow-right" aria-hidden="true" /></Link>
                </div>
                <div class="hero-orb orb-one" /><div class="hero-orb orb-two" />
            </section>

            <section class="home-stats mb-8" aria-label="Resumen de tareas">
                <article class="surface home-stat-card"><span class="home-stat-icon"><i class="pi pi-list-check" aria-hidden="true" /></span><div><p class="home-stat-value">{{ props.tasks.length }}</p><p class="home-stat-label">Tareas en total</p></div></article>
                <article class="surface home-stat-card"><span class="home-stat-icon"><i class="pi pi-clock" aria-hidden="true" /></span><div><p class="home-stat-value">{{ pending }}</p><p class="home-stat-label">Pendientes</p></div></article>
                <article class="surface home-stat-card"><span class="home-stat-icon"><i class="pi pi-check-circle" aria-hidden="true" /></span><div><p class="home-stat-value">{{ completed }}</p><p class="home-stat-label">Completadas</p></div></article>
            </section>

            <section class="surface home-recent rounded-3xl p-6 sm:p-8">
                <div class="mb-5 flex items-center justify-between gap-4">
                    <div><h2 class="text-lg font-semibold">Actividad reciente</h2><p class="mt-1 text-sm text-slate-500">Tus últimas tareas, siempre a mano.</p></div>
                    <Link href="/tasks" class="home-subtle-link">Ver todo <i class="pi pi-arrow-right" aria-hidden="true" /></Link>
                </div>
                <div v-if="recentTasks.length" class="home-task-list">
                    <div v-for="task in recentTasks" :key="task.id" class="home-task-row">
                        <span class="home-task-status" :class="{ completed: task.completed }"><i :class="task.completed ? 'pi pi-check' : 'pi pi-circle'" aria-hidden="true" /></span>
                        <span class="min-w-0 flex-1 truncate text-sm" :class="task.completed ? 'text-slate-400 line-through' : 'font-medium text-slate-800'">{{ task.title }}</span>
                        <span class="home-task-state">{{ task.completed ? 'Hecha' : 'Pendiente' }}</span>
                    </div>
                </div>
                <div v-else class="home-empty"><span class="home-stat-icon"><i class="pi pi-sparkles" aria-hidden="true" /></span><p class="mt-3 font-medium">Tu lista está lista para empezar</p><p class="mt-1 text-sm text-slate-500">Añade una tarea y aparecerá aquí.</p><Link href="/tasks" class="home-subtle-link mt-4">Crear mi primera tarea <i class="pi pi-arrow-right" aria-hidden="true" /></Link></div>
            </section>
        </div>
    </main>
</template>
