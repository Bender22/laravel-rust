<script setup lang="ts">
import Button from 'primevue/button';

withDefaults(
    defineProps<{
        open: boolean;
        title: string;
        details?: string;
        error?: string;
        processing?: boolean;
        confirmLabel?: string;
    }>(),
    { details: '', error: '', processing: false, confirmLabel: 'Eliminar' },
);

const emit = defineEmits<{
    close: [];
    confirm: [];
}>();
</script>

<template>
    <Teleport to="body">
        <div
            v-if="open"
            class="fixed inset-0 z-[100] grid place-items-center bg-slate-950/45 p-4"
            @click.self="!processing && emit('close')"
        >
            <section
                class="surface w-full max-w-sm rounded-2xl p-5 shadow-2xl"
                role="dialog"
                aria-modal="true"
                aria-labelledby="confirm-delete-title"
            >
                <h2 id="confirm-delete-title" class="text-base font-semibold">{{ title }}</h2>
                <p v-if="details" class="mt-2 text-sm text-slate-500">{{ details }}</p>
                <p v-if="error" class="field-error mt-3" role="alert">{{ error }}</p>
                <div class="mt-4 flex justify-end gap-2">
                    <Button
                        type="button"
                        label="Cancelar"
                        severity="secondary"
                        text
                        :disabled="processing"
                        @click="emit('close')"
                    />
                    <Button
                        type="button"
                        :label="confirmLabel"
                        severity="danger"
                        :loading="processing"
                        @click="emit('confirm')"
                    />
                </div>
            </section>
        </div>
    </Teleport>
</template>
