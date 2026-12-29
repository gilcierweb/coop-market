<template>
  <form class="space-y-6" @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="categories-name">Nome <span class="text-error">*</span></label>
        <input id="categories-name" v-model="form.name" type="text" class="input w-full" required />
      </div>

      <div>
        <label class="label-text font-semibold" for="categories-slug">Slug <span class="text-error">*</span></label>
        <input id="categories-slug" v-model="form.slug" type="text" class="input w-full" required />
      </div>

      <div class="md:col-span-2">
        <label class="label-text font-semibold" for="categories-description">Descrição</label>
        <textarea id="categories-description" v-model="form.description" class="textarea w-full" rows="3"></textarea>
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/categories')" class="btn btn-ghost">Cancelar</NuxtLink>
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
  name: '',
  slug: '',
  description: '',
})

function submit() {
  const payload: Record<string, unknown> = {
    name: form.name,
    slug: form.slug,
    ...(form.description !== '' ? { description: form.description } : {}),
  }
  emit('submit', payload)
}
</script>
