<template>
  <form class="space-y-6" novalidate @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="categoryName">
          {{ $t('admin.categories.form.fields.name.label') }}
          <span class="text-error">*</span>
        </label>
        <input
          id="categoryName"
          v-model="name"
          type="text"
          class="input w-full"
          :class="{ 'is-invalid': errors.name }"
          @input="onNameInput"
        >
        <span v-if="errors.name" class="text-error text-xs mt-1 block">{{ errors.name }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="categorySlug">
          {{ $t('admin.categories.form.fields.slug.label') }}
          <span class="text-error">*</span>
        </label>
        <input
          id="categorySlug"
          v-model="slug"
          type="text"
          class="input w-full font-mono text-sm"
          :class="{ 'is-invalid': errors.slug }"
          @input="slugTouched = true"
        >
        <span v-if="errors.slug" class="text-error text-xs mt-1 block">{{ errors.slug }}</span>
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/categories')" class="btn btn-ghost">
        {{ $t('common.actions.cancel') }}
      </NuxtLink>
      <button type="submit" class="btn btn-primary" :disabled="saving">
        <span v-if="saving" class="icon-[tabler--loader-2] size-5 animate-spin"></span>
        <span v-else class="icon-[tabler--check] size-5"></span>
        {{
          saving
            ? $t('admin.categories.form.actions.saving')
            : mode === 'edit'
              ? $t('admin.categories.form.actions.submitEdit')
              : $t('admin.categories.form.actions.submit')
        }}
      </button>
    </div>
  </form>
</template>

<script setup lang="ts">
import { toTypedSchema } from '@vee-validate/valibot'
import {
  buildCategoryFormSchema,
  buildCategoryPayload,
  categoryFormInitialValues,
  slugify,
} from '~/utils/category-form'
import type { CategoryFormValues } from '~/utils/category-form'

const props = withDefaults(
  defineProps<{
    saving?: boolean
    mode?: 'create' | 'edit'
    initialValues?: CategoryFormValues
  }>(),
  {
    saving: false,
    mode: 'create',
    initialValues: undefined,
  },
)

const emit = defineEmits<{
  submit: [values: CategoryFormValues]
}>()

const { t } = useI18n()
const localePath = useLocalePath()

// Until the admin edits the slug by hand, the name input keeps generating it.
const slugTouched = ref(Boolean(props.initialValues?.slug))

const schema = computed(() => toTypedSchema(buildCategoryFormSchema(t)))

const { handleSubmit, errors, defineField } = useForm({
  validationSchema: schema,
  initialValues: props.initialValues ?? categoryFormInitialValues(),
})

const [name] = defineField('name')
const [slug] = defineField('slug')

function onNameInput(event: Event) {
  const value = (event.target as HTMLInputElement).value
  if (!slugTouched.value) slug.value = slugify(value)
}

const submit = handleSubmit((values) => {
  emit('submit', buildCategoryPayload(values))
})
</script>