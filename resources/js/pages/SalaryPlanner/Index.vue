<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import Button from 'primevue/button';
import DatePicker from 'primevue/datepicker';
import Select from 'primevue/select';

interface SalarySettings {
    hourly_rate_cents: number;
    overtime_rate_cents: number;
    holiday_rate_cents: number;
    holiday_overtime_rate_cents: number;
    regular_daily_minutes: number;
    autonomous_community: string;
}
interface WorkDay {
    id: number;
    work_date: string;
    worked_minutes: number;
    started_at_minute: number | null;
    ended_at_minute: number | null;
    is_holiday: boolean;
}
interface SalaryTotals {
    minutes: number;
    overtime: number;
    holidayMinutes: number;
    ordinaryMinutes: number;
    overtimeMinutes: number;
    holidayOrdinaryMinutes: number;
    holidayOvertimeMinutes: number;
    ordinaryPayCents: number;
    overtimePayCents: number;
    holidayPayCents: number;
    holidayOvertimePayCents: number;
    payCents: number;
}
const props = defineProps<{ settings: SalarySettings; work_days: WorkDay[]; today: string }>();

const autonomousCommunities = [
    { label: 'No seleccionar', value: '' },
    { label: 'Andalucía', value: 'ES-AN' },
    { label: 'Aragón', value: 'ES-AR' },
    { label: 'Principado de Asturias', value: 'ES-AS' },
    { label: 'Illes Balears', value: 'ES-IB' },
    { label: 'Canarias', value: 'ES-CN' },
    { label: 'Cantabria', value: 'ES-CB' },
    { label: 'Castilla-La Mancha', value: 'ES-CM' },
    { label: 'Castilla y León', value: 'ES-CL' },
    { label: 'Cataluña', value: 'ES-CT' },
    { label: 'Comunitat Valenciana', value: 'ES-VC' },
    { label: 'Extremadura', value: 'ES-EX' },
    { label: 'Galicia', value: 'ES-GA' },
    { label: 'Comunidad de Madrid', value: 'ES-MD' },
    { label: 'Región de Murcia', value: 'ES-MC' },
    { label: 'Comunidad Foral de Navarra', value: 'ES-NC' },
    { label: 'País Vasco', value: 'ES-PV' },
    { label: 'La Rioja', value: 'ES-RI' },
    { label: 'Ceuta', value: 'ES-CE' },
    { label: 'Melilla', value: 'ES-ML' },
];

interface PublicHoliday {
    date: string;
    localName: string;
    global: boolean;
    counties: string[] | null;
    types?: string[];
}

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
const holidayCalendars = ref<Record<string, Record<string, string>>>({});
const holidayCalendarError = ref('');
const pendingHolidayLoads = ref(0);
const pendingCalendarRequests = new Map<string, Promise<void>>();
const isLoadingHolidayCalendar = computed(() => pendingHolidayLoads.value > 0);

async function loadHolidayCalendar(year: string) {
    const community = settingsForm.autonomous_community;
    if (!community) return;

    const key = `${community}:${year}`;
    if (holidayCalendars.value[key]) return;
    const pending = pendingCalendarRequests.get(key);
    if (pending) return pending;

    const request = (async () => {
        pendingHolidayLoads.value += 1;
        try {
            const response = await fetch(`https://date.nager.at/api/v3/PublicHolidays/${year}/ES`, {
                headers: { Accept: 'application/json' },
            });
            if (!response.ok) throw new Error('Holiday calendar request failed');

            const holidays = (await response.json()) as PublicHoliday[];
            const dates = Object.fromEntries(
                holidays
                    .filter(
                        (holiday) =>
                            (!holiday.types || holiday.types.includes('Public')) &&
                            (holiday.global || holiday.counties === null || holiday.counties?.includes(community)),
                    )
                    .map((holiday) => [holiday.date, holiday.localName]),
            );
            holidayCalendars.value = { ...holidayCalendars.value, [key]: dates };
            holidayCalendarError.value = '';
        } catch {
            if (settingsForm.autonomous_community === community) {
                holidayCalendarError.value =
                    'No se pudo consultar el calendario festivo. Puedes marcar los días manualmente.';
            }
        } finally {
            pendingHolidayLoads.value -= 1;
            pendingCalendarRequests.delete(key);
        }
    })();

    pendingCalendarRequests.set(key, request);
    return request;
}

