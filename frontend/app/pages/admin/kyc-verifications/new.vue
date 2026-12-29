<template>
  <AdminPageShell
    icon="list"
    title-key="admin.kycVerifications.title"
    description-key="admin.kycVerifications.description"
    header="card"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/kyc-verifications')" class="btn btn-ghost">
        <span class="icon-[tabler--arrow-left] size-4.5"></span>
        {{ $t('admin.common.back') }}
      </NuxtLink>
    </template>

    <div class="card shadow-base-300/10 shadow-md">
      <div class="card-body">
        <KycVerificationForm :saving="saving" @submit="handleSubmit" />
      </div>
    </div>
  </AdminPageShell>
</template>

<script setup lang="ts">
defineOptions({ name: 'AdminKycVerificationNewPage' })

import { getAdminResourceConfig } from '~/utils/admin-resources'
import { mapAdminError } from '~/utils/admin-errors'
import KycVerificationForm from '~/components/admin/kyc-verifications/KycVerificationForm.vue'

definePageMeta({ layout: 'admin' })

const { t } = useI18n()
const localePath = useLocalePath()
const api = useApi()
const toast = useToast()

const config = getAdminResourceConfig('kyc-verifications')

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.kycVerifications.title'), to: localePath('/admin/kyc-verifications') },
  { label: t('admin.common.new') },
])

const saving = ref(false)

async function handleSubmit(values: Record<string, any>) {
  if (!config) return
  saving.value = true
  try {
    await api.post(config.endpoint, { body: values })
    toast.success(t('admin.common.created'))
    await navigateTo(localePath('/admin/kyc-verifications'))
  } catch (error) {
    toast.error(mapAdminError(error, t, 'admin.common.saveError'))
  } finally {
    saving.value = false
  }
}
</script>
