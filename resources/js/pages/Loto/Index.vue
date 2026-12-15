<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import Button from 'primevue/button';
import InputNumber from 'primevue/inputnumber';

interface LotoCombination { id: number; number_1: number; number_2: number; number_3: number; number_4: number; number_5: number; number_6: number; }
const props = defineProps<{ combinations: LotoCombination[] }>();
const form = useForm<{ numbers: (number | null)[] }>({ numbers: Array(6).fill(null) });
const searchNumbers = ref<(number | null)[]>(Array(6).fill(null));
const submittedSearchNumbers = ref<(number | null)[]>(Array(6).fill(null));
const pendingDelete = ref<LotoCombination | null>(null);
const deleteError = ref('');
const isDeleting = ref(false);
const inputNotice = ref('');
const searchNotice = ref('');
const hasOutOfRangeNumber = computed(() => form.numbers.some((number) => number !== null && (number < 1 || number > 49)));
const hasRepeatedNumbers = computed(() => form.numbers.some((number, index) => number !== null && form.numbers.indexOf(number) !== index));
const combinationAlreadyExists = computed(() => {
    if (form.numbers.some((number) => number === null)) return false;
    const candidate = [...form.numbers].sort((a, b) => Number(a) - Number(b)).join(',');
    return props.combinations.some((combination) => combinationNumbers(combination).sort((a, b) => a - b).join(',') === candidate);
});
const searchValues = computed(() => submittedSearchNumbers.value.filter((number): number is number => number !== null));
const matchingCombinations = computed(() => props.combinations.filter((combination) => combinationNumbers(combination).some((number) => searchValues.value.includes(number))));
const matchColors = ['#2877d4', '#2188c4', '#1998b1', '#16a58f', '#26ad70', '#43b85b'];

function isRepeated(index: number) {
    const number = form.numbers[index];
    return number !== null && form.numbers.some((candidate, otherIndex) => otherIndex !== index && candidate === number);
}

function addNumber() {
    if (hasOutOfRangeNumber.value || hasRepeatedNumbers.value || combinationAlreadyExists.value) return;
    form.post('/loto/combinations', {
        preserveScroll: true,
        onSuccess: () => { form.numbers = Array(6).fill(null); },
    });
}

function searchCombinations() {
    submittedSearchNumbers.value = [...searchNumbers.value];
}

