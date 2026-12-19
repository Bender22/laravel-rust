<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import Button from 'primevue/button';
import Select from 'primevue/select';
import ConfirmDeleteModal from '../../components/ConfirmDeleteModal.vue';

interface Entry {
    id: number;
    entry_type: 'income' | 'expense';
    category: string;
    description: string | null;
    amount_cents: number;
    entry_date: string;
}
const props = defineProps<{ entries: Entry[]; today: string }>();
const month = ref(props.today.slice(0, 7));
const year = ref(Number(props.today.slice(0, 4)));
const pendingDelete = ref<Entry | null>(null);
const deleteProcessing = ref(false);
const selectedType = ref<'income' | 'expense'>('expense');
const categories = [
    'Salario',
    'Vivienda',
    'Alimentación',
    'Transporte',
    'Salud',
    'Ocio',
    'Facturas',
    'Compras',
    'Préstamo',
    'Ahorro',
    'Otros',
];
const categoryOptions = categories.map((label) => ({ label, value: label }));
const form = useForm({
    entry_type: 'expense',
    category: 'Alimentación',
    description: '',
    amount: null as number | null,
    entry_date: props.today,
});
const monthEntries = computed(() => props.entries.filter((entry) => entry.entry_date.startsWith(month.value)));
const yearEntries = computed(() => props.entries.filter((entry) => entry.entry_date.startsWith(String(year.value))));
function sum(entries: Entry[], type: string) {
    return entries.filter((entry) => entry.entry_type === type).reduce((total, entry) => total + entry.amount_cents, 0);
}
const monthIncome = computed(() => sum(monthEntries.value, 'income'));
const monthExpenses = computed(() => sum(monthEntries.value, 'expense'));
const yearIncome = computed(() => sum(yearEntries.value, 'income'));
const yearExpenses = computed(() => sum(yearEntries.value, 'expense'));
const byCategory = computed(() =>
    categories
        .map((category) => ({
            category,
            amount: monthEntries.value
                .filter((entry) => entry.entry_type === 'expense' && entry.category === category)
                .reduce((total, entry) => total + entry.amount_cents, 0),
        }))
        .filter((item) => item.amount > 0)
        .sort((a, b) => b.amount - a.amount),
);
const monthLabel = computed(() =>
    new Intl.DateTimeFormat('es-ES', { month: 'long', year: 'numeric' }).format(new Date(`${month.value}-02T12:00:00`)),
);
function money(cents: number) {
    return new Intl.NumberFormat('es-ES', { style: 'currency', currency: 'EUR' }).format(cents / 100);
}
function changeMonth(offset: number) {
    const date = new Date(`${month.value}-02T12:00:00`);
    date.setMonth(date.getMonth() + offset);
    month.value = date.toISOString().slice(0, 7);
}
function submit() {
    form.clearErrors();
    form.transform((data) => ({
        entry_type: selectedType.value,
        category: data.category,
        description: data.description || null,
        amount_cents: Math.round(Number(data.amount) * 100),
        entry_date: data.entry_date,
    })).post('/money/entries', {
        preserveScroll: true,
        onSuccess: () => form.reset('description', 'amount'),
        onError: (errors) => {
            if (errors.amount_cents) form.setError('amount', errors.amount_cents);
        },
    });
}
function remove(entry: Entry) {
    pendingDelete.value = entry;
}
function confirmDelete() {
    if (!pendingDelete.value || deleteProcessing.value) return;
    deleteProcessing.value = true;
    router.delete(`/money/entries/${pendingDelete.value.id}`, {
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
    <Head title="Finanzas | Focus" />
    <main class="pb-10">
        <header class="mb-8 flex flex-wrap items-end justify-between gap-4">
            <div>
                <p class="eyebrow mb-2">TU DINERO, EN PERSPECTIVA</p>
                <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">Control de finanzas</h1>
                <p class="mt-2 text-sm text-slate-500">Ingresos, gastos y ahorro con resumen mensual y anual.</p>
            </div>
            <div class="flex items-center gap-2">
                <Button
                    label="‹"
                    severity="secondary"
                    outlined
                    aria-label="Mes anterior"
                    @click="changeMonth(-1)"
                /><span class="min-w-36 text-center font-medium capitalize">{{ monthLabel }}</span
                ><Button
                    label="›"
                    severity="secondary"
                    outlined
                    aria-label="Mes siguiente"
                    @click="changeMonth(1)"
                /><input
                    v-model.number="year"
                    class="w-24 rounded-xl border border-slate-300 bg-transparent px-3 py-2 text-center dark:border-slate-600"
                    type="number"
                    aria-label="Año"
                />
            </div>
        </header>

        <section class="mb-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <article class="surface rounded-3xl p-5">
                <p class="text-sm text-slate-500">Ingresos · mes</p>
                <p class="mt-3 text-2xl font-semibold">{{ money(monthIncome) }}</p>
            </article>
            <article class="surface rounded-3xl p-5">
                <p class="text-sm text-slate-500">Gastos · mes</p>
                <p class="mt-3 text-2xl font-semibold">{{ money(monthExpenses) }}</p>
            </article>
            <article class="surface rounded-3xl p-5">
                <p class="text-sm text-slate-500">Balance · mes</p>
                <p class="mt-3 text-2xl font-semibold" style="color: var(--app-accent-text)">
                    {{ money(monthIncome - monthExpenses) }}
                </p>
            </article>
            <article class="surface rounded-3xl p-5">
                <p class="text-sm text-slate-500">Balance · {{ year }}</p>
                <p class="mt-3 text-2xl font-semibold" style="color: var(--app-accent-text)">
                    {{ money(yearIncome - yearExpenses) }}
                </p>
                <p class="mt-1 text-xs text-slate-500">
                    {{ money(yearIncome) }} ingresados · {{ money(yearExpenses) }} gastados
                </p>
            </article>
        </section>

        <div class="mb-6 grid gap-6 lg:grid-cols-[minmax(0,1fr)_20rem]">
            <section class="surface rounded-3xl p-6 sm:p-8">
                <p class="eyebrow mb-2">AÑADIR MOVIMIENTO</p>
                <h2 class="mb-5 text-lg font-semibold">Registra un ingreso o gasto</h2>
                <div class="mb-4 flex gap-2">
                    <Button
                        label="Gasto"
                        :severity="selectedType === 'expense' ? 'primary' : 'secondary'"
                        :outlined="selectedType !== 'expense'"
                        @click="selectedType = 'expense'"
                    /><Button
                        label="Ingreso"
                        :severity="selectedType === 'income' ? 'primary' : 'secondary'"
                        :outlined="selectedType !== 'income'"
                        @click="selectedType = 'income'"
                    />
                </div>
                <form class="grid gap-4 sm:grid-cols-2" @submit.prevent="submit">
                    <label class="text-sm"
                        >Importe (€)<input
                            v-model.number="form.amount"
                            class="mt-2 w-full rounded-xl border border-slate-300 bg-transparent px-3 py-3 dark:border-slate-600"
                            type="number"
                            min="0.01"
                            step="0.01"
                            required
                            placeholder="0,00"
                        /><small v-if="form.errors.amount" class="field-error">{{ form.errors.amount }}</small></label
                    >
                    <label class="text-sm"
                        >Categoría<Select
                            v-model="form.category"
                            class="app-control app-select mt-2 w-full"
                            :options="categoryOptions"
                            option-label="label"
                            option-value="value"
                            overlay-class="app-select-overlay"
                        /><small v-if="form.errors.category" class="field-error">{{
                            form.errors.category
                        }}</small></label
                    >
                    <label class="text-sm"
                        >Fecha<input
                            v-model="form.entry_date"
                            class="mt-2 w-full rounded-xl border border-slate-300 bg-transparent px-3 py-3 dark:border-slate-600"
                            type="date"
                            required
                        /><small v-if="form.errors.entry_date" class="field-error">{{
                            form.errors.entry_date
                        }}</small></label
                    >
                    <label class="text-sm"
                        >Concepto<input
                            v-model="form.description"
                            class="mt-2 w-full rounded-xl border border-slate-300 bg-transparent px-3 py-3 dark:border-slate-600"
                            maxlength="255"
                            placeholder="Alquiler, nómina…"
                    /></label>
                    <Button
                        class="sm:col-span-2 sm:justify-self-start"
                        type="submit"
                        label="Guardar movimiento"
                        icon="pi pi-plus"
                        :loading="form.processing"
                    />
                </form>
            </section>
            <section class="surface rounded-3xl p-6 sm:p-7">
                <p class="eyebrow mb-2">GASTOS DEL MES</p>
                <h2 class="mb-5 text-lg font-semibold">Por categoría</h2>
                <div v-if="byCategory.length" class="space-y-4">
                    <div v-for="item in byCategory" :key="item.category">
                        <div class="mb-1 flex justify-between text-sm">
                            <span>{{ item.category }}</span><strong>{{ money(item.amount) }}</strong>
                        </div>
                        <div class="h-2 overflow-hidden rounded-full bg-slate-200 dark:bg-slate-700">
                            <div
                                class="h-full rounded-full"
                                style="background: var(--app-accent)"
                                :style="{ width: `${Math.max(4, (item.amount / monthExpenses) * 100)}%` }"
                            />
                        </div>
                    </div>
                </div>
                <p v-else class="text-sm text-slate-500">Aún no hay gastos este mes.</p>
            </section>
        </div>

        <section class="surface overflow-hidden rounded-3xl">
            <div
                class="flex flex-wrap items-end justify-between gap-2 border-b border-slate-200 px-6 py-5 dark:border-slate-700"
            >
                <div>
                    <p class="eyebrow mb-1">MOVIMIENTOS</p>
                    <h2 class="text-lg font-semibold capitalize">{{ monthLabel }}</h2>
                </div>
                <p class="text-sm text-slate-500">{{ monthEntries.length }} registros</p>
            </div>
            <div v-if="monthEntries.length" class="divide-y divide-slate-100 dark:divide-slate-700">
                <article
                    v-for="entry in monthEntries"
                    :key="entry.id"
                    class="flex flex-wrap items-center justify-between gap-3 px-6 py-4"
                >
                    <div class="flex min-w-0 items-center gap-3">
                        <span
                            class="grid size-10 shrink-0 place-items-center rounded-2xl"
                            style="background: var(--app-accent-soft); color: var(--app-accent-text)"
                            ><i
                                :class="
                                    entry.entry_type === 'income' ? 'pi pi-arrow-down-left' : 'pi pi-arrow-up-right'
                                "
                        /></span>
                        <div class="min-w-0">
                            <p class="truncate font-medium">{{ entry.description || entry.category }}</p>
                            <p class="text-xs text-slate-500">{{ entry.entry_date }} · {{ entry.category }}</p>
                        </div>
                    </div>
                    <div class="flex items-center gap-3">
                        <strong
                            :style="{
                                color: entry.entry_type === 'income' ? 'var(--app-accent-text)' : 'var(--app-muted)',
                            }"
                            >{{ entry.entry_type === 'income' ? '+' : '−' }}{{ money(entry.amount_cents) }}</strong
                        ><Button
                            icon="pi pi-trash"
                            severity="secondary"
                            text
                            rounded
                            aria-label="Eliminar movimiento"
                            @click="remove(entry)"
                        />
                    </div>
                </article>
            </div>
            <p v-else class="px-6 py-12 text-center text-sm text-slate-500">
                Sin movimientos en este mes. Añade tu primer ingreso o gasto arriba.
            </p>
            <footer class="border-t border-slate-200 px-6 py-4 text-xs leading-5 text-slate-500 dark:border-slate-700">
                Los importes se guardan en euros. El resumen anual suma todos los movimientos registrados durante el año
                seleccionado.
            </footer>
        </section>
    </main>
    <ConfirmDeleteModal
        :open="pendingDelete !== null"
        title="¿Eliminar este movimiento?"
        :details="
            pendingDelete
                ? `${pendingDelete.description || pendingDelete.category} · ${pendingDelete.entry_date} · ${money(pendingDelete.amount_cents)}`
                : ''
        "
        :processing="deleteProcessing"
        @close="pendingDelete = null"
        @confirm="confirmDelete"
    />
</template>
