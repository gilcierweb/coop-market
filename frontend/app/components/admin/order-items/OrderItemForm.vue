<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="order-items-order_id">ID do pedido <span class="text-error">*</span></label>
        <input id="order-items-order_id" v-model="form.order_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="order-items-product_id">ID do produto <span class="text-error">*</span></label>
        <input id="order-items-product_id" v-model="form.product_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="order-items-quantity">Quantidade <span class="text-error">*</span></label>
        <input id="order-items-quantity" v-model="form.quantity" type="number" class="input w-full" step="1" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="order-items-unit_price_cents">Preço unitário (centavos) <span class="text-error">*</span></label>
        <input id="order-items-unit_price_cents" v-model="form.unit_price_cents" type="number" class="input w-full" step="1" required />
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/order-items')" class="btn btn-ghost">Cancelar</NuxtLink>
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


const form = reactive({
  order_id: '',
  product_id: '',
  quantity: undefined as number | undefined,
  unit_price_cents: undefined as number | undefined,
})

function submit() {
  const payload: Record<string, unknown> = {
    order_id: form.order_id,
    product_id: form.product_id,
    quantity: Number(form.quantity),
    unit_price_cents: Number(form.unit_price_cents),
  }
  emit('submit', payload)
}
</script>
