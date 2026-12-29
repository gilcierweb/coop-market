<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="kyc-documents-verification_id">ID da verificação KYC <span class="text-error">*</span></label>
        <input id="kyc-documents-verification_id" v-model="form.verification_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="kyc-documents-document_type">Tipo de documento <span class="text-error">*</span></label>
        <select id="kyc-documents-document_type" v-model="form.document_type" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in KYCDOCUMENTTYPE_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="kyc-documents-storage_key">Chave de armazenamento <span class="text-error">*</span></label>
        <input id="kyc-documents-storage_key" v-model="form.storage_key" type="text" class="input w-full" required />
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/kyc-documents')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const KYCDOCUMENTTYPE_OPTIONS = [{ label: 'IdFront', value: 'IdFront' }, { label: 'IdBack', value: 'IdBack' }, { label: 'Selfie', value: 'Selfie' }]

const form = reactive({
  verification_id: '',
  document_type: '',
  storage_key: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    verification_id: form.verification_id,
    document_type: form.document_type,
    storage_key: form.storage_key,
  }
  emit('submit', payload)
}
</script>
