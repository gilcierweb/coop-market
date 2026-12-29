<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="members-user_id">ID do usuário <span class="text-error">*</span></label>
        <input id="members-user_id" v-model="form.user_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="members-unit_id">ID da unidade <span class="text-error">*</span></label>
        <input id="members-unit_id" v-model="form.unit_id" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="members-membership_number">Número de matrícula <span class="text-error">*</span></label>
        <input id="members-membership_number" v-model="form.membership_number" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="members-status">Status <span class="text-error">*</span></label>
        <select id="members-status" v-model="form.status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in MEMBERSTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>

      <div>
        <label class="label-text font-semibold" for="members-joined_at">Data de adesão <span class="text-error">*</span></label>
        <input id="members-joined_at" v-model="form.joined_at" type="date" class="input w-full" required />
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/members')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const MEMBERSTATUS_OPTIONS = [{ label: 'Pending', value: 'Pending' }, { label: 'Active', value: 'Active' }, { label: 'Suspended', value: 'Suspended' }, { label: 'Excluded', value: 'Excluded' }, { label: 'Deceased', value: 'Deceased' }]

const form = reactive({
  user_id: '',
  unit_id: '',
  membership_number: '',
  status: '',
  joined_at: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    user_id: form.user_id,
    unit_id: form.unit_id,
    membership_number: form.membership_number,
    status: form.status,
    joined_at: form.joined_at,
  }
  emit('submit', payload)
}
</script>
