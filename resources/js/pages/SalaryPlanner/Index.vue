<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import Button from 'primevue/button';
import DatePicker from 'primevue/datepicker';

interface SalarySettings {
    hourly_rate_cents: number;
    overtime_rate_cents: number;
    holiday_rate_cents: number;
    holiday_overtime_rate_cents: number;
    regular_daily_minutes: number;
}
interface WorkDay {
    id: number;
    work_date: string;
    worked_minutes: number;
    started_at_minute: number | null;
    ended_at_minute: number | null;
    is_holiday: boolean;
}
const props = defineProps<{ settings: SalarySettings; work_days: WorkDay[]; today: string }>();

const settingsForm = useForm({ ...props.settings });
const dayForm = useForm({
    work_date: props.today,
    entry_mode: 'hours',
    worked_minutes: 0,
    started_at_minute: null as number | null,
    ended_at_minute: null as number | null,
    is_holiday: false,
});
const entryMode = ref<'hours' | 'times'>('hours');
const editingDay = ref<number | null>(null);
const pendingDelete = ref<WorkDay | null>(null);
const monthInput = ref(props.today.slice(0, 7));
const selectedMonth = computed(() => monthInput.value || props.today.slice(0, 7));

function localDate(date: Date) {
    return [
        date.getFullYear(),
        String(date.getMonth() + 1).padStart(2, '0'),
        String(date.getDate()).padStart(2, '0'),
    ].join('-');
}

const workDate = computed({
    get: () => new Date(dayForm.work_date + 'T12:00:00'),
    set: (date: Date | null) => {
        if (date) dayForm.work_date = localDate(date);
    },
});
const reportMonth = computed({
    get: () => new Date(selectedMonth.value + '-01T12:00:00'),
    set: (date: Date | null) => {
        if (date) monthInput.value = localDate(date).slice(0, 7);
    },
});

function shiftMonth(offset: number) {
    const date = new Date(reportMonth.value);
    date.setMonth(date.getMonth() + offset);
    reportMonth.value = date;
}

const hourlyRate = computed({
    get: () => settingsForm.hourly_rate_cents / 100,
    set: (value: number | null) => {
        settingsForm.hourly_rate_cents = Math.round((Number(value) || 0) * 100);
    },
});
const overtimeRate = computed({
    get: () => settingsForm.overtime_rate_cents / 100,
    set: (value: number | null) => {
        settingsForm.overtime_rate_cents = Math.round((Number(value) || 0) * 100);
    },
});
const holidayRate = computed({
    get: () => settingsForm.holiday_rate_cents / 100,
    set: (value: number | null) => {
        settingsForm.holiday_rate_cents = Math.round((Number(value) || 0) * 100);
    },
});
const holidayOvertimeRate = computed({
    get: () => settingsForm.holiday_overtime_rate_cents / 100,
    set: (value: number | null) => {
        settingsForm.holiday_overtime_rate_cents = Math.round((Number(value) || 0) * 100);
    },
});
const regularDailyHours = computed({
    get: () => settingsForm.regular_daily_minutes / 60,
    set: (value: number | null) => {
        settingsForm.regular_daily_minutes = Math.round((Number(value) || 0) * 60);
    },
});
const workedHours = computed({
    get: () => dayForm.worked_minutes / 60,
    set: (value: number | null) => {
        dayForm.worked_minutes = Math.round((Number(value) || 0) * 60);
    },
});

function formatTime(minutes: number | null) {
    if (minutes === null) return '';
    return String(Math.floor(minutes / 60)).padStart(2, '0') + ':' + String(minutes % 60).padStart(2, '0');
}

function dateFromMinutes(minutes: number | null) {
    if (minutes === null) return null;
    const date = new Date();
    date.setHours(Math.floor(minutes / 60), minutes % 60, 0, 0);
    return date;
}