function officialHolidayName(date: string) {
    const year = date.slice(0, 4);
    return holidayCalendars.value[`${settingsForm.autonomous_community}:${year}`]?.[date] ?? '';
}

function calendarDateKey(date: { day: number; month: number; year: number }) {
    return `${date.year}-${String(date.month + 1).padStart(2, '0')}-${String(date.day).padStart(2, '0')}`;
}

function onWorkCalendarMonthChange(event: { month: number; year: number }) {
    void loadHolidayCalendar(String(event.year));
}

function isOfficialHoliday(date: string) {
    return Boolean(officialHolidayName(date));
}

function isHoliday(day: WorkDay) {
    return day.is_holiday || isOfficialHoliday(day.work_date);
}

function compareShiftOrder(a: Pick<WorkDay, 'id' | 'started_at_minute'>, b: Pick<WorkDay, 'id' | 'started_at_minute'>) {
    return (a.started_at_minute ?? 1440) - (b.started_at_minute ?? 1440) || a.id - b.id;
}

const overtimeByDayId = computed(() => {
    const shiftsByDate = new Map<string, WorkDay[]>();
    for (const day of props.work_days) {
        const shifts = shiftsByDate.get(day.work_date) ?? [];
        shifts.push(day);
        shiftsByDate.set(day.work_date, shifts);
    }

    const overtimeById: Record<number, number> = {};
    for (const shifts of shiftsByDate.values()) {
        let regularMinutesLeft = settingsForm.regular_daily_minutes;
        for (const shift of shifts.sort(compareShiftOrder)) {
            const regular = Math.min(shift.worked_minutes, regularMinutesLeft);
            overtimeById[shift.id] = shift.worked_minutes - regular;
            regularMinutesLeft = Math.max(0, regularMinutesLeft - regular);
        }
    }

    return overtimeById;
});

function shiftsOnDate(date: string) {
    return props.work_days.filter((day) => day.work_date === date).sort(compareShiftOrder);
}

function shiftNumber(day: WorkDay) {
    return shiftsOnDate(day.work_date).findIndex((shift) => shift.id === day.id) + 1;
}

const holidayChecked = computed({
    get: () => dayForm.is_holiday || isOfficialHoliday(dayForm.work_date),
    set: (checked: boolean) => {
        dayForm.is_holiday = checked && !isOfficialHoliday(dayForm.work_date);
    },
});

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

type TimeField = 'start' | 'end';
type TimePart = 'hour' | 'minute';

function beginTimePartEdit(event: MouseEvent) {
    const element = event.currentTarget as HTMLElement;
    event.stopPropagation();
    element.dataset.previousValue = element.textContent?.trim() ?? '';
    element.contentEditable = 'true';
    element.spellcheck = false;
    element.focus();

    const selection = window.getSelection();
    const range = document.createRange();
    range.selectNodeContents(element);
    selection?.removeAllRanges();
    selection?.addRange(range);
}

function finishTimePartEdit(event: FocusEvent, field: TimeField, part: TimePart) {
    const element = event.currentTarget as HTMLElement;
    if (element.contentEditable !== 'true') return;

    const previousValue = element.dataset.previousValue ?? '';
    const value = Number(element.textContent?.trim());
    const maximum = part === 'hour' ? 12 : 59;
    if (!Number.isInteger(value) || value < (part === 'hour' ? 1 : 0) || value > maximum) {
        element.textContent = previousValue;
        element.contentEditable = 'false';
        delete element.dataset.previousValue;
        return;
    }

    const currentTime = field === 'start' ? startTime.value : endTime.value;
    const updatedTime = currentTime ? new Date(currentTime) : new Date();
    if (part === 'hour') {
        const isAfternoon = updatedTime.getHours() >= 12;
        updatedTime.setHours((value % 12) + (isAfternoon ? 12 : 0));
    } else {
        updatedTime.setMinutes(value);
    }

    element.contentEditable = 'false';
    delete element.dataset.previousValue;
    if (field === 'start') startTime.value = updatedTime;
    else endTime.value = updatedTime;
}

function handleTimePartKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter') {
        event.preventDefault();
        (event.currentTarget as HTMLElement).blur();
    } else if (event.key === 'Escape') {
        event.preventDefault();
        const element = event.currentTarget as HTMLElement;
        element.textContent = element.dataset.previousValue ?? element.textContent;
        element.blur();
    }
}

