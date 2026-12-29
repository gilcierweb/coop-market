<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="stock-movements-product_id">ID do produto <span class="text-error">*</span></label>
        <input id="stock-movements-product_id" v-model="form.product_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="stock-movements-movement_type">Tipo de movimentação <span class="text-error">*</span></label>
        <select id="stock-movements-movement_type" v-model="form.movement_type" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in STOCKMOVEMENTTYPE_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="stock-movements-quantity">Quantidade <span class="text-error">*</span></label>
        <input id="stock-movements-quantity" v-model="form.quantity" type="number" class="input w-full" step="1" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="stock-movements-order_id">ID do pedido</label>
        <input id="stock-movements-order_id" v-model="form.order_id" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="stock-movements-purchase_request_id">ID da requisição de compra</label>
        <input id="stock-movements-purchase_request_id" v-model="form.purchase_request_id" type="text" class="input w-full" />
      </div>

      <div class="md:col-span-2">
        <label class="label-text font-semibold" for="stock-movements-reference_note">Observação</label>
        <textarea id="stock-movements-reference_note" v-model="form.reference_note" class="textarea w-full" rows="3"></textarea>
      </div>

      <div>
        <label class="label-text font-semibold" for="stock-movements-created_by">ID do criador (usuário) <span class="text-error">*</span></label>
        <input id="stock-movements-created_by" v-model="form.created_by" type="text" class="input w-full" required />
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/stock-movements')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const STOCKMOVEMENTTYPE_OPTIONS = [{ label: 'Entry', value: 'Entry' }, { label: 'Exit', value: 'Exit' }, { label: 'Adjustment', value: 'Adjustment' }, { label: 'Reservation', value: 'Reservation' }, { label: 'ReservationRelease', value: 'ReservationRelease' }]

const form = reactive({
  product_id: '',
  movement_type: '',
  quantity: undefined as number | undefined,
  order_id: '',
  purchase_request_id: '',
  reference_note: '',
  created_by: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    product_id: form.product_id,
    movement_type: form.movement_type,
    quantity: Number(form.quantity),
    ...(form.order_id !== '' ? { order_id: form.order_id } : {}),
    ...(form.purchase_request_id !== '' ? { purchase_request_id: form.purchase_request_id } : {}),
    ...(form.reference_note !== '' ? { reference_note: form.reference_note } : {}),
    created_by: form.created_by,
  }
  emit('submit', payload)
}
</script>