const startTime = computed({
    get: () => dateFromMinutes(dayForm.started_at_minute),
    set: (value: Date | null) => {
        dayForm.started_at_minute = value ? value.getHours() * 60 + value.getMinutes() : null;
    },
});
const endTime = computed({
    get: () => dateFromMinutes(dayForm.ended_at_minute),
    set: (value: Date | null) => {
        dayForm.ended_at_minute = value ? value.getHours() * 60 + value.getMinutes() : null;
    },
});
const previewMinutes = computed(() => {
    if (entryMode.value === 'hours') return dayForm.worked_minutes;
    const start = dayForm.started_at_minute;
    const end = dayForm.ended_at_minute;
    if (start === null || end === null || start === end) return 0;
    return end > start ? end - start : 1440 - start + end;
});
const previewOvertimeMinutes = computed(() => Math.max(0, previewMinutes.value - settingsForm.regular_daily_minutes));
const previewPayCents = computed(() => {
    const regularRate = dayForm.is_holiday ? settingsForm.holiday_rate_cents : settingsForm.hourly_rate_cents;
    const extraRate = dayForm.is_holiday ? settingsForm.holiday_overtime_rate_cents : settingsForm.overtime_rate_cents;
    const regular = previewMinutes.value - previewOvertimeMinutes.value;
    return Math.round((regular * regularRate + previewOvertimeMinutes.value * extraRate) / 60);
});

const selectedYear = computed(() => selectedMonth.value.slice(0, 4));
const monthDays = computed(() => props.work_days.filter((day) => day.work_date.startsWith(selectedMonth.value)));
const yearDays = computed(() => props.work_days.filter((day) => day.work_date.startsWith(`${selectedYear.value}-`)));

function overtimeMinutes(day: WorkDay) {
    return Math.max(0, day.worked_minutes - settingsForm.regular_daily_minutes);
}

function regularMinutes(day: WorkDay) {
    return Math.min(day.worked_minutes, settingsForm.regular_daily_minutes);
}

function payFor(day: WorkDay) {
    const regularRate = day.is_holiday ? settingsForm.holiday_rate_cents : settingsForm.hourly_rate_cents;
    const extraRate = day.is_holiday ? settingsForm.holiday_overtime_rate_cents : settingsForm.overtime_rate_cents;
    return Math.round((regularMinutes(day) * regularRate + overtimeMinutes(day) * extraRate) / 60);
}

function totals(days: WorkDay[]) {
    return days.reduce(
        (total, day) => ({
            minutes: total.minutes + day.worked_minutes,
            overtime: total.overtime + overtimeMinutes(day),
            holidayMinutes: total.holidayMinutes + (day.is_holiday ? day.worked_minutes : 0),
            payCents: total.payCents + payFor(day),
        }),
        { minutes: 0, overtime: 0, holidayMinutes: 0, payCents: 0 },
    );
}

const monthTotals = computed(() => totals(monthDays.value));
const yearTotals = computed(() => totals(yearDays.value));
const monthlyReport = computed(() =>
    Array.from({ length: 12 }, (_, index) => {
        const month = selectedYear.value + '-' + String(index + 1).padStart(2, '0');
        const days = yearDays.value.filter((day) => day.work_date.startsWith(month));
        return { month, ...totals(days) };
    }),
);
const money = new Intl.NumberFormat('es-ES', { style: 'currency', currency: 'EUR' });

function formatMoney(cents: number) {
    return money.format(cents / 100);
}

function formatHours(minutes: number) {
    return `${(minutes / 60).toLocaleString('es-ES', { maximumFractionDigits: 2 })} h`;
}

function saveSettings() {
    settingsForm.put('/salary-planner/settings', { preserveScroll: true });
}