function timePickerPassThrough(field: TimeField) {
    const editablePart = (part: TimePart) => ({
        class: 'salary-time-part-editable',
        title: `Doble clic para editar ${part === 'hour' ? 'la hora' : 'los minutos'}`,
        onDblclick: beginTimePartEdit,
        onBlur: (event: FocusEvent) => finishTimePartEdit(event, field, part),
        onKeydown: handleTimePartKeydown,
    });

    return { hour: editablePart('hour'), minute: editablePart('minute') };
}

const previewMinutes = computed(() => {
    if (entryMode.value === 'hours') return dayForm.worked_minutes;
    const start = dayForm.started_at_minute;
    const end = dayForm.ended_at_minute;
    if (start === null || end === null || start === end) return 0;
    return end > start ? end - start : 1440 - start + end;
});
const previewOvertimeMinutes = computed(() => {
    const previewId = editingDay.value ?? Number.MAX_SAFE_INTEGER;
    const shifts = props.work_days
        .filter((day) => day.work_date === dayForm.work_date && day.id !== editingDay.value)
        .map((day) => ({
            id: day.id,
            started_at_minute: day.started_at_minute,
            worked_minutes: day.worked_minutes,
            isPreview: false,
        }));
    shifts.push({
        id: previewId,
        started_at_minute: entryMode.value === 'times' ? dayForm.started_at_minute : null,
        worked_minutes: previewMinutes.value,
        isPreview: true,
    });
    shifts.sort(compareShiftOrder);

    let regularMinutesLeft = settingsForm.regular_daily_minutes;
    for (const shift of shifts) {
        const regular = Math.min(shift.worked_minutes, regularMinutesLeft);
        const overtime = shift.worked_minutes - regular;
        if (shift.isPreview) return overtime;
        regularMinutesLeft = Math.max(0, regularMinutesLeft - regular);
    }

    return 0;
});
const previewIsHoliday = computed(() => dayForm.is_holiday || isOfficialHoliday(dayForm.work_date));
const previewPayCents = computed(() => {
    const regularRate = previewIsHoliday.value ? settingsForm.holiday_rate_cents : settingsForm.hourly_rate_cents;
    const extraRate = previewIsHoliday.value
        ? settingsForm.holiday_overtime_rate_cents
        : settingsForm.overtime_rate_cents;
    const regular = previewMinutes.value - previewOvertimeMinutes.value;
    return Math.round((regular * regularRate) / 60) + Math.round((previewOvertimeMinutes.value * extraRate) / 60);
});

const selectedYear = computed(() => selectedMonth.value.slice(0, 4));
const monthDays = computed(() =>
    props.work_days
        .filter((day) => day.work_date.startsWith(selectedMonth.value))
        .sort((a, b) => b.work_date.localeCompare(a.work_date) || compareShiftOrder(a, b)),
);
const yearDays = computed(() => props.work_days.filter((day) => day.work_date.startsWith(`${selectedYear.value}-`)));

onMounted(() => {
    void loadHolidayCalendar(selectedYear.value);
    void loadHolidayCalendar(dayForm.work_date.slice(0, 4));
});

watch(
    () => settingsForm.autonomous_community,
    () => {
        holidayCalendarError.value = '';
        void loadHolidayCalendar(selectedYear.value);
        void loadHolidayCalendar(dayForm.work_date.slice(0, 4));
    },
);

watch(selectedYear, (year) => {
    void loadHolidayCalendar(year);
});

watch(
    () => dayForm.work_date,
    (date, previousDate) => {
        if (editingDay.value === null && date !== previousDate) dayForm.is_holiday = false;
        void loadHolidayCalendar(date.slice(0, 4));
    },
);

function overtimeMinutes(day: WorkDay) {
    return overtimeByDayId.value[day.id] ?? Math.max(0, day.worked_minutes - settingsForm.regular_daily_minutes);
}

function regularMinutes(day: WorkDay) {
    return day.worked_minutes - overtimeMinutes(day);
}

function payFor(day: WorkDay) {
    const holiday = isHoliday(day);
    const regular = regularMinutes(day);
    const overtime = overtimeMinutes(day);
    const ordinaryPay = holiday ? 0 : Math.round((regular * settingsForm.hourly_rate_cents) / 60);
    const overtimePay = holiday ? 0 : Math.round((overtime * settingsForm.overtime_rate_cents) / 60);
    const holidayPay = holiday ? Math.round((regular * settingsForm.holiday_rate_cents) / 60) : 0;
    const holidayOvertimePay = holiday ? Math.round((overtime * settingsForm.holiday_overtime_rate_cents) / 60) : 0;
    return ordinaryPay + overtimePay + holidayPay + holidayOvertimePay;
}

