<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="suppliers-legal_name">Razão social <span class="text-error">*</span></label>
        <input id="suppliers-legal_name" v-model="form.legal_name" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="suppliers-trade_name">Nome fantasia</label>
        <input id="suppliers-trade_name" v-model="form.trade_name" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="suppliers-tax_id">Documento (CNPJ/CPF) <span class="text-error">*</span></label>
        <input id="suppliers-tax_id" v-model="form.tax_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="suppliers-contact_email">E-mail de contato</label>
        <input id="suppliers-contact_email" v-model="form.contact_email" type="email" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="suppliers-contact_phone">Telefone de contato</label>
        <input id="suppliers-contact_phone" v-model="form.contact_phone" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="suppliers-status">Status <span class="text-error">*</span></label>
        <select id="suppliers-status" v-model="form.status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in SUPPLIERSTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/suppliers')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const SUPPLIERSTATUS_OPTIONS = [{ label: 'Active', value: 'Active' }, { label: 'Inactive', value: 'Inactive' }]

const form = reactive({
  legal_name: '',
  trade_name: '',
  tax_id: '',
  contact_email: '',
  contact_phone: '',
  status: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    legal_name: form.legal_name,
    ...(form.trade_name !== '' ? { trade_name: form.trade_name } : {}),
    tax_id: form.tax_id,
    ...(form.contact_email !== '' ? { contact_email: form.contact_email } : {}),
    ...(form.contact_phone !== '' ? { contact_phone: form.contact_phone } : {}),
    status: form.status,
  }
  emit('submit', payload)
}
</script>
