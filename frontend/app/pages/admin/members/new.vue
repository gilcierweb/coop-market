<template>
  <AdminPageShell
    icon="list"
    title-key="admin.members.title"
    description-key="admin.members.description"
    header="card"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/members')" class="btn btn-ghost">
        <span class="icon-[tabler--arrow-left] size-4.5"></span>
        {{ $t('admin.common.back') }}
      </NuxtLink>
    </template>

    <div class="card shadow-base-300/10 shadow-md">
      <div class="card-body">
        <MemberForm :saving="saving" @submit="handleSubmit" />
      </div>
    </div>
  </AdminPageShell>
</template>

<script setup lang="ts">
defineOptions({ name: 'AdminMemberNewPage' })

import { getAdminResourceConfig } from '~/utils/admin-resources'
import { mapAdminError } from '~/utils/admin-errors'
import MemberForm from '~/components/admin/members/MemberForm.vue'

definePageMeta({ layout: 'admin' })

const { t } = useI18n()
const localePath = useLocalePath()
const api = useApi()
const toast = useToast()

const config = getAdminResourceConfig('members')

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.members.title'), to: localePath('/admin/members') },
  { label: t('admin.common.new') },
])

const saving = ref(false)

async function handleSubmit(values: Record<string, any>) {
  if (!config) return
  saving.value = true
  try {
    await api.post(config.endpoint, { body: values })
    toast.success(t('admin.common.created'))
    await navigateTo(localePath('/admin/members'))
  } catch (error) {
    toast.error(mapAdminError(error, t, 'admin.common.saveError'))
  } finally {
    saving.value = false
  }
}
</script>
