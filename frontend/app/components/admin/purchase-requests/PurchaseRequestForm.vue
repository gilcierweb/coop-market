<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="purchase-requests-created_by">ID do criador (usuário) <span class="text-error">*</span></label>
        <input id="purchase-requests-created_by" v-model="form.created_by" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="purchase-requests-status">Status <span class="text-error">*</span></label>
        <select id="purchase-requests-status" v-model="form.status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in PURCHASEREQUESTSTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/purchase-requests')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const PURCHASEREQUESTSTATUS_OPTIONS = [{ label: 'Draft', value: 'Draft' }, { label: 'Submitted', value: 'Submitted' }, { label: 'Quoted', value: 'Quoted' }, { label: 'Approved', value: 'Approved' }, { label: 'Rejected', value: 'Rejected' }]

const form = reactive({
  created_by: '',
  status: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    created_by: form.created_by,
    status: form.status,
  }
  emit('submit', payload)
}
</script>
