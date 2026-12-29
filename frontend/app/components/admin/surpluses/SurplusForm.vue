<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="surpluses-unit_id">ID da unidade <span class="text-error">*</span></label>
        <input id="surpluses-unit_id" v-model="form.unit_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="surpluses-period_start">Início do período <span class="text-error">*</span></label>
        <input id="surpluses-period_start" v-model="form.period_start" type="date" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="surpluses-period_end">Fim do período <span class="text-error">*</span></label>
        <input id="surpluses-period_end" v-model="form.period_end" type="date" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="surpluses-total_amount_cents">Total (centavos) <span class="text-error">*</span></label>
        <input id="surpluses-total_amount_cents" v-model="form.total_amount_cents" type="number" class="input w-full" step="1" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="surpluses-distribution_criteria">Critério de distribuição <span class="text-error">*</span></label>
        <select id="surpluses-distribution_criteria" v-model="form.distribution_criteria" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in DISTRIBUTIONCRITERIA_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="surpluses-status">Status <span class="text-error">*</span></label>
        <select id="surpluses-status" v-model="form.status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in SURPLUSSTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="surpluses-assembly_minutes_reference">Referência da ata</label>
        <input id="surpluses-assembly_minutes_reference" v-model="form.assembly_minutes_reference" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="surpluses-approved_by">ID do aprovador (usuário)</label>
        <input id="surpluses-approved_by" v-model="form.approved_by" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="surpluses-approved_at">Aprovado em</label>
        <input id="surpluses-approved_at" v-model="form.approved_at" type="datetime-local" class="input w-full" />
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/surpluses')" class="btn btn-ghost">Cancelar</NuxtLink>
      <button type="submit" class="btn btn-primary" :disabled="saving">
        <span v-if="saving" class="icon-[tabler--loader-2] size-5 animate-spin"></span>
        <span v-else class="icon-[tabler--check] size-5"></span>
        Salvar
      </button>
    </div>
  </form>
</template>

<script setup lang="ts">
const localePath = useLocalePath()

const props = defineProps<{
  saving?: boolean
}>()

const emit = defineEmits<{
  submit: [values: Record<string, unknown>]
}>()

const DISTRIBUTIONCRITERIA_OPTIONS = [{ label: 'Purchases', value: 'Purchases' }, { label: 'CapitalShare', value: 'CapitalShare' }]
const SURPLUSSTATUS_OPTIONS = [{ label: 'Calculated', value: 'Calculated' }, { label: 'Approved', value: 'Approved' }, { label: 'Distributed', value: 'Distributed' }]

const form = reactive({
  unit_id: '',
  period_start: '',
  period_end: '',
  total_amount_cents: undefined as number | undefined,
  distribution_criteria: '',
  status: '',
  assembly_minutes_reference: '',
  approved_by: '',
  approved_at: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    unit_id: form.unit_id,
    period_start: form.period_start,
    period_end: form.period_end,
    total_amount_cents: Number(form.total_amount_cents),
    distribution_criteria: form.distribution_criteria,
    status: form.status,
    ...(form.assembly_minutes_reference !== '' ? { assembly_minutes_reference: form.assembly_minutes_reference } : {}),
    ...(form.approved_by !== '' ? { approved_by: form.approved_by } : {}),
    ...(form.approved_at ? { approved_at: new Date(String(form.approved_at)).toISOString() } : {}),
  }
  emit('submit', payload)
}
</script>
