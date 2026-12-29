<template>
  <AdminPageShell
    icon="list"
    title-key="admin.purchaseRequests.title"
    description-key="admin.purchaseRequests.description"
    header="card"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/purchase-requests')" class="btn btn-ghost">
        <span class="icon-[tabler--arrow-left] size-4.5"></span>
        {{ $t('admin.common.back') }}
      </NuxtLink>
    </template>

    <div class="card shadow-base-300/10 shadow-md">
      <div class="card-body">
        <PurchaseRequestForm :saving="saving" @submit="handleSubmit" />
      </div>
    </div>
  </AdminPageShell>
</template>

<script setup lang="ts">
defineOptions({ name: 'AdminPurchaseRequestNewPage' })

import { getAdminResourceConfig } from '~/utils/admin-resources'
import { mapAdminError } from '~/utils/admin-errors'
import PurchaseRequestForm from '~/components/admin/purchase-requests/PurchaseRequestForm.vue'

definePageMeta({ layout: 'admin' })

const { t } = useI18n()
const localePath = useLocalePath()
const api = useApi()
const toast = useToast()

const config = getAdminResourceConfig('purchase-requests')

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.purchaseRequests.title'), to: localePath('/admin/purchase-requests') },
  { label: t('admin.common.new') },
])

const saving = ref(false)

async function handleSubmit(values: Record<string, any>) {
  if (!config) return
  saving.value = true
  try {
    await api.post(config.endpoint, { body: values })
    toast.success(t('admin.common.created'))
    await navigateTo(localePath('/admin/purchase-requests'))
  } catch (error) {
    toast.error(mapAdminError(error, t, 'admin.common.saveError'))
  } finally {
    saving.value = false
  }
}
</script>
