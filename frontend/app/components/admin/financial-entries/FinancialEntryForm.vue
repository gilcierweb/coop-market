<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="financial-entries-member_id">ID do membro <span class="text-error">*</span></label>
        <input id="financial-entries-member_id" v-model="form.member_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="financial-entries-order_id">ID do pedido</label>
        <input id="financial-entries-order_id" v-model="form.order_id" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="financial-entries-payment_id">ID do pagamento</label>
        <input id="financial-entries-payment_id" v-model="form.payment_id" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="financial-entries-surplus_id">ID da sobra</label>
        <input id="financial-entries-surplus_id" v-model="form.surplus_id" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="financial-entries-reverses_entry_id">ID do lançamento estornado</label>
        <input id="financial-entries-reverses_entry_id" v-model="form.reverses_entry_id" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="financial-entries-entry_type">Tipo <span class="text-error">*</span></label>
        <select id="financial-entries-entry_type" v-model="form.entry_type" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in FINANCIALENTRYTYPE_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="financial-entries-amount_cents">Valor (centavos) <span class="text-error">*</span></label>
        <input id="financial-entries-amount_cents" v-model="form.amount_cents" type="number" class="input w-full" step="1" required />
      </div>

      <div class="md:col-span-2">
        <label class="label-text font-semibold" for="financial-entries-reference_note">Observação</label>
        <textarea id="financial-entries-reference_note" v-model="form.reference_note" class="textarea w-full" rows="3"></textarea>
      </div>

      <div>
        <label class="label-text font-semibold" for="financial-entries-created_by">ID do criador (usuário) <span class="text-error">*</span></label>
        <input id="financial-entries-created_by" v-model="form.created_by" type="text" class="input w-full" required />
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/financial-entries')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const FINANCIALENTRYTYPE_OPTIONS = [{ label: 'Contribution', value: 'Contribution' }, { label: 'CapitalShare', value: 'CapitalShare' }, { label: 'OrderPurchase', value: 'OrderPurchase' }, { label: 'Reversal', value: 'Reversal' }, { label: 'Penalty', value: 'Penalty' }, { label: 'SurplusCredit', value: 'SurplusCredit' }]

const form = reactive({
  member_id: '',
  order_id: '',
  payment_id: '',
  surplus_id: '',
  reverses_entry_id: '',
  entry_type: '',
  amount_cents: undefined as number | undefined,
  reference_note: '',
  created_by: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    member_id: form.member_id,
    ...(form.order_id !== '' ? { order_id: form.order_id } : {}),
    ...(form.payment_id !== '' ? { payment_id: form.payment_id } : {}),
    ...(form.surplus_id !== '' ? { surplus_id: form.surplus_id } : {}),
    ...(form.reverses_entry_id !== '' ? { reverses_entry_id: form.reverses_entry_id } : {}),
    entry_type: form.entry_type,
    amount_cents: Number(form.amount_cents),
    ...(form.reference_note !== '' ? { reference_note: form.reference_note } : {}),
    created_by: form.created_by,
  }
  emit('submit', payload)
}
</script>
