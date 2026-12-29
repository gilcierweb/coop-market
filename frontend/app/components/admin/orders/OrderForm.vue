<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="orders-member_id">ID do membro <span class="text-error">*</span></label>
        <input id="orders-member_id" v-model="form.member_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="orders-status">Status <span class="text-error">*</span></label>
        <select id="orders-status" v-model="form.status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in ORDERSTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="orders-payment_method">Forma de pagamento <span class="text-error">*</span></label>
        <select id="orders-payment_method" v-model="form.payment_method" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in ORDERPAYMENTMETHOD_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="orders-total_amount_cents">Total (centavos) <span class="text-error">*</span></label>
        <input id="orders-total_amount_cents" v-model="form.total_amount_cents" type="number" class="input w-full" step="1" required />
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/orders')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const ORDERPAYMENTMETHOD_OPTIONS = [{ label: 'Pix', value: 'Pix' }, { label: 'OnDelivery', value: 'OnDelivery' }]
const ORDERSTATUS_OPTIONS = [{ label: 'Pending', value: 'Pending' }, { label: 'Confirmed', value: 'Confirmed' }, { label: 'Delivered', value: 'Delivered' }, { label: 'Cancelled', value: 'Cancelled' }]

const form = reactive({
  member_id: '',
  status: '',
  payment_method: '',
  total_amount_cents: undefined as number | undefined,
})

function submit() {
  const payload: Record<string, unknown> = {
    member_id: form.member_id,
    status: form.status,
    payment_method: form.payment_method,
    total_amount_cents: Number(form.total_amount_cents),
  }
  emit('submit', payload)
}
</script>