function totals(days: WorkDay[]) {
    return days.reduce(
        (total, day) => {
            const holiday = isHoliday(day);
            const regular = regularMinutes(day);
            const overtime = overtimeMinutes(day);
            const ordinaryPayCents = holiday ? 0 : Math.round((regular * settingsForm.hourly_rate_cents) / 60);
            const overtimePayCents = holiday ? 0 : Math.round((overtime * settingsForm.overtime_rate_cents) / 60);
            const holidayPayCents = holiday ? Math.round((regular * settingsForm.holiday_rate_cents) / 60) : 0;
            const holidayOvertimePayCents = holiday
                ? Math.round((overtime * settingsForm.holiday_overtime_rate_cents) / 60)
                : 0;

            return {
                minutes: total.minutes + day.worked_minutes,
                overtime: total.overtime + overtime,
                holidayMinutes: total.holidayMinutes + (holiday ? day.worked_minutes : 0),
                ordinaryMinutes: total.ordinaryMinutes + (holiday ? 0 : regular),
                overtimeMinutes: total.overtimeMinutes + (holiday ? 0 : overtime),
                holidayOrdinaryMinutes: total.holidayOrdinaryMinutes + (holiday ? regular : 0),
                holidayOvertimeMinutes: total.holidayOvertimeMinutes + (holiday ? overtime : 0),
                ordinaryPayCents: total.ordinaryPayCents + ordinaryPayCents,
                overtimePayCents: total.overtimePayCents + overtimePayCents,
                holidayPayCents: total.holidayPayCents + holidayPayCents,
                holidayOvertimePayCents: total.holidayOvertimePayCents + holidayOvertimePayCents,
                payCents:
                    total.payCents + ordinaryPayCents + overtimePayCents + holidayPayCents + holidayOvertimePayCents,
            };
        },
        {
            minutes: 0,
            overtime: 0,
            holidayMinutes: 0,
            ordinaryMinutes: 0,
            overtimeMinutes: 0,
            holidayOrdinaryMinutes: 0,
            holidayOvertimeMinutes: 0,
            ordinaryPayCents: 0,
            overtimePayCents: 0,
            holidayPayCents: 0,
            holidayOvertimePayCents: 0,
            payCents: 0,
        } satisfies SalaryTotals,
    );
}

