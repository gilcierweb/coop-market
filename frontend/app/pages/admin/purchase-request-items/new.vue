<template>
  <AdminPageShell
    icon="list"
    title-key="admin.purchaseRequestItems.title"
    description-key="admin.purchaseRequestItems.description"
    header="card"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/purchase-request-items')" class="btn btn-ghost">
        <span class="icon-[tabler--arrow-left] size-4.5"></span>
        {{ $t('admin.common.back') }}
      </NuxtLink>
    </template>

    <div class="card shadow-base-300/10 shadow-md">
      <div class="card-body">
        <PurchaseRequestItemForm :saving="saving" @submit="handleSubmit" />
      </div>
    </div>
  </AdminPageShell>
</template>

<script setup lang="ts">
defineOptions({ name: 'AdminPurchaseRequestItemNewPage' })

import { getAdminResourceConfig } from '~/utils/admin-resources'
import { mapAdminError } from '~/utils/admin-errors'
import PurchaseRequestItemForm from '~/components/admin/purchase-request-items/PurchaseRequestItemForm.vue'

definePageMeta({ layout: 'admin' })

const { t } = useI18n()
const localePath = useLocalePath()
const api = useApi()
const toast = useToast()

const config = getAdminResourceConfig('purchase-request-items')

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.purchaseRequestItems.title'), to: localePath('/admin/purchase-request-items') },
  { label: t('admin.common.new') },
])

const saving = ref(false)

async function handleSubmit(values: Record<string, any>) {
  if (!config) return
  saving.value = true
  try {
    await api.post(config.endpoint, { body: values })
    toast.success(t('admin.common.created'))
    await navigateTo(localePath('/admin/purchase-request-items'))
  } catch (error) {
    toast.error(mapAdminError(error, t, 'admin.common.saveError'))
  } finally {
    saving.value = false
  }
}
</script>
