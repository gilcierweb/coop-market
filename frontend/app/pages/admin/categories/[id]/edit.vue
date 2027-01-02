<template>
  <AdminPageShell
    icon="category"
    title-key="admin.categories.title"
    description-key="admin.categories.description"
    header="card"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/categories')" class="btn btn-ghost">
        <span class="icon-[tabler--arrow-left] size-4.5"></span>
        {{ $t('admin.common.back') }}
      </NuxtLink>
    </template>

    <div v-if="pending" class="card shadow-base-300/10 shadow-md">
      <div class="card-body p-12">
        <div class="flex flex-col items-center justify-center gap-4 text-base-content/55">
          <span class="icon-[tabler--loader-2] size-10 animate-spin"></span>
          <p>{{ $t('admin.common.loadingData') }}</p>
        </div>
      </div>
    </div>

    <div v-else-if="error" class="card border-error/20 bg-error/10 shadow-md">
      <div class="card-body">
        <div class="flex items-center gap-3 text-error">
          <span class="icon-[tabler--alert-circle] size-6"></span>
          <div>
            <p class="font-semibold">{{ $t('admin.common.errorLoadingData') }}</p>
            <p class="text-sm">{{ error }}</p>
          </div>
        </div>
        <button class="btn btn-soft mt-4" @click="refresh()">{{ $t('admin.common.tryAgain') }}</button>
      </div>
    </div>

    <div v-else-if="category" class="card shadow-base-300/10 shadow-md">
      <div class="card-body">
        <CategoryForm
          mode="edit"
          :initial-values="formValues"
          :saving="saving"
          @submit="handleSubmit"
        />
      </div>
    </div>
  </AdminPageShell>
</template>

<script setup lang="ts">
defineOptions({ name: 'AdminCategoryEditPage' })

import CategoryForm from '~/components/admin/categories/CategoryForm.vue'
import type { Category } from '~/types/domain'
import { mapAdminError } from '~/utils/admin-errors'
import { categoryToFormValues } from '~/utils/category-form'

definePageMeta({ layout: 'admin' })

const { t } = useI18n()
const localePath = useLocalePath()
const api = useApi()
const toast = useToast()

const { itemId, item: rawCategory, pending, error, refresh } =
  useAdminResourceItem<Category>('categories', { keyPrefix: 'admin-categories-edit' })

const category = computed(() => rawCategory.value)
const formValues = computed(() =>
  category.value ? categoryToFormValues(category.value) : undefined,
)

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.categories.title'), to: localePath('/admin/categories') },
  { label: t('admin.common.edit') },
])

const saving = ref(false)

async function handleSubmit(values: { name: string; slug: string }) {
  if (!itemId.value) return
  saving.value = true
  try {
    await api.patch(`/admin/categories/${itemId.value}`, { body: values })
    toast.success(t('admin.categories.messages.updateSuccess'))
    await navigateTo(localePath(`/admin/categories/${itemId.value}`))
  } catch (submitError) {
    toast.error(mapAdminError(submitError, t, 'admin.common.saveError'))
  } finally {
    saving.value = false
  }
}
</script>
