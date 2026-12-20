<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import Button from 'primevue/button';
import Checkbox from 'primevue/checkbox';
import InputText from 'primevue/inputtext';
import Textarea from 'primevue/textarea';
import ConfirmDeleteModal from '../../components/ConfirmDeleteModal.vue';

interface Task {
    id: number;
    title: string;
    description: string | null;
    completed: boolean;
}
interface UserSummary {
    username: string;
    is_admin: boolean;
}
const props = defineProps<{ tasks: Task[]; user: UserSummary }>();
const form = useForm({ title: '', description: '' });
const pendingDelete = ref<Task | null>(null);
const deleteProcessing = ref(false);
const filter = ref<'all' | 'open' | 'done'>('all');
const filters = [
    ['all', 'Todas'],
    ['open', 'Pendientes'],
    ['done', 'Hechas'],
] as const;
const visibleTasks = computed(() =>
    props.tasks.filter(
        (task) => filter.value === 'all' || (filter.value === 'done' ? task.completed : !task.completed),
    ),
);
const remaining = computed(() => props.tasks.filter((task) => !task.completed).length);

function addTask() {
    form.post('/tasks', { preserveScroll: true, onSuccess: () => form.reset() });
}
function updateTask(task: Task, completed: boolean) {
    router.put(
        `/tasks/${task.id}`,
        { title: task.title, description: task.description ?? '', completed },
        { preserveScroll: true },
    );
}
function removeTask(task: Task) {
    pendingDelete.value = task;
}
function confirmDeleteTask() {
    if (!pendingDelete.value || deleteProcessing.value) return;
    deleteProcessing.value = true;
    router.delete(`/tasks/${pendingDelete.value.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            pendingDelete.value = null;
        },
        onFinish: () => {
            deleteProcessing.value = false;
        },
    });
}
</script>

<template>
    <Head title="Tareas | Focus" />
    <main class="pb-10 pt-0 sm:pb-16">
        <div class="mx-auto max-w-5xl">
            <section class="hero mb-10 overflow-hidden rounded-[2rem] p-8 sm:p-12">
                <div class="relative z-10 max-w-2xl">
                    <div class="eyebrow mb-4"><span class="eyebrow-line"></span> UN PASO A LA VEZ</div>
                    <h1 class="mb-4 text-4xl font-semibold tracking-[-0.045em] sm:text-6xl">
                        Haz espacio para<br /><span class="text-sky-200">lo que importa.</span>
                    </h1>
                    <p class="max-w-lg text-base leading-7 text-slate-300">
                        Una lista clara para tus ideas. Organiza el día, avanza a tu ritmo y celebra cada pequeño logro.
                    </p>
                    <div class="mt-8 flex items-center gap-3">
                        <span class="progress-ring"
                            >{{ props.tasks.length - remaining }}<small>/{{ props.tasks.length }}</small></span
                        ><span class="text-sm text-slate-300">tareas completadas</span>
                    </div>
                </div>
                <div class="hero-orb orb-one"></div>
                <div class="hero-orb orb-two"></div>
            </section>
            <div class="grid gap-8 lg:grid-cols-[minmax(0,1fr)_320px]">
                <section class="surface rounded-3xl p-6 sm:p-8">
                    <div class="mb-6 flex flex-wrap items-center justify-between gap-4">
                        <div>
                            <h2 class="text-xl font-semibold tracking-tight">Tu lista</h2>
                            <p class="mt-1 text-sm text-slate-500">
                                {{ remaining }} pendientes · {{ props.tasks.length }} en total
                            </p>
                        </div>
                        <div class="filter-group" aria-label="Filtrar tareas">
                            <Button
                                type="button"
                                :severity="filter === item[0] ? 'primary' : 'secondary'"
                                text
                                size="small"
                                v-for="item in filters"
                                :key="item[0]"
                                class="filter-button"
                                :class="{ active: filter === item[0] }"
                                @click="filter = item[0]"
                                >{{ item[1] }}</Button
                            >
                        </div>
                    </div>
                    <div v-if="visibleTasks.length" class="divide-y divide-slate-100">
                        <article v-for="task in visibleTasks" :key="task.id" class="task-row group">
                            <Checkbox
                                :model-value="task.completed"
                                binary
                                :input-id="`task-${task.id}`"
                                @update:model-value="(value) => updateTask(task, Boolean(value))"
                            />
                            <label :for="`task-${task.id}`" class="min-w-0 flex-1 cursor-pointer"
                                ><span
                                    class="block truncate text-[15px] font-medium"
                                    :class="task.completed ? 'text-slate-400 line-through' : 'text-slate-800'"
                                    >{{ task.title }}</span
                                ><span v-if="task.description" class="mt-1 block truncate text-sm text-slate-500">{{
                                    task.description
                                }}</span></label
                            >
                            <Button
                                type="button"
                                severity="danger"
                                text
                                size="small"
                                class="delete-button opacity-0 transition group-hover:opacity-100 focus:opacity-100"
                                :aria-label="`Eliminar ${task.title}`"
                                @click="removeTask(task)"
                                >×</Button
                            >
                        </article>
                    </div>
                    <div v-else class="empty-state">
                        <span class="empty-icon">✓</span>
                        <p class="font-medium text-slate-700">
                            {{
                                filter === 'done'
                                    ? 'Aún no has terminado tareas'
                                    : filter === 'open'
                                      ? 'Todo al día'
                                      : 'Empieza con una tarea pequeña'
                            }}
                        </p>
                        <p class="mt-1 text-sm text-slate-500">
                            {{
                                filter === 'all'
                                    ? 'Añade tu primera tarea y empieza a avanzar.'
                                    : 'Prueba otro filtro para ver tu lista.'
                            }}
                        </p>
                    </div>
                </section>
                <aside class="space-y-5">
                    <section class="surface rounded-3xl p-6">
                        <div class="mb-5">
                            <span class="form-icon">＋</span>
                            <h2 class="mt-4 text-lg font-semibold tracking-tight">Nueva tarea</h2>
                            <p class="mt-1 text-sm text-slate-500">Saca esa idea de tu cabeza.</p>
                        </div>
                        <form class="space-y-4" @submit.prevent="addTask">
                            <div>
                                <label class="field-label" for="title">¿Qué necesitas hacer?</label
                                ><InputText
                                    id="title"
                                    v-model="form.title"
                                    class="w-full"
                                    placeholder="Ej. Preparar la presentación"
                                    maxlength="160"
                                /><small v-if="form.errors.title" class="field-error">{{ form.errors.title }}</small>
                            </div>
                            <div>
                                <label class="field-label" for="description"
                                    >Detalles <span class="font-normal text-slate-400">· opcional</span></label
                                ><Textarea
                                    id="description"
                                    v-model="form.description"
                                    class="w-full"
                                    rows="3"
                                    placeholder="Añade un poco de contexto..."
                                    maxlength="2000"
                                /><small v-if="form.errors.description" class="field-error">{{
                                    form.errors.description
                                }}</small>
                            </div>
                            <Button
                                type="submit"
                                label="Añadir a mi lista"
                                class="w-full"
                                :disabled="form.processing || !form.title.trim()"
                            />
                        </form>
                    </section>
                    <section class="tip-card rounded-3xl p-6">
                        <span class="tip-spark">✦</span>
                        <p class="mt-4 text-sm font-semibold text-slate-800">Un consejo para hoy</p>
                        <p class="mt-2 text-sm leading-6 text-slate-600">
                            Divide las tareas grandes en pasos pequeños. Cada paso cuenta como progreso.
                        </p>
                    </section>
                </aside>
            </div>
            <footer class="py-8 text-center text-xs text-slate-400">Hecho para enfocarte en lo que importa.</footer>
        </div>
    </main>
    <ConfirmDeleteModal
        :open="pendingDelete !== null"
        title="¿Eliminar esta tarea?"
        :details="pendingDelete?.title ?? ''"
        :processing="deleteProcessing"
        @close="pendingDelete = null"
        @confirm="confirmDeleteTask"
    />
</template>
