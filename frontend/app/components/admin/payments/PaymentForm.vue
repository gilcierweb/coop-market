<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="payments-payer_user_id">ID do pagador (usuário) <span class="text-error">*</span></label>
        <input id="payments-payer_user_id" v-model="form.payer_user_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="payments-member_id">ID do membro</label>
        <input id="payments-member_id" v-model="form.member_id" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="payments-order_id">ID do pedido</label>
        <input id="payments-order_id" v-model="form.order_id" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="payments-capital_share_id">ID da cota de capital</label>
        <input id="payments-capital_share_id" v-model="form.capital_share_id" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="payments-surplus_distribution_id">ID da distribuição de sobra</label>
        <input id="payments-surplus_distribution_id" v-model="form.surplus_distribution_id" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="payments-purpose">Finalidade <span class="text-error">*</span></label>
        <select id="payments-purpose" v-model="form.purpose" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in PAYMENTPURPOSE_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="payments-method">Método <span class="text-error">*</span></label>
        <select id="payments-method" v-model="form.method" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in PAYMENTMETHOD_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="payments-status">Status <span class="text-error">*</span></label>
        <select id="payments-status" v-model="form.status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in PAYMENTSTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="payments-amount_cents">Valor (centavos) <span class="text-error">*</span></label>
        <input id="payments-amount_cents" v-model="form.amount_cents" type="number" class="input w-full" step="1" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="payments-gateway_reference">Referência do gateway</label>
        <input id="payments-gateway_reference" v-model="form.gateway_reference" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="payments-paid_at">Pago em</label>
        <input id="payments-paid_at" v-model="form.paid_at" type="datetime-local" class="input w-full" />
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/payments')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const PAYMENTMETHOD_OPTIONS = [{ label: 'Pix', value: 'Pix' }, { label: 'Cash', value: 'Cash' }, { label: 'BankTransfer', value: 'BankTransfer' }, { label: 'Card', value: 'Card' }]
const PAYMENTPURPOSE_OPTIONS = [{ label: 'Order', value: 'Order' }, { label: 'CapitalShare', value: 'CapitalShare' }, { label: 'SurplusDistribution', value: 'SurplusDistribution' }]
const PAYMENTSTATUS_OPTIONS = [{ label: 'Pending', value: 'Pending' }, { label: 'Confirmed', value: 'Confirmed' }, { label: 'Failed', value: 'Failed' }, { label: 'Refunded', value: 'Refunded' }]

const form = reactive({
  payer_user_id: '',
  member_id: '',
  order_id: '',
  capital_share_id: '',
  surplus_distribution_id: '',
  purpose: '',
  method: '',
  status: '',
  amount_cents: undefined as number | undefined,
  gateway_reference: '',
  paid_at: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    payer_user_id: form.payer_user_id,
    ...(form.member_id !== '' ? { member_id: form.member_id } : {}),
    ...(form.order_id !== '' ? { order_id: form.order_id } : {}),
    ...(form.capital_share_id !== '' ? { capital_share_id: form.capital_share_id } : {}),
    ...(form.surplus_distribution_id !== '' ? { surplus_distribution_id: form.surplus_distribution_id } : {}),
    purpose: form.purpose,
    method: form.method,
    status: form.status,
    amount_cents: Number(form.amount_cents),
    ...(form.gateway_reference !== '' ? { gateway_reference: form.gateway_reference } : {}),
    ...(form.paid_at ? { paid_at: new Date(String(form.paid_at)).toISOString() } : {}),
  }
  emit('submit', payload)
}
</script>
