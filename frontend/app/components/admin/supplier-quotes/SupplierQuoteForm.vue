<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="supplier-quotes-purchase_request_id">ID da requisição de compra <span class="text-error">*</span></label>
        <input id="supplier-quotes-purchase_request_id" v-model="form.purchase_request_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="supplier-quotes-supplier_id">ID do fornecedor <span class="text-error">*</span></label>
        <input id="supplier-quotes-supplier_id" v-model="form.supplier_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="supplier-quotes-status">Status <span class="text-error">*</span></label>
        <select id="supplier-quotes-status" v-model="form.status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in SUPPLIERQUOTESTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="supplier-quotes-valid_until">Válida até</label>
        <input id="supplier-quotes-valid_until" v-model="form.valid_until" type="date" class="input w-full" />
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/supplier-quotes')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const SUPPLIERQUOTESTATUS_OPTIONS = [{ label: 'Submitted', value: 'Submitted' }, { label: 'Selected', value: 'Selected' }, { label: 'Rejected', value: 'Rejected' }, { label: 'Expired', value: 'Expired' }]

const form = reactive({
  purchase_request_id: '',
  supplier_id: '',
  status: '',
  valid_until: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    purchase_request_id: form.purchase_request_id,
    supplier_id: form.supplier_id,
    status: form.status,
    ...(form.valid_until !== '' ? { valid_until: form.valid_until } : {}),
  }
  emit('submit', payload)
}
</script>
