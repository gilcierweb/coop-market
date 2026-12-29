<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="capital-shares-member_id">ID do membro <span class="text-error">*</span></label>
        <input id="capital-shares-member_id" v-model="form.member_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="capital-shares-amount_cents">Valor (centavos) <span class="text-error">*</span></label>
        <input id="capital-shares-amount_cents" v-model="form.amount_cents" type="number" class="input w-full" step="1" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="capital-shares-payment_status">Status do pagamento <span class="text-error">*</span></label>
        <select id="capital-shares-payment_status" v-model="form.payment_status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in CAPITALSHAREPAYMENTSTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="capital-shares-paid_at">Pago em</label>
        <input id="capital-shares-paid_at" v-model="form.paid_at" type="datetime-local" class="input w-full" />
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/capital-shares')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const CAPITALSHAREPAYMENTSTATUS_OPTIONS = [{ label: 'Pending', value: 'Pending' }, { label: 'Paid', value: 'Paid' }, { label: 'Cancelled', value: 'Cancelled' }]

const form = reactive({
  member_id: '',
  amount_cents: undefined as number | undefined,
  payment_status: '',
  paid_at: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    member_id: form.member_id,
    amount_cents: Number(form.amount_cents),
    payment_status: form.payment_status,
    ...(form.paid_at ? { paid_at: new Date(String(form.paid_at)).toISOString() } : {}),
  }
  emit('submit', payload)
}
</script>