const monthTotals = computed(() => totals(monthDays.value));
const yearTotals = computed(() => totals(yearDays.value));
const monthBreakdown = computed(() => [
    {
        label: 'Horas ordinarias',
        minutes: monthTotals.value.ordinaryMinutes,
        amount: monthTotals.value.ordinaryPayCents,
        rate: settingsForm.hourly_rate_cents,
    },
    {
        label: 'Horas extra',
        minutes: monthTotals.value.overtimeMinutes,
        amount: monthTotals.value.overtimePayCents,
        rate: settingsForm.overtime_rate_cents,
    },
    {
        label: 'Horas festivas',
        minutes: monthTotals.value.holidayOrdinaryMinutes,
        amount: monthTotals.value.holidayPayCents,
        rate: settingsForm.holiday_rate_cents,
    },
    {
        label: 'Extra festiva',
        minutes: monthTotals.value.holidayOvertimeMinutes,
        amount: monthTotals.value.holidayOvertimePayCents,
        rate: settingsForm.holiday_overtime_rate_cents,
    },
]);
const yearBreakdown = computed(() => [
    {
        label: 'Horas ordinarias',
        minutes: yearTotals.value.ordinaryMinutes,
        amount: yearTotals.value.ordinaryPayCents,
        rate: settingsForm.hourly_rate_cents,
    },
    {
        label: 'Horas extra',
        minutes: yearTotals.value.overtimeMinutes,
        amount: yearTotals.value.overtimePayCents,
        rate: settingsForm.overtime_rate_cents,
    },
    {
        label: 'Horas festivas',
        minutes: yearTotals.value.holidayOrdinaryMinutes,
        amount: yearTotals.value.holidayPayCents,
        rate: settingsForm.holiday_rate_cents,
    },
    {
        label: 'Extra festiva',
        minutes: yearTotals.value.holidayOvertimeMinutes,
        amount: yearTotals.value.holidayOvertimePayCents,
        rate: settingsForm.holiday_overtime_rate_cents,
    },
]);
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
    if (entryMode.value === 'times') dayForm.worked_minutes = previewMinutes.value;
    const savedWorkDate = dayForm.work_date;
    const options = {
        preserveScroll: true,
        onSuccess: () => {
            monthInput.value = savedWorkDate.slice(0, 7);
            editingDay.value = null;
            dayForm.reset();
            dayForm.work_date = savedWorkDate;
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
    dayForm.is_holiday = day.is_holiday && !isOfficialHoliday(day.work_date);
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
                <label class="salary-field">
                    Comunidad autónoma
                    <Select
                        input-id="autonomous-community"
                        v-model="settingsForm.autonomous_community"
                        :options="autonomousCommunities"
                        option-label="label"
                        option-value="value"
                        filter
                        filter-placeholder="Buscar comunidad autónoma"
                        class="app-control app-select"
                        overlay-class="app-select-overlay"
                    />
                    <small class="app-hint"
                        >Activa festivos nacionales y autonómicos; los locales se marcan manualmente.</small
                    >
                    <small v-if="isLoadingHolidayCalendar" class="app-hint">Consultando calendario festivo…</small>
                    <small v-if="holidayCalendarError" class="field-error">{{ holidayCalendarError }}</small>
                </label>
                <div class="flex items-end">
                    <Button type="submit" label="Guardar tarifas" :loading="settingsForm.processing" />
                </div>
                <small
                    v-if="
                        settingsForm.errors.hourly_rate_cents ||
                        settingsForm.errors.overtime_rate_cents ||
                        settingsForm.errors.holiday_rate_cents ||
                        settingsForm.errors.holiday_overtime_rate_cents ||
                        settingsForm.errors.regular_daily_minutes ||
                        settingsForm.errors.autonomous_community
                    "
                    class="field-error sm:col-span-2 lg:col-span-3"
                    >Revisa las tarifas, la jornada o la comunidad autónoma indicada.</small
                >
            </form>
        </section>

        <section class="surface salary-no-print mb-6 rounded-3xl p-6 sm:p-8">
            <div class="mb-5 flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h2 class="text-lg font-semibold">Jornada diaria</h2>
                    <p class="mt-1 text-sm text-slate-500">
                        Puedes añadir varios tramos al día; los festivos se detectan automáticamente.
                    </p>
                </div>
                <div class="flex flex-wrap items-center justify-end gap-3">
                    <span
                        v-if="editingDay !== null"
                        class="rounded-full bg-blue-50 px-3 py-1 text-xs font-medium text-blue-700 dark:bg-blue-950/40 dark:text-blue-200"
                        >Editando jornada</span
                    >
                    <div class="salary-holiday-field">
                        <label class="salary-holiday-toggle min-h-11 flex items-center gap-2 text-sm">
                            <input
                                v-model="holidayChecked"
                                :disabled="isOfficialHoliday(dayForm.work_date)"
                                type="checkbox"
                            />
                            Día festivo
                        </label>
                        <small v-if="isOfficialHoliday(dayForm.work_date)" class="app-hint text-right">
                            {{ officialHolidayName(dayForm.work_date) }} · calendario nacional/autonómico
                        </small>
                    </div>
                </div>
            </div>
            <fieldset class="salary-entry-mode mb-5">
                <legend class="salary-entry-legend">¿Cómo quieres registrar el tiempo?</legend>
                <div class="grid gap-3 sm:grid-cols-2">
                    <Button
                        type="button"
                        severity="secondary"
                        outlined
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
                        type="button"
                        severity="secondary"
                        outlined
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
                        @month-change="onWorkCalendarMonthChange"
                    >
                        <template #date="{ date }">
                            <span
                                class="salary-calendar-day"
                                :class="{ 'is-holiday': isOfficialHoliday(calendarDateKey(date)) }"
                                :title="officialHolidayName(calendarDateKey(date))"
                            >
                                {{ date.day }}
                            </span>
                        </template>
                    </DatePicker>
                    <!--                    <small v-if="settingsForm.autonomous_community" class="salary-calendar-legend">-->
                    <!--                        <span aria-hidden="true" /> Festivo nacional o autonómico-->
                    <!--                    </small>-->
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
                            hour-format="12"
                            append-to="self"
                            show-icon
                            show-clear
                            icon-display="input"
                            icon="pi pi-clock"
                            :manual-input="false"
                            class="salary-calendar salary-time-picker"
                            panel-class="salary-popup"
                            :pt="timePickerPassThrough('start')"
                        />
                    </label>
                    <label class="salary-field"
                        >Hora de salida
                        <DatePicker
                            v-model="endTime"
                            input-id="work-end-time"
                            time-only
                            hour-format="12"
                            append-to="self"
                            show-icon
                            show-clear
                            icon-display="input"
                            icon="pi pi-clock"
                            :manual-input="false"
                            class="salary-calendar salary-time-picker"
                            panel-class="salary-popup"
                            :pt="timePickerPassThrough('end')"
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
                    Haz doble clic sobre la hora o los minutos para escribirlos. Si la salida es después de medianoche,
                    se contará como el día siguiente. No se descuentan las pausas.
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
                        type="button"
                        severity="secondary"
                        text
                        size="small"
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
                        type="button"
                        severity="secondary"
                        text
                        size="small"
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
                <div class="salary-report-total">
                    <div>
                        <p class="text-xs text-slate-500">Total estimado</p>
                        <p class="mt-1 text-2xl font-semibold">{{ formatMoney(monthTotals.payCents) }}</p>
                    </div>
                    <div>
                        <p class="text-xs text-slate-500">Horas trabajadas</p>
                        <p class="mt-1 text-2xl font-semibold">{{ formatHours(monthTotals.minutes) }}</p>
                    </div>
                </div>
                <div class="salary-earnings-grid">
                    <article v-for="item in monthBreakdown" :key="item.label" class="salary-earning-card">
                        <p>{{ item.label }}</p>
                        <strong>{{ formatMoney(item.amount) }}</strong>
                        <small>{{ formatHours(item.minutes) }} × {{ formatMoney(item.rate) }}/h</small>
                    </article>
                </div>
                <div class="salary-report-hours">
                    <span>Horas extra <strong>{{ formatHours(monthTotals.overtime) }}</strong></span>
                    <span>Horas festivas <strong>{{ formatHours(monthTotals.holidayMinutes) }}</strong></span>
                </div>
            </section>
            <section class="surface rounded-3xl p-6 sm:p-8">
                <p class="eyebrow mb-2">AÑO {{ selectedYear }}</p>
                <h3 class="text-lg font-semibold">Acumulado anual</h3>
                <div class="salary-report-total">
                    <div>
                        <p class="text-xs text-slate-500">Total estimado</p>
                        <p class="mt-1 text-2xl font-semibold">{{ formatMoney(yearTotals.payCents) }}</p>
                    </div>
                    <div>
                        <p class="text-xs text-slate-500">Horas trabajadas</p>
                        <p class="mt-1 text-2xl font-semibold">{{ formatHours(yearTotals.minutes) }}</p>
                    </div>
                </div>
                <div class="salary-earnings-grid">
                    <article v-for="item in yearBreakdown" :key="item.label" class="salary-earning-card">
                        <p>{{ item.label }}</p>
                        <strong>{{ formatMoney(item.amount) }}</strong>
                        <small>{{ formatHours(item.minutes) }} × {{ formatMoney(item.rate) }}/h</small>
                    </article>
                </div>
                <div class="salary-report-hours">
                    <span>Horas extra <strong>{{ formatHours(yearTotals.overtime) }}</strong></span>
                    <span>Horas festivas <strong>{{ formatHours(yearTotals.holidayMinutes) }}</strong></span>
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
                                type="button"
                                severity="secondary"
                                text
                                size="small"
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
                            v-if="shiftsOnDate(day.work_date).length > 1"
                            class="mt-1 block text-xs font-normal text-slate-500"
                        >
                            Tramo {{ shiftNumber(day) }}
                        </small>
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
                        {{ isHoliday(day) ? 'Festivo' : 'Día ordinario' }}
                        <span v-if="isOfficialHoliday(day.work_date)">({{ officialHolidayName(day.work_date) }})</span>
                        ·
                        <strong>{{ formatMoney(payFor(day)) }}</strong>
                    </p>
                    <div class="salary-no-print flex gap-2">
                        <Button
                            class="reset-button"
                            type="button"
                            severity="secondary"
                            outlined
                            size="small"
                            @click="editDay(day)"
                            >Editar</Button
                        ><Button
                            class="reset-button"
                            type="button"
                            severity="danger"
                            outlined
                            size="small"
                            @click="pendingDelete = day"
                            >Eliminar</Button
                        >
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
