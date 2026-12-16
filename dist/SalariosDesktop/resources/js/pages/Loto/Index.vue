<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Head, Link, router, useForm } from '@inertiajs/vue3';
import Button from 'primevue/button';
import InputNumber from 'primevue/inputnumber';
import Select from 'primevue/select';

interface LotoCombination {
    id: number;
    number_1: number;
    number_2: number;
    number_3: number;
    number_4: number;
    number_5: number;
    number_6: number;
}
interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}
interface UserSummary {
    username: string;
    is_admin: boolean;
    role: string;
    must_change_password: boolean;
}
interface Permissions {
    can_add_loto: boolean;
    can_delete_loto: boolean;
}
const props = defineProps<{
    combinations: Paginator<LotoCombination>;
    combinations_per_page: number;
    matching_combinations: Paginator<LotoCombination> | null;
    search_numbers: number[];
    user: UserSummary;
    permissions: Permissions;
}>();
const canAddCombinations = computed(() => props.permissions.can_add_loto);
const canDeleteCombinations = computed(() => props.permissions.can_delete_loto);
const form = useForm<{ numbers: (number | null)[] }>({ numbers: Array(6).fill(null) });
const searchNumbers = ref<(number | null)[]>(Array(6).fill(null));
const submittedSearchNumbers = computed(() => props.search_numbers);
const pendingDelete = ref<LotoCombination | null>(null);
const deleteError = ref('');
const isDeleting = ref(false);
const inputNotice = ref('');
const searchNotice = ref('');
watch(
    () => props.search_numbers,
    (numbers) => {
        searchNumbers.value = [...numbers, ...Array(Math.max(0, 6 - numbers.length)).fill(null)].slice(0, 6);
    },
    { immediate: true },
);
const hasOutOfRangeNumber = computed(() =>
    form.numbers.some((number) => number !== null && (number < 1 || number > 49)),
);
const hasRepeatedNumbers = computed(() =>
    form.numbers.some((number, index) => number !== null && form.numbers.indexOf(number) !== index),
);
const searchValues = computed(() => submittedSearchNumbers.value.filter((number): number is number => number !== null));
const hasCompleteSearch = computed(() => searchNumbers.value.every((number) => number !== null));
const matchColors = ['#2877d4', '#2188c4', '#1998b1', '#16a58f', '#26ad70', '#43b85b'];

function isRepeated(index: number) {
    const number = form.numbers[index];
    return (
        number !== null && form.numbers.some((candidate, otherIndex) => otherIndex !== index && candidate === number)
    );
}

function addNumber() {
    if (hasOutOfRangeNumber.value || hasRepeatedNumbers.value) return;
    form.post('/loto/combinations', {
        preserveScroll: true,
        onSuccess: () => {
            form.numbers = Array(6).fill(null);
        },
    });
}

function searchCombinations() {
    if (!hasCompleteSearch.value) return;

    const search = searchNumbers.value.filter((number): number is number => number !== null).join(',');
    router.get(
        '/loto',
        { search, page_size: props.combinations_per_page, combinations_page: 1, matches_page: 1 },
        {
            preserveScroll: true,
            preserveState: true,
            replace: true,
        },
    );
}

function changePageSize(pageSize: number) {
    if (pageSize !== 5 && pageSize !== 10) return;

    router.get(
        '/loto',
        {
            search: props.search_numbers.join(','),
            page_size: pageSize,
            combinations_page: 1,
            matches_page: 1,
        },
        {
            preserveScroll: true,
            preserveState: true,
            replace: true,
        },
    );
}

function combinationNumbers(combination: LotoCombination) {
    return [
        combination.number_1,
        combination.number_2,
        combination.number_3,
        combination.number_4,
        combination.number_5,
        combination.number_6,
    ];
}

function requestDelete(combination: LotoCombination) {
    pendingDelete.value = combination;
    deleteError.value = '';
}