function combinationNumbers(combination: LotoCombination) {
    return [combination.number_1, combination.number_2, combination.number_3, combination.number_4, combination.number_5, combination.number_6];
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
        onSuccess: () => { pendingDelete.value = null; },
        onError: () => { deleteError.value = 'No se pudo eliminar la combinación. Inténtalo de nuevo.'; },
        onFinish: () => { isDeleting.value = false; },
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

function allowNumberKey(event: KeyboardEvent, notice = inputNotice) {
    const input = event.target as HTMLInputElement;
    if (/^\d$/.test(event.key)) {
        const selectedLength = (input.selectionEnd ?? 0) - (input.selectionStart ?? 0);
        if (input.value.length - selectedLength >= 2) {
            event.preventDefault();
            notice.value = 'Máximo 2 dígitos; se descartó el tercero.';
        }
        return;
    }
    if (event.key === 'Backspace' && input.value.length === 0) {
        const match = input.id.match(/-(\d+)$/);
        const previousIndex = match ? Number(match[1]) - 1 : -1;
        if (previousIndex >= 0) {
            event.preventDefault();
            const values = input.id.startsWith('search-number-') ? searchNumbers.value : form.numbers;
            values[previousIndex] = null;
            document.getElementById(input.id.replace(/\d+$/, String(previousIndex)))?.focus();
            notice.value = '';
            return;
        }
    }
    if (['Backspace', 'Delete', 'Tab', 'ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key) || event.ctrlKey || event.metaKey) {
        if (event.key === 'Backspace' || event.key === 'Delete') notice.value = '';
        return;
    }
    event.preventDefault();
}

function allowNumberPaste(event: ClipboardEvent, notice = inputNotice) {
    const text = event.clipboardData?.getData('text') ?? '';
    const input = event.target as HTMLInputElement;
    const start = input.selectionStart ?? input.value.length;
    const end = input.selectionEnd ?? start;
    const nextValue = `${input.value.slice(0, start)}${text}${input.value.slice(end)}`;
    if (!/^\d{1,2}$/.test(text) || nextValue.length > 2 || Number(nextValue) < 1 || Number(nextValue) > 49) {
        event.preventDefault();
        notice.value = nextValue.length > 2
            ? 'Máximo 2 dígitos; se descartó el valor pegado.'
            : 'Escribe un número entre 1 y 49.';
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
                        <InputNumber v-for="(_, index) in searchNumbers" :key="index" :model-value="searchNumbers[index]" :input-id="`search-number-${index}`" class="loto-number-input w-full" input-class="w-full text-center" :input-style="searchInputStyle(index)" :min="1" :max="49" :step="1" :min-fraction-digits="0" :max-fraction-digits="0" :use-grouping="false" :aria-label="`Número de búsqueda ${index + 1}`" placeholder="—" @keydown="(event) => allowNumberKey(event, searchNotice)" @paste="(event) => allowNumberPaste(event, searchNotice)" @update:model-value="(value) => updateSearchNumber(index, value)" />
                    </div>
                    <Button type="submit" label="Buscar" size="small" />
                </form>
                <small v-if="searchNotice" class="field-error mt-1 block" role="status" aria-live="polite">{{ searchNotice }}</small>
            </section>
            <section class="surface min-h-64 w-full min-w-0 rounded-3xl p-6 sm:p-8">
                <div class="mb-4 flex items-center justify-between gap-3">
                    <h2 class="text-lg font-semibold tracking-tight">Resultados</h2>
                    <span v-if="searchValues.length" class="text-xs text-slate-400">{{ matchingCombinations.length }} coincidencias</span>
                </div>
                <div v-if="searchValues.length && matchingCombinations.length" class="w-full space-y-2">
                    <div v-for="combination in matchingCombinations" :key="combination.id" class="loto-combination-row w-full">
                        <div class="loto-combination-values">
                            <span v-for="number in combinationNumbers(combination)" :key="`${combination.id}-${number}`" class="loto-number" :style="matchStyle(number)">{{ number }}</span>
                        </div>
                    </div>
                </div>
                <p v-else-if="searchValues.length" class="py-8 text-center text-sm text-slate-500">No hay combinaciones con esos números.</p>
                <p v-else class="py-8 text-center text-sm text-slate-500">Escribe números arriba para ver coincidencias.</p>
            </section>
            </div>
            <div class="grid min-w-0 content-start gap-6">
                <section class="surface min-h-28 w-full min-w-0 rounded-3xl p-4 sm:p-5">
                    <div class="mb-2 flex items-center justify-between gap-3">
                        <h2 class="text-sm font-semibold tracking-tight">Añadir combinación</h2>
                        <span class="text-xs text-slate-400">Seis números, del 1 al 49</span>
                    </div>
                    <form class="flex flex-wrap items-end gap-2" @submit.prevent="addNumber">
                        <div class="grid min-w-0 flex-1 grid-cols-6 gap-1.5">
                            <InputNumber v-for="(_, index) in form.numbers" :key="index" :model-value="form.numbers[index]" :input-id="`loto-number-${index}`" class="loto-number-input w-full" input-class="w-full text-center" :min="1" :max="49" :step="1" :min-fraction-digits="0" :max-fraction-digits="0" :use-grouping="false" :aria-label="`Número ${index + 1}`" placeholder="—" :invalid="isRepeated(index) || (form.numbers[index] !== null && (form.numbers[index]! < 1 || form.numbers[index]! > 49))" @keydown="allowNumberKey" @paste="allowNumberPaste" @update:model-value="(value) => updateNumber(index, value)" />
                        </div>
                        <div class="flex shrink-0 gap-2">
                            <Button type="submit" label="Guardar" :disabled="form.processing || form.numbers.some((number) => number === null) || hasOutOfRangeNumber || hasRepeatedNumbers || combinationAlreadyExists" />
                        </div>
                    </form>
                    <small v-if="inputNotice" class="field-error mt-1 block" role="status" aria-live="polite">{{ inputNotice }}</small>
                    <small v-if="hasOutOfRangeNumber" class="field-error mt-1 block">Cada número debe estar entre 1 y 49.</small>
                    <small v-if="hasRepeatedNumbers" class="field-error mt-1 block" role="alert">No puedes repetir números en la combinación.</small>
                    <small v-if="combinationAlreadyExists" class="field-error mt-1 block" role="alert">Esa combinación existe.</small>
                    <small v-if="form.errors.numbers" class="field-error mt-1 block">{{ form.errors.numbers }}</small>
                </section>
                <section class="surface min-h-64 w-full min-w-0 rounded-3xl p-6 sm:p-8">
                    <h2 class="mb-4 text-lg font-semibold tracking-tight">Combinaciones guardadas</h2>
                    <div v-if="combinations.length" class="w-full space-y-1.5">
                        <div v-for="combination in combinations" :key="combination.id" class="loto-combination-row w-full">
                            <div class="loto-combination-values">
                                <span v-for="number in combinationNumbers(combination)" :key="`${combination.id}-${number}`" class="loto-number">{{ number }}</span>
                            </div>
                            <Button type="button" label="Eliminar" severity="danger" outlined size="small" class="loto-delete-combination" :disabled="form.processing || isDeleting" @click="requestDelete(combination)" />
                        </div>
                    </div>
                    <p v-else class="py-8 text-center text-sm text-slate-500">Todavía no hay combinaciones guardadas.</p>
                </section>
            </div>
        </div>
    </main>
    <div v-if="pendingDelete" class="fixed inset-0 z-[100] grid place-items-center bg-slate-950/45 p-4" @click.self="pendingDelete = null">
        <section class="surface w-full max-w-xs rounded-2xl p-5 shadow-2xl" role="dialog" aria-modal="true" aria-labelledby="delete-combination-title">
            <div class="mb-3 grid h-9 w-9 place-items-center rounded-xl bg-rose-50 text-rose-600 dark:bg-rose-950/40 dark:text-rose-300"><i class="pi pi-trash" aria-hidden="true" /></div>
            <h2 id="delete-combination-title" class="text-base font-semibold">¿Está seguro de que quiere eliminar esta combinación?</h2>
            <p class="mt-2 text-sm font-medium text-slate-500">{{ combinationNumbers(pendingDelete).join(', ') }}</p>
            <p v-if="deleteError" class="field-error mt-3" role="alert">{{ deleteError }}</p>
            <div class="mt-4 flex justify-end gap-2">
                <Button type="button" label="Cancelar" severity="secondary" text :disabled="isDeleting" @click="pendingDelete = null" />
                <Button type="button" label="Eliminar" severity="danger" :loading="isDeleting" @click="confirmDelete" />
            </div>
        </section>
    </div>
</template>
