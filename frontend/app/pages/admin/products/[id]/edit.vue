<template>
  <AdminPageShell
    icon="package"
    title-key="admin.products.title"
    description-key="admin.products.description"
    header="card"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/products')" class="btn btn-ghost">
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

    <div v-else-if="product" class="card shadow-base-300/10 shadow-md">
      <div class="card-body">
        <ProductForm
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
defineOptions({ name: 'AdminProductEditPage' })

import ProductForm from '~/components/admin/products/ProductForm.vue'
import type { Product } from '~/types/domain'
import { mapAdminError } from '~/utils/admin-errors'
import { productToFormValues } from '~/utils/product-form'

definePageMeta({ layout: 'admin' })

const { t } = useI18n()
const localePath = useLocalePath()
const api = useApi()
const toast = useToast()

const { itemId, item: rawProduct, pending, error, refresh } =
  useAdminResourceItem<Product>('products', { keyPrefix: 'admin-products-edit' })

const product = computed(() => rawProduct.value)
// The form mounts only after the product loads (v-else-if), so this mapping
// runs once with a complete record.
const formValues = computed(() =>
  product.value ? productToFormValues(product.value) : undefined,
)

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.products.title'), to: localePath('/admin/products') },
  { label: t('admin.common.edit') },
])

const saving = ref(false)

async function handleSubmit(values: Record<string, unknown>) {
  if (!itemId.value) return
  saving.value = true
  try {
    await api.patch(`/admin/products/${itemId.value}`, { body: values })
    toast.success(t('admin.products.messages.updateSuccess'))
    await navigateTo(localePath(`/admin/products/${itemId.value}`))
  } catch (submitError) {
    toast.error(mapAdminError(submitError, t, 'admin.common.saveError'))
  } finally {
    saving.value = false
  }
}
</script>