function confirmDelete() {
    if (!pendingDelete.value || isDeleting.value) return;
    isDeleting.value = true;

    router.delete(`/loto/combinations/${pendingDelete.value.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            pendingDelete.value = null;
        },
        onError: () => {
            deleteError.value = 'No se pudo eliminar la combinación. Inténtalo de nuevo.';
        },
        onFinish: () => {
            isDeleting.value = false;
        },
    });
}

function updateNumber(index: number, value: number | null) {
    if (value === null || (Number.isInteger(value) && value >= 1 && value <= 49)) {
        form.numbers[index] = value;
        inputNotice.value = '';
    } else {
        inputNotice.value = 'Escribe un número entre 1 y 49.';
    }
}

function allowNumberKey(event: KeyboardEvent) {
    const input = event.target as HTMLInputElement;
    const notice = input.id.startsWith('search-number-') ? searchNotice : inputNotice;
    if (/^\d$/.test(event.key)) {
        const selectedLength = (input.selectionEnd ?? 0) - (input.selectionStart ?? 0);
        if (input.value.length - selectedLength >= 2) {
            event.preventDefault();
            notice.value = 'Máximo 2 dígitos; se descartó el tercero.';
        }
        return;
    }
    if (event.key === 'Backspace' && input.value.length === 1 && (input.selectionStart ?? 1) > 0) {
        const match = input.id.match(/-(\d+)$/);
        const index = match ? Number(match[1]) : -1;
        const values = input.id.startsWith('search-number-') ? searchNumbers.value : form.numbers;
        if (index >= 0) {
            event.preventDefault();
            values[index] = null;
            notice.value = '';
            return;
        }
    }
    if (event.key === 'Backspace' && input.value.length === 0) {
        if (event.repeat) {
            event.preventDefault();
            return;
        }
        const match = input.id.match(/-(\d+)$/);
        const previousIndex = match ? Number(match[1]) - 1 : -1;
        if (previousIndex >= 0) {
            event.preventDefault();
            document.getElementById(input.id.replace(/\d+$/, String(previousIndex)))?.focus();
            notice.value = '';
            return;
        }
    }
    if (
        ['Backspace', 'Delete', 'Tab', 'ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key) ||
        event.ctrlKey ||
        event.metaKey
    ) {
        if (event.key === 'Backspace' || event.key === 'Delete') notice.value = '';
        return;
    }
    event.preventDefault();
}

function allowNumberPaste(event: ClipboardEvent) {
    const text = event.clipboardData?.getData('text') ?? '';
    const input = event.target as HTMLInputElement;
    const notice = input.id.startsWith('search-number-') ? searchNotice : inputNotice;
    const start = input.selectionStart ?? input.value.length;
    const end = input.selectionEnd ?? start;
    const nextValue = `${input.value.slice(0, start)}${text}${input.value.slice(end)}`;
    if (!/^\d{1,2}$/.test(text) || nextValue.length > 2 || Number(nextValue) < 1 || Number(nextValue) > 49) {
        event.preventDefault();
        notice.value =
            nextValue.length > 2 ? 'Máximo 2 dígitos; se descartó el valor pegado.' : 'Escribe un número entre 1 y 49.';
    } else {
        notice.value = '';
    }
}

function updateSearchNumber(index: number, value: number | null) {
    if (value === null || (Number.isInteger(value) && value >= 1 && value <= 49)) {
        searchNumbers.value[index] = value;
        searchNotice.value = '';
    } else {
        searchNotice.value = 'Escribe un número entre 1 y 49.';
    }
}

function matchStyle(number: number) {
    const index = submittedSearchNumbers.value.findIndex((searchNumber) => searchNumber === number);
    return index < 0 ? undefined : { backgroundColor: matchColors[index % matchColors.length], color: '#fff' };
}

function searchInputStyle(index: number) {
    return { borderColor: matchColors[index], boxShadow: `0 0 0 1px ${matchColors[index]}33` };
}
</script>

<template>
    <Head title="Loto | Focus" />
    <main class="pb-10 pt-0 sm:pb-16">
        <div class="mb-8">
            <p class="eyebrow mb-3">TU ESPACIO DE JUEGO</p>
            <h1 class="text-3xl font-semibold tracking-tight">Loto</h1>
            <p class="mt-2 text-sm text-slate-500">Combinaciones de seis números del 1 al 49.</p>
        </div>
        <div class="grid gap-6 md:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
            <div class="grid min-w-0 content-start gap-6">
                <section class="surface min-h-28 w-full min-w-0 rounded-3xl p-4 sm:p-5">
                    <div class="mb-2 flex items-center justify-between gap-3">
                        <h2 class="text-sm font-semibold tracking-tight">Buscar coincidencias</h2>
                        <p class="text-right text-xs text-slate-400">Coincide al menos uno</p>
                    </div>
                    <form class="flex items-end gap-2" @submit.prevent="searchCombinations">
                        <div class="grid min-w-0 flex-1 grid-cols-6 gap-1.5">
                            <InputNumber
                                v-for="(_, index) in searchNumbers"
                                :key="index"
                                :model-value="searchNumbers[index]"
                                :input-id="`search-number-${index}`"
                                class="loto-number-input w-full"
                                input-class="w-full text-center"
                                :input-style="searchInputStyle(index)"
                                :min="1"
                                :max="49"
                                :step="1"
                                :min-fraction-digits="0"
                                :max-fraction-digits="0"
                                :use-grouping="false"
                                :aria-label="`Número de búsqueda ${index + 1}`"
                                placeholder="—"
                                @keydown="allowNumberKey"
                                @paste="allowNumberPaste"
                                @update:model-value="(value) => updateSearchNumber(index, value)"
                            />
                        </div>
                        <Button type="submit" label="Buscar" :disabled="!hasCompleteSearch" />
                    </form>
                    <small v-if="searchNotice" class="field-error mt-1 block" role="status" aria-live="polite">{{
                        searchNotice
                    }}</small>
                </section>
                <section class="surface min-h-64 w-full min-w-0 rounded-3xl p-6 sm:p-8">
                    <div class="mb-4 flex items-center justify-between gap-3">
                        <h2 class="text-lg font-semibold tracking-tight">Resultados</h2>
                        <span v-if="searchValues.length" class="text-xs text-slate-400"
                            >{{ matching_combinations?.total ?? 0 }} coincidencias</span
                        >
                    </div>
                    <div v-if="matching_combinations?.data.length" class="w-full space-y-2">
                        <div
                            v-for="combination in matching_combinations.data"
                            :key="combination.id"
                            class="loto-combination-row w-full"
                        >
                            <div class="loto-combination-values">
                                <span
                                    v-for="number in combinationNumbers(combination)"
                                    :key="`${combination.id}-${number}`"
                                    class="loto-number"
                                    :style="matchStyle(number)"
                                    >{{ number }}</span
                                >
                            </div>
                        </div>
                    </div>
                    <p v-else-if="searchValues.length" class="py-8 text-center text-sm text-slate-500">
                        No hay combinaciones con esos números.
                    </p>
                    <p v-else class="py-8 text-center text-sm text-slate-500">
                        Escribe números arriba para ver coincidencias.
                    </p>
                    <nav
                        v-if="matching_combinations && matching_combinations.last_page > 1"
                        class="loto-pagination"
                        aria-label="Paginacion de coincidencias"
                    >
                        <Link
                            as="button"
                            class="app-link-button loto-page-link"
                            v-if="matching_combinations.prev_page_url"
                            :href="matching_combinations.prev_page_url"
                            preserve-scroll
                            >Anterior</Link
                        >
                        <span
                            >Pagina {{ matching_combinations.current_page }} de
                            {{ matching_combinations.last_page }}</span
                        >
                        <Link
                            as="button"
                            class="app-link-button loto-page-link"
                            v-if="matching_combinations.next_page_url"
                            :href="matching_combinations.next_page_url"
                            preserve-scroll
                            >Siguiente</Link
                        >
                    </nav>
                </section>
            </div>
            <div class="grid min-w-0 content-start gap-6">
                <section v-if="canAddCombinations" class="surface min-h-28 w-full min-w-0 rounded-3xl p-4 sm:p-5">
                    <div class="mb-2 flex items-center justify-between gap-3">
                        <h2 class="text-sm font-semibold tracking-tight">Añadir combinación</h2>
                        <span class="text-xs text-slate-400">Seis números, del 1 al 49</span>
                    </div>
                    <form class="flex flex-wrap items-end gap-2" @submit.prevent="addNumber">
                        <div class="grid min-w-0 flex-1 grid-cols-6 gap-1.5">
                            <InputNumber
                                v-for="(_, index) in form.numbers"
                                :key="index"
                                :model-value="form.numbers[index]"
                                :input-id="`loto-number-${index}`"
                                class="loto-number-input w-full"
                                input-class="w-full text-center"
                                :min="1"
                                :max="49"
                                :step="1"
                                :min-fraction-digits="0"
                                :max-fraction-digits="0"
                                :use-grouping="false"
                                :aria-label="`Número ${index + 1}`"
                                placeholder="—"
                                :invalid="
                                    isRepeated(index) ||
                                    (form.numbers[index] !== null &&
                                        (form.numbers[index]! < 1 || form.numbers[index]! > 49))
                                "
                                @keydown="allowNumberKey"
                                @paste="allowNumberPaste"
                                @update:model-value="(value) => updateNumber(index, value)"
                            />
                        </div>
                        <div class="flex shrink-0 gap-2">
                            <Button
                                type="submit"
                                label="Guardar"
                                :disabled="
                                    form.processing ||
                                    form.numbers.some((number) => number === null) ||
                                    hasOutOfRangeNumber ||
                                    hasRepeatedNumbers
                                "
                            />
                        </div>
                    </form>
                    <small v-if="inputNotice" class="field-error mt-1 block" role="status" aria-live="polite">{{
                        inputNotice
                    }}</small>
                    <small v-if="hasOutOfRangeNumber" class="field-error mt-1 block"
                        >Cada número debe estar entre 1 y 49.</small
                    >
                    <small v-if="hasRepeatedNumbers" class="field-error mt-1 block" role="alert"
                        >No puedes repetir números en la combinación.</small
                    >
                    <small v-if="form.errors.numbers" class="field-error mt-1 block">{{ form.errors.numbers }}</small>
                </section>
                <section class="surface min-h-64 w-full min-w-0 rounded-3xl p-6 sm:p-8">
                    <div class="mb-4 flex flex-wrap items-center justify-between gap-3">
                        <h2 id="saved-combinations-heading" class="text-lg font-semibold tracking-tight">
                            Combinaciones guardadas
                        </h2>
                        <div class="flex items-center gap-3">
                            <span class="text-xs text-slate-400">{{ combinations.total }} en total</span>
                            <label class="flex items-center gap-2 text-xs text-slate-500">
                                <span>Mostrar</span>
                                <Select
                                    input-id="combinations-page-size"
                                    class="app-select loto-page-size"
                                    overlay-class="app-select-overlay"
                                    :model-value="combinations_per_page"
                                    :options="[5, 10]"
                                    aria-label="Combinaciones por página"
                                    @update:model-value="changePageSize"
                                />
                            </label>
                        </div>
                    </div>
                    <div v-if="combinations.data.length" class="w-full">
                        <table class="loto-combinations-table" aria-labelledby="saved-combinations-heading">
                            <caption class="sr-only">
                                Combinaciones guardadas
                            </caption>
                            <thead>
                                <tr>
                                    <th scope="col">Combinación</th>
                                    <th v-if="canDeleteCombinations" scope="col" class="loto-actions-cell">Acciones</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr v-for="combination in combinations.data" :key="combination.id">
                                    <td>
                                        <div class="loto-combination-values">
                                            <span
                                                v-for="number in combinationNumbers(combination)"
                                                :key="number"
                                                class="loto-number"
                                                :style="matchStyle(number)"
                                                >{{ number }}</span
                                            >
                                        </div>
                                    </td>
                                    <td v-if="canDeleteCombinations" class="loto-actions-cell">
                                        <Button
                                            type="button"
                                            icon="pi pi-trash"
                                            aria-label="Eliminar combinación"
                                            severity="danger"
                                            outlined
                                            size="small"
                                            class="loto-delete-combination"
                                            :disabled="form.processing || isDeleting"
                                            @click="requestDelete(combination)"
                                        />
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                    <p v-else class="py-8 text-center text-sm text-slate-500">
                        Todavía no hay combinaciones guardadas.
                    </p>
                    <nav
                        v-if="combinations.last_page > 1"
                        class="loto-pagination"
                        aria-label="Paginacion de combinaciones"
                    >
                        <Link
                            as="button"
                            class="app-link-button loto-page-link"
                            v-if="combinations.prev_page_url"
                            :href="combinations.prev_page_url"
                            preserve-scroll
                            >Anterior</Link
                        >
                        <span>Pagina {{ combinations.current_page }} de {{ combinations.last_page }}</span>
                        <Link
                            as="button"
                            class="app-link-button loto-page-link"
                            v-if="combinations.next_page_url"
                            :href="combinations.next_page_url"
                            preserve-scroll
                            >Siguiente</Link
                        >
                    </nav>
                </section>
            </div>
        </div>
    </main>
    <div
        v-if="pendingDelete"
        class="fixed inset-0 z-[100] grid place-items-center bg-slate-950/45 p-4"
        @click.self="pendingDelete = null"
    >
        <section
            class="surface w-full max-w-xs rounded-2xl p-5 shadow-2xl"
            role="dialog"
            aria-modal="true"
            aria-labelledby="delete-combination-title"
        >
            <div
                class="mb-3 grid h-9 w-9 place-items-center rounded-xl bg-rose-50 text-rose-600 dark:bg-rose-950/40 dark:text-rose-300"
            >
                <i class="pi pi-trash" aria-hidden="true" />
            </div>
            <h2 id="delete-combination-title" class="text-base font-semibold">
                ¿Está seguro de que quiere eliminar esta combinación?
            </h2>
            <p class="mt-2 text-sm font-medium text-slate-500">{{ combinationNumbers(pendingDelete).join(', ') }}</p>
            <p v-if="deleteError" class="field-error mt-3" role="alert">{{ deleteError }}</p>
            <div class="mt-4 flex justify-end gap-2">
                <Button
                    type="button"
                    label="Cancelar"
                    severity="secondary"
                    text
                    :disabled="isDeleting"
                    @click="pendingDelete = null"
                />
                <Button
                    type="button"
                    icon="pi pi-trash"
                    label="Eliminar"
                    aria-label="Confirmar eliminación"
                    severity="danger"
                    :loading="isDeleting"
                    @click="confirmDelete"
                />
            </div>
        </section>
    </div>
</template>