function saveDay() {
    dayForm.entry_mode = entryMode.value;
    const options = {
        preserveScroll: true,
        onSuccess: () => {
            monthInput.value = dayForm.work_date.slice(0, 7);
            editingDay.value = null;
            dayForm.reset();
            entryMode.value = 'hours';
            dayForm.work_date = props.today;
            dayForm.is_holiday = false;
        },
    };
    if (editingDay.value !== null) {
        dayForm.put(`/salary-planner/work-days/${editingDay.value}`, options);
    } else {
        dayForm.post('/salary-planner/work-days', options);
    }
}

function editDay(day: WorkDay) {
    editingDay.value = day.id;
    dayForm.work_date = day.work_date;
    dayForm.worked_minutes = day.worked_minutes;
    dayForm.started_at_minute = day.started_at_minute;
    dayForm.ended_at_minute = day.ended_at_minute;
    entryMode.value = day.started_at_minute !== null && day.ended_at_minute !== null ? 'times' : 'hours';
    dayForm.is_holiday = day.is_holiday;
    dayForm.clearErrors();
}

function cancelEdit() {
    editingDay.value = null;
    dayForm.reset();
    entryMode.value = 'hours';
    dayForm.work_date = props.today;
    dayForm.is_holiday = false;
    dayForm.clearErrors();
}

