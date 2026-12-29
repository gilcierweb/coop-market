<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="products-supplier_id">ID do fornecedor <span class="text-error">*</span></label>
        <input id="products-supplier_id" v-model="form.supplier_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="products-category_id">ID da categoria <span class="text-error">*</span></label>
        <input id="products-category_id" v-model="form.category_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="products-name">Nome <span class="text-error">*</span></label>
        <input id="products-name" v-model="form.name" type="text" class="input w-full" required />
      </div>

      <div class="md:col-span-2">
        <label class="label-text font-semibold" for="products-description">Descrição</label>
        <textarea id="products-description" v-model="form.description" class="textarea w-full" rows="3"></textarea>
      </div>

      <div>
        <label class="label-text font-semibold" for="products-unit_of_measure">Unidade de medida <span class="text-error">*</span></label>
        <select id="products-unit_of_measure" v-model="form.unit_of_measure" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in UNITOFMEASURE_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="products-reference_price_cents">Preço de referência (centavos) <span class="text-error">*</span></label>
        <input id="products-reference_price_cents" v-model="form.reference_price_cents" type="number" class="input w-full" step="1" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="products-market_price_cents">Preço de mercado (centavos) <span class="text-error">*</span></label>
        <input id="products-market_price_cents" v-model="form.market_price_cents" type="number" class="input w-full" step="1" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="products-stock_quantity">Quantidade em estoque <span class="text-error">*</span></label>
        <input id="products-stock_quantity" v-model="form.stock_quantity" type="number" class="input w-full" step="1" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="products-status">Status <span class="text-error">*</span></label>
        <select id="products-status" v-model="form.status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in PRODUCTSTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/products')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const PRODUCTSTATUS_OPTIONS = [{ label: 'Active', value: 'Active' }, { label: 'Inactive', value: 'Inactive' }]
const UNITOFMEASURE_OPTIONS = [{ label: 'Unit', value: 'Unit' }, { label: 'Kilogram', value: 'Kilogram' }, { label: 'Gram', value: 'Gram' }, { label: 'Liter', value: 'Liter' }, { label: 'Milliliter', value: 'Milliliter' }, { label: 'Box', value: 'Box' }, { label: 'Package', value: 'Package' }, { label: 'Dozen', value: 'Dozen' }]

const form = reactive({
  supplier_id: '',
  category_id: '',
  name: '',
  description: '',
  unit_of_measure: '',
  reference_price_cents: undefined as number | undefined,
  market_price_cents: undefined as number | undefined,
  stock_quantity: undefined as number | undefined,
  status: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    supplier_id: form.supplier_id,
    category_id: form.category_id,
    name: form.name,
    ...(form.description !== '' ? { description: form.description } : {}),
    unit_of_measure: form.unit_of_measure,
    reference_price_cents: Number(form.reference_price_cents),
    market_price_cents: Number(form.market_price_cents),
    stock_quantity: Number(form.stock_quantity),
    status: form.status,
  }
  emit('submit', payload)
}
</script>
