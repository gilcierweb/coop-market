<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="kyc-verifications-member_id">ID do membro <span class="text-error">*</span></label>
        <input id="kyc-verifications-member_id" v-model="form.member_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="kyc-verifications-status">Status <span class="text-error">*</span></label>
        <select id="kyc-verifications-status" v-model="form.status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in KYCSTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="kyc-verifications-reviewed_by">ID do revisor (usuário)</label>
        <input id="kyc-verifications-reviewed_by" v-model="form.reviewed_by" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="kyc-verifications-reviewed_at">Revisado em</label>
        <input id="kyc-verifications-reviewed_at" v-model="form.reviewed_at" type="datetime-local" class="input w-full" />
      </div>

      <div class="md:col-span-2">
        <label class="label-text font-semibold" for="kyc-verifications-rejection_reason">Motivo da rejeição</label>
        <textarea id="kyc-verifications-rejection_reason" v-model="form.rejection_reason" class="textarea w-full" rows="3"></textarea>
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/kyc-verifications')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const KYCSTATUS_OPTIONS = [{ label: 'Pending', value: 'Pending' }, { label: 'Approved', value: 'Approved' }, { label: 'Rejected', value: 'Rejected' }]

const form = reactive({
  member_id: '',
  status: '',
  reviewed_by: '',
  reviewed_at: '',
  rejection_reason: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    member_id: form.member_id,
    status: form.status,
    ...(form.reviewed_by !== '' ? { reviewed_by: form.reviewed_by } : {}),
    ...(form.reviewed_at ? { reviewed_at: new Date(String(form.reviewed_at)).toISOString() } : {}),
    ...(form.rejection_reason !== '' ? { rejection_reason: form.rejection_reason } : {}),
  }
  emit('submit', payload)
}
</script>