function confirmDelete() {
    if (!pendingDelete.value) return;
    router.delete(`/salary-planner/work-days/${pendingDelete.value.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            pendingDelete.value = null;
        },
    });
}

function exportPdf() {
    window.print();
}
</script>

<template>
    <Head title="Planificador salarial | Focus" />
    <main class="salary-print-root pb-12 pt-0">
        <div class="mb-7 flex flex-wrap items-end justify-between gap-4">
            <div>
                <p class="eyebrow mb-3">ORGANIZA TUS JORNADAS</p>
                <h1 class="text-3xl font-semibold tracking-tight">Planificador salarial</h1>
                <p class="mt-2 text-sm text-slate-500">Registra tus horas y consulta una estimación de tus ingresos.</p>
            </div>
            <Button
                class="salary-no-print"
                type="button"
                label="Exportar PDF"
                icon="pi pi-file-pdf"
                severity="primary"
                @click="exportPdf"
            />
        </div>

        <section class="surface salary-no-print mb-6 rounded-3xl p-6 sm:p-8">
            <div class="mb-5">
                <h2 class="text-lg font-semibold">Tarifas y jornada ordinaria</h2>
                <p class="mt-1 text-sm text-slate-500">
                    Configura importes brutos por hora y el límite diario antes de contar horas extra.
                </p>
            </div>
            <form class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3" @submit.prevent="saveSettings">
                <label class="salary-field"
                    >Hora ordinaria (€)<input
                        v-model.number="hourlyRate"
                        class="app-control salary-input"
                        type="number"
                        min="0"
                        step="0.01"
                        required
                /></label>
                <label class="salary-field"
                    >Hora extra (€)<input
                        v-model.number="overtimeRate"
                        class="app-control salary-input"
                        type="number"
                        min="0"
                        step="0.01"
                        required
                /></label>
                <label class="salary-field"
                    >Hora en festivo (€)<input
                        v-model.number="holidayRate"
                        class="app-control salary-input"
                        type="number"
                        min="0"
                        step="0.01"
                        required
                /></label>
                <label class="salary-field"
                    >Hora extra en festivo (€)<input
                        v-model.number="holidayOvertimeRate"
                        class="app-control salary-input"
                        type="number"
                        min="0"
                        step="0.01"
                        required
                /></label>
                <label class="salary-field"
                    >Horas ordinarias al día<input
                        v-model.number="regularDailyHours"
                        class="app-control salary-input"
                        type="number"
                        min="0.25"
                        max="24"
                        step="0.25"
                        required
                /></label>
                <div class="flex items-end">
                    <Button type="submit" label="Guardar tarifas" :loading="settingsForm.processing" />
                </div>
                <small
                    v-if="
                        settingsForm.errors.hourly_rate_cents ||
                        settingsForm.errors.overtime_rate_cents ||
                        settingsForm.errors.holiday_rate_cents ||
                        settingsForm.errors.holiday_overtime_rate_cents ||
                        settingsForm.errors.regular_daily_minutes
                    "
                    class="field-error sm:col-span-2 lg:col-span-3"
                    >Revisa las tarifas y las horas ordinarias indicadas.</small
                >
            </form>
        </section>

        <section class="surface salary-no-print mb-6 rounded-3xl p-6 sm:p-8">
            <div class="mb-5 flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h2 class="text-lg font-semibold">Jornada diaria</h2>
                    <p class="mt-1 text-sm text-slate-500">Marca los festivos manualmente para aplicar sus tarifas.</p>
                </div>
                <div class="flex flex-wrap items-center justify-end gap-3">
                    <span
                        v-if="editingDay !== null"
                        class="rounded-full bg-blue-50 px-3 py-1 text-xs font-medium text-blue-700 dark:bg-blue-950/40 dark:text-blue-200"
                        >Editando jornada</span
                    >
                    <label class="salary-holiday-toggle min-h-11 flex items-center gap-2 text-sm">
                        <input v-model="dayForm.is_holiday" type="checkbox" /> Día festivo
                    </label>
                </div>
            </div>
            <fieldset class="salary-entry-mode mb-5">
                <legend class="salary-entry-legend">¿Cómo quieres registrar el tiempo?</legend>
                <div class="grid gap-3 sm:grid-cols-2">
                    <Button
                        type="button" severity="secondary" outlined
                        class="salary-mode-card"
                        :class="{ active: entryMode === 'hours' }"
                        :aria-pressed="entryMode === 'hours'"
                        @click="entryMode = 'hours'"
                    >
                        <span class="salary-mode-icon"><i class="pi pi-stopwatch" aria-hidden="true" /></span>
                        <span><strong>Horas totales</strong><small>Ya sé cuánto trabajé</small></span>
                        <i
                            v-if="entryMode === 'hours'"
                            class="pi pi-check-circle salary-mode-check"
                            aria-hidden="true"
                        />
                    </Button>
                    <Button
                        type="button" severity="secondary" outlined
                        class="salary-mode-card"
                        :class="{ active: entryMode === 'times' }"
                        :aria-pressed="entryMode === 'times'"
                        @click="entryMode = 'times'"
                    >
                        <span class="salary-mode-icon"><i class="pi pi-clock" aria-hidden="true" /></span>
                        <span><strong>Entrada y salida</strong><small>Calcular la duración por mí</small></span>
                        <i
                            v-if="entryMode === 'times'"
                            class="pi pi-check-circle salary-mode-check"
                            aria-hidden="true"
                        />
                    </Button>
                </div>
            </fieldset>
            <form
                class="salary-day-form grid items-end gap-4 sm:grid-cols-2 lg:grid-cols-[1fr_1fr_auto]"
                @submit.prevent="saveDay"
            >
                <div class="salary-field">
                    <label for="work-date">Fecha</label>
                    <DatePicker
                        v-model="workDate"
                        input-id="work-date"
                        date-format="dd M yy"
                        append-to="self"
                        show-icon
                        icon-display="input"
                        :manual-input="false"
                        class="salary-calendar"
                        panel-class="salary-popup"
                    />
                </div>
                <label v-if="entryMode === 'hours'" class="salary-field"
                    >Horas trabajadas
                    <span class="salary-hours-input">
                        <input
                            v-model.number="workedHours"
                            class="app-control salary-input"
                            type="number"
                            min="0.25"
                            max="24"
                            step="0.25"
                            required
                        />
                        <span>horas</span>
                    </span>
                </label>
                <div v-else class="grid gap-4 sm:col-span-2 sm:grid-cols-2 lg:col-span-2">
                    <label class="salary-field"
                        >Hora de entrada
                        <DatePicker
                            v-model="startTime"
                            input-id="work-start-time"
                            time-only
                            hour-format="24"
                            append-to="self"
                            show-icon
                            show-clear
                            icon-display="input"
                            icon="pi pi-clock"
                            :manual-input="false"
                            class="salary-calendar salary-time-picker"
                            panel-class="salary-popup"
                        />
                    </label>
                    <label class="salary-field"
                        >Hora de salida
                        <DatePicker
                            v-model="endTime"
                            input-id="work-end-time"
                            time-only
                            hour-format="24"
                            append-to="self"
                            show-icon
                            show-clear
                            icon-display="input"
                            icon="pi pi-clock"
                            :manual-input="false"
                            class="salary-calendar salary-time-picker"
                            panel-class="salary-popup"
                        />
                    </label>
                </div>
                <div class="flex gap-2">
                    <Button
                        type="submit"
                        :label="editingDay !== null ? 'Guardar cambios' : 'Añadir jornada'"
                        :loading="dayForm.processing"
                    /><Button
                        v-if="editingDay !== null"
                        type="button"
                        label="Cancelar"
                        severity="secondary"
                        text
                        @click="cancelEdit"
                    />
                </div>
            </form>
            <div class="salary-entry-summary">
                <div v-if="previewMinutes > 0" class="salary-entry-preview">
                    <span class="salary-mode-icon"><i class="pi pi-wallet" aria-hidden="true" /></span>
                    <span
                        ><small>Estimación bruta de esta jornada</small
                        ><strong>{{ formatMoney(previewPayCents) }}</strong></span
                    >
                    <span class="salary-entry-preview-details">
                        {{ formatHours(previewMinutes) }} trabajadas
                        <span v-if="previewOvertimeMinutes > 0">
                            · {{ formatHours(previewOvertimeMinutes) }} extra</span
                        >
                    </span>
                </div>
                <span v-else class="text-sm text-slate-500"
                    >Completa las horas para ver la estimación de la jornada.</span
                >
                <p v-if="entryMode === 'times'" class="mt-2 text-xs text-slate-500">
                    Si la salida es después de medianoche, se contará como el día siguiente. No se descuentan las
                    pausas.
                </p>
            </div>
            <small v-if="dayForm.errors.work_date" class="field-error mt-2">{{ dayForm.errors.work_date }}</small>
            <small v-if="dayForm.errors.worked_minutes || dayForm.errors.entry_mode" class="field-error mt-2"
                >Indica una duración válida de hasta 24 horas.</small
            >
            <small v-if="dayForm.errors.started_at_minute || dayForm.errors.ended_at_minute" class="field-error mt-2"
                >Indica una hora de entrada y salida válida. No pueden ser iguales.</small
            >
        </section>

        <div class="salary-print-card mb-6 flex flex-wrap items-center justify-between gap-3">
            <div>
                <p class="eyebrow mb-1">INFORME</p>
                <h2 class="text-xl font-semibold">Resumen mensual y anual</h2>
            </div>
            <div class="salary-no-print salary-field mx-auto items-center sm:mx-0">
                <label for="report-month">Mes del informe</label>
                <div class="filter-group items-center">
                    <Button
                        type="button" severity="secondary" text size="small"
                        class="filter-button"
                        aria-label="Mes anterior"
                        @click="shiftMonth(-1)"
                    >
                        <i class="pi pi-chevron-left" />
                    </Button>
                    <DatePicker
                        v-model="reportMonth"
                        input-id="report-month"
                        view="month"
                        date-format="MM yy"
                        :manual-input="false"
                        class="salary-calendar w-44"
                        panel-class="salary-popup"
                    />
                    <Button
                        type="button" severity="secondary" text size="small"
                        class="filter-button"
                        aria-label="Mes siguiente"
                        @click="shiftMonth(1)"
                    >
                        <i class="pi pi-chevron-right" />
                    </Button>
                </div>
            </div>
            <p class="hidden text-sm text-slate-500 print:block">Periodo: {{ selectedMonth }}</p>
        </div>

        <p class="mb-5 text-sm">
            Tarifas por hora para todo el historial · Ordinaria {{ formatMoney(settingsForm.hourly_rate_cents) }} ·
            Extra {{ formatMoney(settingsForm.overtime_rate_cents) }} · Festivo
            {{ formatMoney(settingsForm.holiday_rate_cents) }} · Extra festiva
            {{ formatMoney(settingsForm.holiday_overtime_rate_cents) }}. Las extras empiezan tras
            {{ formatHours(settingsForm.regular_daily_minutes) }} de trabajo diario.
            <strong v-if="settingsForm.isDirty">Vista previa con tarifas sin guardar.</strong>
        </p>
        <div class="salary-print-card mb-6 grid gap-4 md:grid-cols-2 print:grid-cols-2">
            <section class="surface rounded-3xl p-6 sm:p-8">
                <p class="eyebrow mb-2">{{ selectedMonth }}</p>
                <h3 class="text-lg font-semibold">Este mes</h3>
                <div class="mt-5 grid grid-cols-2 gap-4">
                    <div>
                        <p class="text-xs text-slate-500">Total estimado</p>
                        <p class="mt-1 text-2xl font-semibold">{{ formatMoney(monthTotals.payCents) }}</p>
                    </div>
                    <div>
                        <p class="text-xs text-slate-500">Horas trabajadas</p>
                        <p class="mt-1 text-2xl font-semibold">{{ formatHours(monthTotals.minutes) }}</p>
                    </div>
                    <div>
                        <p class="text-xs text-slate-500">Horas extra</p>
                        <p class="mt-1 text-lg font-semibold">{{ formatHours(monthTotals.overtime) }}</p>
                    </div>
                    <div>
                        <p class="text-xs text-slate-500">Horas en festivo</p>
                        <p class="mt-1 text-lg font-semibold">{{ formatHours(monthTotals.holidayMinutes) }}</p>
                    </div>
                </div>
            </section>
            <section class="surface rounded-3xl p-6 sm:p-8">
                <p class="eyebrow mb-2">AÑO {{ selectedYear }}</p>
                <h3 class="text-lg font-semibold">Acumulado anual</h3>
                <div class="mt-5 grid grid-cols-2 gap-4">
                    <div>
                        <p class="text-xs text-slate-500">Total estimado</p>
                        <p class="mt-1 text-2xl font-semibold">{{ formatMoney(yearTotals.payCents) }}</p>
                    </div>
                    <div>
                        <p class="text-xs text-slate-500">Horas trabajadas</p>
                        <p class="mt-1 text-2xl font-semibold">{{ formatHours(yearTotals.minutes) }}</p>
                    </div>
                    <div>
                        <p class="text-xs text-slate-500">Horas extra</p>
                        <p class="mt-1 text-lg font-semibold">{{ formatHours(yearTotals.overtime) }}</p>
                    </div>
                    <div>
                        <p class="text-xs text-slate-500">Horas en festivo</p>
                        <p class="mt-1 text-lg font-semibold">{{ formatHours(yearTotals.holidayMinutes) }}</p>
                    </div>
                </div>
            </section>
        </div>

        <section class="surface mb-6 overflow-x-auto rounded-3xl p-6">
            <h3 class="mb-3 font-semibold">Desglose de {{ selectedYear }}</h3>
            <table class="w-full whitespace-nowrap text-right text-sm">
                <thead>
                    <tr>
                        <th class="text-left">Mes</th>
                        <th>Trabajadas</th>
                        <th>Extra</th>
                        <th>En festivo</th>
                        <th>Bruto</th>
                    </tr>
                </thead>
                <tbody>
                    <tr
                        v-for="row in monthlyReport"
                        :key="row.month"
                        class="border-t border-slate-200"
                        :class="{ 'font-bold': row.month === selectedMonth }"
                    >
                        <td class="py-2 text-left">
                            <Button
                                type="button" severity="secondary" text size="small"
                                class="salary-month-select underline print:no-underline"
                                @click="monthInput = row.month"
                            >
                                {{ row.month }}
                            </Button>
                        </td>
                        <td>{{ formatHours(row.minutes) }}</td>
                        <td>{{ formatHours(row.overtime) }}</td>
                        <td>{{ formatHours(row.holidayMinutes) }}</td>
                        <td>{{ formatMoney(row.payCents) }}</td>
                    </tr>
                </tbody>
            </table>
            <p class="mt-3 text-xs">Las extras festivas figuran en ambas columnas y se pagan una sola vez.</p>
        </section>
        <section class="surface salary-days overflow-hidden rounded-3xl">
            <div class="border-b border-slate-100 px-6 py-5 dark:border-slate-700">
                <h3 class="font-semibold">Jornadas de {{ selectedMonth }}</h3>
            </div>
            <div v-if="monthDays.length" class="divide-y divide-slate-100 dark:divide-slate-700">
                <div
                    v-for="day in monthDays"
                    :key="day.id"
                    class="grid items-center gap-3 px-6 py-4 sm:grid-cols-[1fr_1fr_1fr_auto]"
                >
                    <p class="font-medium">
                        {{ day.work_date }}
                        <small
                            v-if="day.started_at_minute !== null && day.ended_at_minute !== null"
                            class="mt-1 block text-xs font-normal text-slate-500"
                        >
                            {{ formatTime(day.started_at_minute) }}–{{ formatTime(day.ended_at_minute)
                            }}<span v-if="day.ended_at_minute < day.started_at_minute"> (+1 día)</span>
                        </small>
                    </p>
                    <p class="text-sm text-slate-500">
                        {{ formatHours(day.worked_minutes) }} · {{ formatHours(overtimeMinutes(day)) }} extra
                    </p>
                    <p class="text-sm">
                        {{ day.is_holiday ? 'Festivo' : 'Día ordinario' }} ·
                        <strong>{{ formatMoney(payFor(day)) }}</strong>
                    </p>
                    <div class="salary-no-print flex gap-2">
                        <Button class="reset-button" type="button" severity="secondary" outlined size="small" @click="editDay(day)">Editar</Button
                        ><Button class="reset-button" type="button" severity="danger" outlined size="small" @click="pendingDelete = day">Eliminar</Button>
                    </div>
                </div>
            </div>
            <p v-else class="px-6 py-10 text-center text-sm text-slate-500">
                No hay jornadas registradas para este mes.
            </p>
            <p class="border-t border-slate-100 px-6 py-4 text-xs leading-5 text-slate-500 dark:border-slate-700">
                Estimación bruta según las tarifas configuradas, antes de impuestos, cotizaciones u otros complementos.
                Las horas extra se calculan sobre las horas ordinarias diarias.
            </p>
        </section>
    </main>

    <div
        v-if="pendingDelete"
        class="salary-no-print fixed inset-0 z-[100] grid place-items-center bg-slate-950/45 p-4"
        @click.self="pendingDelete = null"
    >
        <section
            class="surface w-full max-w-xs rounded-2xl p-5 shadow-2xl"
            role="dialog"
            aria-modal="true"
            aria-labelledby="delete-workday-title"
        >
            <h2 id="delete-workday-title" class="text-base font-semibold">¿Eliminar esta jornada?</h2>
            <p class="mt-2 text-sm text-slate-500">
                {{ pendingDelete.work_date }} · {{ formatHours(pendingDelete.worked_minutes) }}
            </p>
            <div class="mt-4 flex justify-end gap-2">
                <Button type="button" label="Cancelar" severity="secondary" text @click="pendingDelete = null" /><Button
                    type="button"
                    label="Eliminar"
                    severity="danger"
                    @click="confirmDelete"
                />
            </div>
        </section>
    </div>
</template>
