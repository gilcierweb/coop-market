<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="units-name">Nome <span class="text-error">*</span></label>
        <input id="units-name" v-model="form.name" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="units-city">Cidade</label>
        <input id="units-city" v-model="form.city" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="units-state">UF</label>
        <input id="units-state" v-model="form.state" type="text" class="input w-full" />
      </div>

      <div>
        <label class="label-text font-semibold" for="units-status">Status <span class="text-error">*</span></label>
        <select id="units-status" v-model="form.status" class="select w-full" required>
          <option value="">Selecione</option>
          <option v-for="opt in UNITSTATUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
        </select>
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/units')" class="btn btn-ghost">Cancelar</NuxtLink>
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

const UNITSTATUS_OPTIONS = [{ label: 'Active', value: 'Active' }, { label: 'Inactive', value: 'Inactive' }]

const form = reactive({
  name: '',
  city: '',
  state: '',
  status: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    name: form.name,
    ...(form.city !== '' ? { city: form.city } : {}),
    ...(form.state !== '' ? { state: form.state } : {}),
    status: form.status,
  }
  emit('submit', payload)
}
</script>
