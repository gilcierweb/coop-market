<template>
  <section class="space-y-6">
    <AdminBreadcrumb :items="breadcrumbItems" />

    <div class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
      <div class="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
        <div>
          <div class="mb-3 inline-flex items-center gap-2 rounded-field bg-primary/10 px-3 py-1 text-xs font-semibold uppercase tracking-[0.22em] text-primary">
            <span class="icon-[tabler--list] size-4"></span>
            <span>{{ $t('admin.categories.title') }}</span>
          </div>
          <h1 class="text-3xl font-semibold tracking-tight text-base-content">
            {{ titleValue }}
          </h1>
          <p class="mt-2 max-w-3xl text-sm leading-relaxed text-base-content/60">
            {{ $t('admin.categories.description') }}
          </p>
        </div>

        <div class="flex flex-wrap gap-2">
          <NuxtLink
            v-if="config?.canEdit"
            :to="localePath(`/admin/categories/${item?.id}/edit`)"
            class="btn btn-primary"
            :prefetch="false"
          >
            <span class="icon-[tabler--pencil] size-4.5"></span>
            {{ $t('admin.common.edit') }}
          </NuxtLink>
          <NuxtLink :to="localePath('/admin/categories')" class="btn btn-ghost" :prefetch="false">
            <span class="icon-[tabler--arrow-left] size-4.5"></span>
            {{ $t('admin.common.back') }}
          </NuxtLink>
        </div>
      </div>
    </div>

    <div v-if="pending" class="rounded-box border border-base-content/10 bg-base-100 p-12 shadow-md">
      <div class="flex flex-col items-center justify-center gap-4 text-base-content/55">
        <span class="icon-[tabler--loader-2] size-10 animate-spin"></span>
        <p>{{ $t('admin.common.loadingData') }}</p>
      </div>
    </div>

    <div v-else-if="error" class="rounded-box border border-error/20 bg-error/10 p-6">
      <p class="font-semibold">{{ $t('admin.common.errorLoadingData') }}</p>
      <p class="text-sm">{{ error }}</p>
      <button class="btn btn-soft mt-4" @click="refresh()">{{ $t('admin.common.tryAgain') }}</button>
    </div>

    <div v-else-if="!item" class="rounded-box border border-base-content/10 bg-base-100 p-12 shadow-md">
      <AppEmptyState
        :title="$t('admin.common.notFound')"
        :description="$t('admin.common.notFoundDescription')"
      >
        <template #action>
          <NuxtLink :to="localePath('/admin/categories')" class="btn btn-primary">
            {{ $t('admin.common.back') }}
          </NuxtLink>
        </template>
      </AppEmptyState>
    </div>

    <div v-else class="card shadow-base-300/10 shadow-md">
      <div class="card-body">
        <div class="grid gap-4 md:grid-cols-2">
          <div v-for="field in fields" :key="field.key" class="rounded-box border border-base-content/10 bg-base-200/30 p-4">
            <p class="text-xs font-semibold uppercase tracking-[0.16em] text-base-content/50">{{ field.label }}</p>
            <p class="mt-2 break-all text-sm text-base-content">{{ formatValue(item[field.key]) }}</p>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import AppEmptyState from '~/components/admin/AppEmptyState.vue'
defineOptions({ name: 'AdminCategoryDetailPage' })

import { getAdminResourceConfig } from '~/utils/admin-resources'

definePageMeta({ layout: 'admin' })

const { t } = useI18n()
const localePath = useLocalePath()

const config = getAdminResourceConfig('categories')

const { item, pending, error, refresh } = useAdminResourceItem<Record<string, unknown>>('categories', {
  keyPrefix: 'admin-categories-show',
})

const fields = computed(() => config?.fields ?? [])
const titleValue = computed(() => {
  const record = item.value as Record<string, unknown> | null
  if (!record) return t('admin.common.details')
  const key = config?.titleKey || 'id'
  return String(record[key] ?? record.id ?? t('admin.common.details'))
})

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.categories.title'), to: localePath('/admin/categories') },
  { label: titleValue.value },
])

function formatValue(value: unknown): string {
  if (value === null || value === undefined || value === '') return t('admin.common.emptyValue')
  if (typeof value === 'object') return JSON.stringify(value)
  return String(value)
}
</script>
